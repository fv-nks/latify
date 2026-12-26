//! Follows the beat of what this computer's player sounds like, for the
//! full-screen visuals.
//!
//! Windows can hand a program the sound of another one, and only of that one.
//! It is turned into a few numbers as it arrives, in memory, and dropped:
//! nothing is written, kept or sent. It runs only while the visuals are on
//! screen, and never touches what is heard.
use crate::surco_ear::{Ear, Hit, Kind, RATE, Tone};
use std::sync::{Arc, Mutex, atomic::AtomicBool, atomic::Ordering::Relaxed};
use std::time::{Duration, Instant};

/// What the visuals know about the music at one moment. Every attack is the
/// seconds since it and how hard it was, from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Heard {
    /// The last four beats, newest first.
    pub beats: [(f32, f32); 4],
    pub snares: [(f32, f32); 2],
    pub hat: (f32, f32),
    pub note: (f32, f32),
    /// The last time the song turned into another part.
    pub turn: (f32, f32),
    pub tone: Tone,
}

impl Default for Heard {
    fn default() -> Self {
        const NEVER: (f32, f32) = (99.0, 0.0);
        Self {
            beats: [NEVER; 4],
            snares: [NEVER; 2],
            hat: NEVER,
            note: NEVER,
            turn: NEVER,
            tone: Tone::default(),
        }
    }
}

/// What the listening thread leaves for the picture to read.
#[derive(Default)]
struct Notes {
    beats: [Option<(Instant, f32)>; 4],
    snares: [Option<(Instant, f32)>; 2],
    hat: Option<(Instant, f32)>,
    note: Option<(Instant, f32)>,
    turn: Option<(Instant, f32)>,
    tone: Tone,
    /// When the tone was written, which its beat to come counts from.
    told: Option<Instant>,
}

impl Notes {
    fn write(&mut self, ear: &Ear, hits: &mut Vec<Hit>) {
        let now = Instant::now();
        for hit in hits.drain(..) {
            if !ear.tone.shows(hit.kind) {
                continue;
            }
            let ago = (ear.count - hit.at) as f32 / RATE;
            let when = now.checked_sub(Duration::from_secs_f32(ago)).unwrap_or(now);
            let last = Some((when, hit.force));
            match hit.kind {
                Kind::Beat => {
                    self.beats.rotate_right(1);
                    self.beats[0] = last;
                }
                Kind::Snare => {
                    self.snares.rotate_right(1);
                    self.snares[0] = last;
                }
                Kind::Hat => self.hat = last,
                Kind::Note => self.note = last,
                Kind::Turn => self.turn = last,
            }
        }
        self.tone = ear.packet_tone();
        self.told = Some(now);
    }

    fn read(&self) -> Heard {
        let age = |note: &Option<(Instant, f32)>| match note {
            Some((when, force)) => (when.elapsed().as_secs_f32().min(99.0), *force),
            None => (99.0, 0.0),
        };
        let mut tone = self.tone;
        if let Some(told) = self.told {
            let elapsed = told.elapsed().as_secs_f32();
            tone.expression.advance(elapsed);
            if tone.pace.every > 0.0 {
                let left = tone.pace.next - elapsed;
                tone.pace.next = left.rem_euclid(tone.pace.every);
            }
        }
        Heard {
            beats: std::array::from_fn(|i| age(&self.beats[i])),
            snares: std::array::from_fn(|i| age(&self.snares[i])),
            hat: age(&self.hat),
            note: age(&self.note),
            turn: age(&self.turn),
            tone,
        }
    }
}

#[derive(Default)]
struct Shared {
    notes: Mutex<Notes>,
    asked: AtomicBool,
    running: AtomicBool,
}

impl Shared {
    fn notes(&self) -> std::sync::MutexGuard<'_, Notes> {
        self.notes
            .lock()
            .unwrap_or_else(|broken| broken.into_inner())
    }
}

#[derive(Default)]
pub struct Listener {
    shared: Arc<Shared>,
}

