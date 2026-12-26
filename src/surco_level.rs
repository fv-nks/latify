//! How loud the player sounds right now, for the background of the lyrics.
//!
//! Windows keeps a peak meter for every program that plays audio, the one the
//! volume mixer shows. Only that number is read: no sound is captured, and
//! nothing runs unless the lyrics are on screen and playing here.
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
};

#[derive(Default)]
struct Shared {
    level: AtomicU32,
    asked: AtomicBool,
    running: AtomicBool,
}

#[derive(Default)]
pub struct Meter {
    shared: Arc<Shared>,
}

impl Meter {
    /// The latest peak, from 0 to 1. Asking keeps the reading going, and it
    /// ends by itself about a second after the last question.
    pub fn level(&self) -> f32 {
        #[cfg(feature = "demo")]
        if std::env::var_os("SURCO_PULSE").is_some() {
            // Two beats a second, for captures without an account.
            let ms = std::time::SystemTime::UNIX_EPOCH
                .elapsed()
                .map_or(0, |t| t.as_millis() % 500);
            return 0.3 + 0.6 * (-(ms as f32) / 120.0).exp();
        }
        self.shared.asked.store(true, Relaxed);
        #[cfg(windows)]
        if !self.shared.running.swap(true, Relaxed) {
            let shared = Arc::clone(&self.shared);
            let started = std::thread::Builder::new()
                .name("surco-level".into())
                .spawn(move || {
                    windows::follow(&shared);
                    shared.level.store(0, Relaxed);
                    shared.running.store(false, Relaxed);
                });
            if started.is_err() {
                self.shared.running.store(false, Relaxed);
            }
        }
        f32::from_bits(self.shared.level.load(Relaxed))
    }
}

#[cfg(windows)]
pub(crate) mod windows {
    use super::Shared;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows_sys::core::GUID;

    const ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
    const I_ENUMERATOR: GUID = GUID::from_u128(0xA95664D2_9614_4F35_A746_DE8DB63617E6);
    const I_MANAGER: GUID = GUID::from_u128(0x77AA99A0_1BD6_484F_8BC7_2C654C9A9B6F);
    const I_CONTROL: GUID = GUID::from_u128(0xBFB7FF88_7239_4FC9_8FA2_07C950BE9C6D);
    const I_METER: GUID = GUID::from_u128(0xC02216F6_8C67_4B5B_9D00_D008E73E0064);

    const READ_EVERY: Duration = Duration::from_millis(15);
    const LOOK_EVERY: Duration = Duration::from_secs(2);

    /// An owned COM reference, released once.
    pub(crate) struct Com(pub(crate) *mut c_void);

    impl Drop for Com {
        fn drop(&mut self) {
            type Release = unsafe extern "system" fn(*mut c_void) -> u32;
            // SAFETY: a live interface, whose third method is Release.
            unsafe { std::mem::transmute::<*const c_void, Release>(self.method(2))(self.0) };
        }
    }

    impl Com {
        /// SAFETY: the caller uses it with that method's own signature.
        pub(crate) unsafe fn method(&self, index: usize) -> *const c_void {
            unsafe { *(*self.0.cast::<*const *const c_void>()).add(index) }
        }

        /// Takes what a call wrote to its out pointer.
        pub(crate) fn from_call(call: impl FnOnce(*mut *mut c_void) -> i32) -> Option<Self> {
            let mut out = null_mut();
            (call(&mut out) >= 0 && !out.is_null()).then_some(Self(out))
        }

        fn query(&self, iid: &GUID) -> Option<Self> {
            type Query =
                unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32;
            // SAFETY: QueryInterface is every interface's first method.
            Self::from_call(|out| unsafe {
                std::mem::transmute::<*const c_void, Query>(self.method(0))(self.0, iid, out)
            })
        }

        /// Methods that write one 32-bit value.
        ///
        /// SAFETY: `index` names such a method of this interface.
        pub(crate) unsafe fn number(&self, index: usize) -> Option<u32> {
            type Number = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
            let mut value = 0;
            let result = unsafe {
                std::mem::transmute::<*const c_void, Number>(self.method(index))(self.0, &mut value)
            };
            (result >= 0).then_some(value)
        }

        /// Methods that hand over the interface at a position.
        ///
        /// SAFETY: `index` names such a method of this interface.
        unsafe fn item(&self, index: usize, position: u32) -> Option<Self> {
            type Item = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
            Self::from_call(|out| unsafe {
                std::mem::transmute::<*const c_void, Item>(self.method(index))(
                    self.0, position, out,
                )
            })
        }
    }

