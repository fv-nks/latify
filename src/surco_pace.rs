//! When each frame starts on Windows.
//!
//! eframe draws, swaps and then waits in `DwmFlush` until the compositor has
//! taken the picture. That wait ends well into the refresh, leaving about
//! 3 of the 6.9 ms a 144 Hz monitor allows: a frame that needs 3.5 ms misses
//! its refresh and the rate halves. Here the wait comes first instead, and
//! ends at a fixed point of every refresh, so a frame has nearly all of it.
//!
//! Nothing runs while the window is idle: only frames that follow each other
//! closely wait at all.
#![cfg(windows)]
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOZORDER, SetWindowPos,
};

/// Where in a refresh frames start, measured from the vertical blank.
const PHASE: f64 = 0.15;

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmGetCompositionTimingInfo(window: *const u8, info: *mut u8) -> i32;
    fn DwmFlush() -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
    fn QueryPerformanceFrequency(count: *mut i64) -> i32;
    fn CreateWaitableTimerExW(
        security: *const u8,
        name: *const u16,
        flags: u32,
        access: u32,
    ) -> *mut core::ffi::c_void;
    fn SetWaitableTimer(
        timer: *mut core::ffi::c_void,
        due: *const i64,
        period: i32,
        routine: *const u8,
        argument: *const u8,
        resume: i32,
    ) -> i32;
    fn WaitForSingleObject(handle: *mut core::ffi::c_void, milliseconds: u32) -> u32;
    fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
}

/// The compositor's clock, in performance-counter ticks.
#[derive(Clone, Copy, Debug)]
struct Beat {
    period: i64,
    blank: i64,
}

fn beat() -> Option<Beat> {
    // DWM_TIMING_INFO is packed: cbSize, then a ratio, qpcRefreshPeriod at
    // byte 12, another ratio and qpcVBlank at 28.
    const SIZE: usize = 292;
    let mut info = [0u8; SIZE];
    info[..4].copy_from_slice(&(SIZE as u32).to_ne_bytes());
    // SAFETY: the buffer has the size it declares, and a null window asks
    // about the whole desktop.
    if unsafe { DwmGetCompositionTimingInfo(std::ptr::null(), info.as_mut_ptr()) } != 0 {
        return None;
    }
    let read = |at: usize| -> [u8; 8] { info[at..at + 8].try_into().unwrap_or_default() };
    let beat = Beat {
        period: i64::from_ne_bytes(read(12)),
        blank: i64::from_ne_bytes(read(28)),
    };
    (beat.period > 0 && beat.blank > 0).then_some(beat)
}

fn now() -> i64 {
    let mut count = 0;
    // SAFETY: writes one integer; never fails since Windows XP.
    unsafe { QueryPerformanceCounter(&mut count) };
    count
}

/// The first start at or after `earliest`, `phase` ticks past a refresh.
fn next_start(blank: i64, period: i64, phase: i64, earliest: i64) -> i64 {
    let first = blank + phase;
    first + (earliest - first + period - 1).div_euclid(period) * period
}

/// The size a window must take to stay with the compositor, if it covers its
/// monitor exactly.
fn past_the_edge(window: [i32; 4], monitor: [i32; 4]) -> Option<[i32; 2]> {
    let [left, top, right, bottom] = monitor;
    (window == monitor).then_some([right - left, bottom - top + 1])
}

/// Keeps a window that fills the screen in the compositor's hands.
///
/// Windows may give a window that covers its monitor exactly the whole
/// screen, past the compositor. Nothing then holds a new picture back until
/// the monitor has finished showing the last one, and a cut runs across it.
/// One row past the bottom edge, which nobody sees, is enough to prevent that.
pub fn stay_composed(window: isize) {
    let window = window as HWND;
    let sides = |rect: RECT| [rect.left, rect.top, rect.right, rect.bottom];
    // SAFETY: both structures outlive the calls and declare their size, and a
    // window that is gone only makes them fail.
    unsafe {
        let mut place: RECT = std::mem::zeroed();
        let mut monitor: MONITORINFO = std::mem::zeroed();
        monitor.cbSize = size_of::<MONITORINFO>() as u32;
        if GetWindowRect(window, &mut place) == 0
            || GetMonitorInfoW(
                MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
                &mut monitor,
            ) == 0
        {
            return;
        }
        if let Some([wide, high]) = past_the_edge(sides(place), sides(monitor.rcMonitor)) {
            SetWindowPos(
                window,
                std::ptr::null_mut(),
                place.left,
                place.top,
                wide,
                high,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOZORDER,
            );
        }
    }
}