impl Listener {
    /// The music right now. Asking keeps the listening going, and it ends by
    /// itself about two seconds after the last question.
    pub fn hear(&self) -> Heard {
        self.shared.asked.store(true, Relaxed);
        if !self.shared.running.swap(true, Relaxed) {
            let shared = Arc::clone(&self.shared);
            let started = std::thread::Builder::new()
                .name("surco-listen".into())
                .spawn(move || {
                    follow(&shared);
                    *shared.notes() = Notes::default();
                    shared.running.store(false, Relaxed);
                });
            if started.is_err() {
                self.shared.running.store(false, Relaxed);
            }
        }
        self.shared.notes().read()
    }
}

fn follow(shared: &Shared) {
    #[cfg(feature = "demo")]
    if std::env::var_os("SURCO_PULSE").is_some() {
        return rehearse(shared);
    }
    #[cfg(windows)]
    windows::follow(shared, None);
    #[cfg(not(windows))]
    while shared.asked.swap(false, Relaxed) {
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// Made-up songs, for looking at the visuals without an account: they go
/// through the same ear as the real ones. `SURCO_PULSE` names one, or else
/// they take turns.
#[cfg(feature = "demo")]
fn rehearse(shared: &Shared) {
    use crate::surco_ear::songs;
    let name = std::env::var("SURCO_PULSE").unwrap_or_default();
    let song = |sample: u64| match name.as_str() {
        "pop" => songs::pop(sample),
        "rock" => songs::rock(sample),
        "storm" => songs::storm(sample),
        "strings" => songs::strings(sample),
        _ => match sample / (12 * RATE as u64) % 4 {
            0 => songs::pop(sample),
            1 => songs::rock(sample),
            2 => songs::storm(sample),
            _ => songs::strings(sample),
        },
    };
    let (mut ear, mut hits) = (Ear::default(), Vec::new());
    let start = Instant::now();
    let mut check = start + Duration::from_secs(2);
    loop {
        if Instant::now() >= check {
            if !shared.asked.swap(false, Relaxed) {
                return;
            }
            check += Duration::from_secs(2);
        }
        let until = (start.elapsed().as_secs_f64() * f64::from(RATE)) as u64;
        let from = ear.count;
        ear.hear((from..until).map(song), &mut hits);
        shared.notes().write(&ear, &mut hits);
        std::thread::sleep(Duration::from_millis(4));
    }
}

#[cfg(windows)]
mod windows {
    use super::{Ear, Shared};
    use crate::surco_level::windows::{Com, players};
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent, WaitForSingleObject};
    use windows_sys::core::GUID;

    const I_UNKNOWN: GUID = GUID::from_u128(0x00000000_0000_0000_C000_000000000046);
    const I_AGILE: GUID = GUID::from_u128(0x94EA2B94_E9CC_49E0_C0FF_EE64CA8F5B90);
    const I_DONE: GUID = GUID::from_u128(0x41D949AB_9862_444A_80F6_C261334DA5EB);
    const I_CLIENT: GUID = GUID::from_u128(0x1CB9AD4C_DBFA_4C32_B178_C2F568A703B2);
    const I_CAPTURE: GUID = GUID::from_u128(0xC8ADBD64_E71E_48A0_A4DE_185C395CD317);

    struct Event(HANDLE);

    impl Event {
        fn new() -> Option<Self> {
            // SAFETY: an unnamed event that resets itself.
            let handle = unsafe { CreateEventW(null(), 0, 0, null()) };
            (!handle.is_null()).then_some(Self(handle))
        }

        fn wait(&self, ms: u32) -> bool {
            // SAFETY: a live handle, closed only on drop.
            unsafe { WaitForSingleObject(self.0, ms) == WAIT_OBJECT_0 }
        }
    }

    impl Drop for Event {
        fn drop(&mut self) {
            // SAFETY: owned, closed once.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// The object Windows calls when the sound is ready to be opened.
    #[repr(C)]
    struct Done {
        table: &'static DoneTable,
        count: AtomicU32,
        event: Event,
    }

    #[repr(C)]
    struct DoneTable {
        query: unsafe extern "system" fn(*mut Done, *const GUID, *mut *mut c_void) -> i32,
        add: unsafe extern "system" fn(*mut Done) -> u32,
        release: unsafe extern "system" fn(*mut Done) -> u32,
        completed: unsafe extern "system" fn(*mut Done, *mut c_void) -> i32,
    }

    static DONE: DoneTable = DoneTable {
        query: done_query,
        add: done_add,
        release: done_release,
        completed: done_completed,
    };

    // SAFETY, for these four: Windows passes the object it was given, which
    // lives until its count reaches zero.
    unsafe extern "system" fn done_query(
        this: *mut Done,
        iid: *const GUID,
        out: *mut *mut c_void,
    ) -> i32 {
        let same = |a: &GUID, b: &GUID| {
            (a.data1, a.data2, a.data3, a.data4) == (b.data1, b.data2, b.data3, b.data4)
        };
        unsafe {
            if [I_UNKNOWN, I_AGILE, I_DONE]
                .iter()
                .any(|own| same(own, &*iid))
            {
                done_add(this);
                *out = this.cast();
                0
            } else {
                *out = null_mut();
                0x8000_4002_u32 as i32
            }
        }
    }
    unsafe extern "system" fn done_add(this: *mut Done) -> u32 {
        unsafe { (*this).count.fetch_add(1, Ordering::AcqRel) + 1 }
    }
    unsafe extern "system" fn done_release(this: *mut Done) -> u32 {
        unsafe {
            let left = (*this).count.fetch_sub(1, Ordering::AcqRel) - 1;
            if left == 0 {
                drop(Box::from_raw(this));
            }
            left
        }
    }
    unsafe extern "system" fn done_completed(this: *mut Done, _operation: *mut c_void) -> i32 {
        unsafe { SetEvent((*this).event.0) };
        0
    }

    #[repr(C)]
    struct Loopback {
        kind: u32,
        pid: u32,
        mode: u32,
    }

    /// A PROPVARIANT that holds a block of bytes.
    #[repr(C)]
    struct Blob {
        kind: u16,
        reserved: [u16; 3],
        size: u32,
        data: *const Loopback,
    }

    #[repr(C, packed(2))]
    struct Format {
        tag: u16,
        channels: u16,
        rate: u32,
        bytes: u32,
        block: u16,
        bits: u16,
        extra: u16,
    }

    struct Capture {
        client: Com,
        packets: Com,
        ready: Event,
    }

    type Plain = unsafe extern "system" fn(*mut c_void) -> i32;

    impl Drop for Capture {
        fn drop(&mut self) {
            // SAFETY: Stop is the client's twelfth method and takes nothing.
            unsafe {
                std::mem::transmute::<*const c_void, Plain>(self.client.method(11))(self.client.0)
            };
        }
    }

    /// The sound of `pid` and what it started, as Windows mixes it.
    fn client(pid: u32) -> Option<Com> {
        type Activate = unsafe extern "system" fn(
            *const u16,
            *const GUID,
            *const Blob,
            *mut Done,
            *mut *mut c_void,
        ) -> i32;
        type Outcome = unsafe extern "system" fn(*mut c_void, *mut i32, *mut *mut c_void) -> i32;
        let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
        // SAFETY: the documented function with its own signature. `asked` and
        // `blob` outlive the wait for its answer, and `Done` counts its users.
        unsafe {
            let library = LoadLibraryW(wide("Mmdevapi.dll").as_ptr());
            if library.is_null() {
                return None;
            }
            let activate = GetProcAddress(library, c"ActivateAudioInterfaceAsync".as_ptr().cast())?;
            let activate =
                std::mem::transmute::<unsafe extern "system" fn() -> isize, Activate>(activate);
            let asked = Loopback {
                kind: 1,
                pid,
                mode: 0,
            };
            let blob = Blob {
                kind: 65,
                reserved: [0; 3],
                size: size_of::<Loopback>() as u32,
                data: &asked,
            };
            let done = Com(Box::into_raw(Box::new(Done {
                table: &DONE,
                count: AtomicU32::new(1),
                event: Event::new()?,
            }))
            .cast());
            let device = wide("VAD\\Process_Loopback");
            let operation = Com::from_call(|out| {
                activate(device.as_ptr(), &I_CLIENT, &blob, done.0.cast(), out)
            })?;
            if !(*done.0.cast::<Done>()).event.wait(3_000) {
                return None;
            }
            let outcome = std::mem::transmute::<*const c_void, Outcome>(operation.method(3));
            let mut result = -1;
            let client = Com::from_call(|out| outcome(operation.0, &mut result, out))?;
            (result >= 0).then_some(client)
        }
    }

    impl Capture {
        fn open(pid: u32) -> Option<Self> {
            type Initialize = unsafe extern "system" fn(
                *mut c_void,
                u32,
                u32,
                i64,
                i64,
                *const Format,
                *const GUID,
            ) -> i32;
            type Service =
                unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32;
            type Handle = unsafe extern "system" fn(*mut c_void, HANDLE) -> i32;
            const LOOPBACK_EVENTS_CONVERT: u32 = 0x0002_0000 | 0x0004_0000 | 0x8000_0000;
            let format = Format {
                tag: 3,
                channels: 2,
                rate: super::RATE as u32,
                bytes: super::RATE as u32 * 8,
                block: 8,
                bits: 32,
                extra: 0,
            };
            let client = client(pid)?;
            let ready = Event::new()?;
            // SAFETY: IAudioClient's methods by their documented places.
            unsafe {
                let initialize = std::mem::transmute::<*const c_void, Initialize>(client.method(3));
                if initialize(client.0, 0, LOOPBACK_EVENTS_CONVERT, 0, 0, &format, null()) < 0 {
                    return None;
                }
                let handle = std::mem::transmute::<*const c_void, Handle>(client.method(13));
                if handle(client.0, ready.0) < 0 {
                    return None;
                }
                let service = std::mem::transmute::<*const c_void, Service>(client.method(14));
                let packets = Com::from_call(|out| service(client.0, &I_CAPTURE, out))?;
                let start = std::mem::transmute::<*const c_void, Plain>(client.method(10));
                (start(client.0) >= 0).then_some(Self {
                    client,
                    packets,
                    ready,
                })
            }
        }

        /// Hands over what has arrived, mixed to one channel.
        fn read(&self, mut heard: impl FnMut(&mut dyn Iterator<Item = f32>)) -> bool {
            type Get = unsafe extern "system" fn(
                *mut c_void,
                *mut *mut f32,
                *mut u32,
                *mut u32,
                *mut u64,
                *mut u64,
            ) -> i32;
            type Free = unsafe extern "system" fn(*mut c_void, u32) -> i32;
            const SILENT: u32 = 2;
            // SAFETY: IAudioCaptureClient's methods by their documented
            // places. The buffer holds that many pairs until it is freed.
            unsafe {
                let get = std::mem::transmute::<*const c_void, Get>(self.packets.method(3));
                let free = std::mem::transmute::<*const c_void, Free>(self.packets.method(4));
                loop {
                    match self.packets.number(5) {
                        None => return false,
                        Some(0) => return true,
                        Some(_) => {}
                    }
                    let (mut data, mut frames, mut flags) = (null_mut(), 0, 0);
                    let got = get(
                        self.packets.0,
                        &mut data,
                        &mut frames,
                        &mut flags,
                        null_mut(),
                        null_mut(),
                    );
                    if got < 0 || frames > 48_000 {
                        return false;
                    }
                    if flags & SILENT != 0 || data.is_null() {
                        heard(&mut std::iter::repeat_n(0.0, frames as usize));
                    } else {
                        let pairs = std::slice::from_raw_parts(data, frames as usize * 2);
                        heard(&mut pairs.as_chunks::<2>().0.iter().map(|[l, r]| (l + r) * 0.5));
                    }
                    free(self.packets.0, frames);
                }
            }
        }
    }

    /// Listens until nobody has asked for two seconds. `only` names the
    /// program to listen to instead of Soloist, for the tests.
    pub(super) fn follow(shared: &Shared, only: Option<u32>) {
        // SAFETY: balanced below on this same thread, after every reference
        // made in between is gone.
        if unsafe { CoInitializeEx(null(), COINIT_MULTITHREADED as u32) } < 0 {
            return;
        }
        listen(shared, only);
        // SAFETY: pairs with the successful call above.
        unsafe { CoUninitialize() };
    }

    fn listen(shared: &Shared, only: Option<u32>) {
        let (mut ear, mut hits) = (Ear::default(), Vec::new());
        let mut open: Option<(u32, Capture)> = None;
        let mut warned = false;
        let mut check = Instant::now();
        let mut look = Instant::now();
        loop {
            let now = Instant::now();
            if now >= check {
                if !shared.asked.swap(false, Ordering::Relaxed) {
                    return;
                }
                check = now + Duration::from_secs(2);
            }
            // While it is silent, the player may have been started again.
            if now >= look {
                look = now + Duration::from_secs(2);
                let pid = only.or_else(|| players().first().copied());
                if pid != open.as_ref().map(|(pid, _)| *pid) {
                    drop(open.take());
                    open = pid.and_then(|pid| Capture::open(pid).map(|capture| (pid, capture)));
                    if pid.is_some() && open.is_none() && !warned {
                        warned = true;
                        log::warn!("the visuals cannot follow the player's sound");
                    }
                }
            }
            let Some((_, capture)) = &open else {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            };
            capture.ready.wait(50);
            let mut sounding = false;
            let fine = capture.read(|samples| {
                ear.hear(
                    samples.inspect(|sample| sounding |= *sample != 0.0),
                    &mut hits,
                );
            });
            if sounding {
                look = Instant::now() + Duration::from_secs(2);
            }
            shared.notes().write(&ear, &mut hits);
            if !fine {
                open = None;
                std::thread::sleep(Duration::from_millis(200));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Listens to the player open on this computer, if any, for fifteen
    /// seconds, and prints what it hears. By hand: it needs music playing.
    #[test]
    #[ignore = "needs Soloist playing on this computer"]
    fn it_hears_the_player_on_this_computer() {
        let listener = Listener::default();
        let start = Instant::now();
        let (mut last, mut full, mut beats) = (99.0, 0.0f32, Vec::new());
        while start.elapsed().as_secs() < 15 {
            let heard = listener.hear();
            if heard.beats[0].0 < last && heard.beats[0].0 < 0.2 {
                beats.push((
                    start.elapsed().as_secs_f32() - heard.beats[0].0,
                    heard.beats[0].0,
                ));
            }
            last = heard.beats[0].0;
            full = full.max(heard.tone.low.max(heard.tone.mid));
            std::thread::sleep(Duration::from_millis(3));
        }
        println!("fullest {full:.2}, {} beats: {beats:.3?}", beats.len());
        // How many fall on one steady pulse, the best there is.
        let on = |period: f32, from: f32| {
            let near = |at: &f32| {
                ((at - from) / period)
                    .fract()
                    .min(1.0 - ((at - from) / period).fract())
                    * period
                    < 0.03
            };
            beats
                .iter()
                .filter(|(at, _)| *at > from && near(at))
                .count()
        };
        let best = (300..1000)
            .flat_map(|ms| {
                beats
                    .iter()
                    .take(6)
                    .map(move |(from, _)| (ms as f32 / 1000.0, *from))
            })
            .map(|(period, from)| (on(period, from), period))
            .fold((0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
        println!("on a pulse of {:.3} s: {}", best.1, best.0 + 1);
        assert!(full > 0.0, "nothing was heard");
    }
}