    fn is_soloist(pid: u32) -> bool {
        let mut path = [0u16; 512];
        let mut length = path.len() as u32;
        // SAFETY: the handle is checked and closed, and the length given is
        // the buffer's.
        let read = unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return false;
            }
            let read = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut length);
            CloseHandle(process);
            read != 0
        };
        read && String::from_utf16_lossy(&path[..length as usize])
            .rsplit('\\')
            .next()
            .is_some_and(|name| name.to_ascii_lowercase().contains("soloist"))
    }

    /// The programs of Soloist that have an audio session, on any output.
    pub(crate) fn players() -> Vec<u32> {
        // SAFETY: GetProcessId is that method of the session's control.
        let mut found: Vec<u32> = sessions()
            .iter()
            .filter_map(|control| unsafe { control.number(14) })
            .collect();
        found.dedup();
        found
    }

    fn meters() -> Vec<Com> {
        let sessions = sessions();
        sessions
            .iter()
            .filter_map(|control| control.query(&I_METER))
            .collect()
    }

    /// Every audio session Soloist has, on any output.
    fn sessions() -> Vec<Com> {
        type Endpoints = unsafe extern "system" fn(*mut c_void, i32, u32, *mut *mut c_void) -> i32;
        type Activate = unsafe extern "system" fn(
            *mut c_void,
            *const GUID,
            u32,
            *const c_void,
            *mut *mut c_void,
        ) -> i32;
        type Sessions = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
        const RENDER: i32 = 0;
        const ACTIVE: u32 = 1;
        let mut found = Vec::new();
        // SAFETY: each method is called by its place in the interface's
        // documented table with that signature, on a reference `Com` holds.
        unsafe {
            let Some(outputs) = Com::from_call(|out| {
                CoCreateInstance(&ENUMERATOR, null_mut(), CLSCTX_ALL, &I_ENUMERATOR, out)
            })
            .and_then(|devices| {
                let list = std::mem::transmute::<*const c_void, Endpoints>(devices.method(3));
                Com::from_call(|out| list(devices.0, RENDER, ACTIVE, out))
            }) else {
                return found;
            };
            for output in 0..outputs.number(3).unwrap_or(0) {
                let Some(sessions) = outputs
                    .item(4, output)
                    .and_then(|device| {
                        let activate =
                            std::mem::transmute::<*const c_void, Activate>(device.method(3));
                        Com::from_call(|out| {
                            activate(device.0, &I_MANAGER, CLSCTX_ALL, null(), out)
                        })
                    })
                    .and_then(|manager| {
                        let list =
                            std::mem::transmute::<*const c_void, Sessions>(manager.method(5));
                        Com::from_call(|out| list(manager.0, out))
                    })
                else {
                    continue;
                };
                for session in 0..sessions.number(3).unwrap_or(0) {
                    let Some(control) = sessions
                        .item(4, session)
                        .and_then(|session| session.query(&I_CONTROL))
                    else {
                        continue;
                    };
                    if control.number(14).is_some_and(is_soloist) {
                        found.push(control);
                    }
                }
            }
        }
        found
    }

    /// Reads until nobody has asked for a second.
    pub(super) fn follow(shared: &Shared) {
        // SAFETY: balanced below on this same thread, after every reference
        // made in between is gone.
        if unsafe { CoInitializeEx(null(), COINIT_MULTITHREADED as u32) } < 0 {
            return;
        }
        {
            let mut found = Vec::new();
            let mut look = Instant::now();
            let mut check = Instant::now();
            loop {
                let now = Instant::now();
                if now >= check {
                    if !shared.asked.swap(false, Relaxed) {
                        break;
                    }
                    check = now + Duration::from_secs(1);
                }
                if now >= look {
                    found = meters();
                    look = now + LOOK_EVERY;
                }
                // SAFETY: GetPeakValue is the meter's fourth method and
                // writes one float.
                let level = found
                    .iter()
                    .filter_map(|meter| unsafe { meter.number(3) }.map(f32::from_bits))
                    .fold(0.0, f32::max);
                if level > 0.0 {
                    // Heard: no need to look for another session yet.
                    look = now + LOOK_EVERY;
                }
                shared.level.store(level.clamp(0.0, 1.0).to_bits(), Relaxed);
                std::thread::sleep(READ_EVERY);
            }
        }
        // SAFETY: pairs with the successful call above.
        unsafe { CoUninitialize() };
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// Needs music playing in this computer's Soloist; it only listens.
    #[test]
    #[ignore = "needs Soloist playing"]
    fn reads_what_soloist_plays() {
        let meter = Meter::default();
        let mut levels = Vec::new();
        for _ in 0..100 {
            levels.push(meter.level());
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        let loudest = levels.iter().copied().fold(0.0, f32::max);
        println!("loudest {loudest}, last {:?}", &levels[90..]);
        assert!(loudest > 0.0);
    }
}