pub struct Pacer {
    timer: *mut core::ffi::c_void,
    frequency: i64,
    phase: f64,
    /// When the last frame was due to start.
    last: i64,
}

impl Default for Pacer {
    fn default() -> Self {
        const HIGH_RESOLUTION: u32 = 2;
        const ALL_ACCESS: u32 = 0x1F_0003;
        let mut frequency = 0;
        // SAFETY: plain calls; a timer that cannot be made is null, checked
        // before use.
        let timer = unsafe {
            QueryPerformanceFrequency(&mut frequency);
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                HIGH_RESOLUTION,
                ALL_ACCESS,
            )
        };
        #[cfg(feature = "demo")]
        let phase = std::env::var("SURCO_PHASE")
            .ok()
            .and_then(|phase| phase.parse().ok())
            .unwrap_or(PHASE);
        #[cfg(not(feature = "demo"))]
        let phase = PHASE;
        Self {
            timer,
            frequency: frequency.max(1),
            phase,
            last: 0,
        }
    }
}

impl Drop for Pacer {
    fn drop(&mut self) {
        if !self.timer.is_null() {
            // SAFETY: made in `default` and closed once.
            unsafe { CloseHandle(self.timer) };
        }
    }
}

impl Pacer {
    /// Waits for this frame's start. `hz` is the window's monitor, 0 when
    /// unknown. One that differs from the compositor's clock, as a second
    /// monitor may, waits for the compositor as eframe does.
    pub fn wait(&mut self, hz: u32) -> Duration {
        let began = Instant::now();
        self.hold(hz);
        began.elapsed()
    }

    fn hold(&mut self, hz: u32) {
        let beat = beat().filter(|beat| {
            let clock = self.frequency as f64 / beat.period as f64;
            hz == 0 || (clock / f64::from(hz) - 1.0).abs() < 0.05
        });
        let Some(beat) = beat.filter(|_| !self.timer.is_null()) else {
            // SAFETY: no arguments; fails at once without a compositor.
            unsafe { DwmFlush() };
            return;
        };
        let time = now();
        let phase = (self.phase * beat.period as f64) as i64;
        // One start per refresh: never the one the last frame had.
        let earliest = time.max(self.last + beat.period / 2);
        let start = next_start(beat.blank, beat.period, phase, earliest);
        // Late, or the first after a rest: start now, in the slot under way.
        let slot = start - beat.period;
        if slot > self.last + beat.period / 2 {
            self.last = slot;
            return;
        }
        self.last = start;
        self.sleep(start - time);
    }

    fn sleep(&self, ticks: i64) {
        // Negative means relative, in units of 100 ns.
        let due = -(ticks as i128 * 10_000_000 / self.frequency as i128) as i64;
        if due >= 0 {
            return;
        }
        // SAFETY: the timer is valid, and `due` outlives the call.
        unsafe {
            if SetWaitableTimer(self.timer, &due, 0, std::ptr::null(), std::ptr::null(), 0) != 0 {
                WaitForSingleObject(self.timer, 50);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_window_that_covers_its_monitor_grows() {
        let screen = [0, 0, 1920, 1080];
        assert_eq!(past_the_edge(screen, screen), Some([1920, 1081]));
        // Once grown it is left alone, and so is any other window.
        assert_eq!(past_the_edge([0, 0, 1920, 1081], screen), None);
        assert_eq!(past_the_edge([0, 0, 1920, 1040], screen), None);
        let left = [-1280, 200, 0, 920];
        assert_eq!(past_the_edge(left, left), Some([1280, 721]));
    }

    #[test]
    fn frames_start_at_the_same_point_of_every_refresh() {
        assert_eq!(next_start(1_000, 100, 30, 1_030), 1_030);
        assert_eq!(next_start(1_000, 100, 30, 1_031), 1_130);
        // The compositor's last blank may be long past, or still to come.
        assert_eq!(next_start(1_000, 100, 30, 9_999), 10_030);
        assert_eq!(next_start(1_000, 100, 30, 905), 930);
    }
}
