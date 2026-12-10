//! Opt-in `LARP_DRIVER_CACHE_QUIET=1` (default off; ported from
//! `RicerBoy/DropItLikeItsHot` 1.3 RC4, quiet-time rule after Atlas Package
//! C07, GPL-3.0-or-later): trims NVIDIA's mapped shader cache views
//! (`%LOCALAPPDATA%\NVIDIA\DXCache\*.nvph`) out of the process working set at
//! quiet times only.
//!
//! NVIDIA's driver maps its disk cache of compiled shaders whole into the
//! process, and pages read during start-up stay in the process's working set
//! as clean file-backed shared pages. On RAM-constrained systems, keeping
//! gigabytes of cold cache entries resident competes with the title's and
//! layer's private memory.
//!
//! `VirtualUnlock` on unlocked memory removes those clean pages from the
//! working set onto Windows' standby list (zero pagefile writes; any page read
//! again is a soft fault). Trimming in [`PIECE`]-byte chunks with a short
//! pause between avoids holding the working-set lock across other threads'
//! faults.
//!
//! To avoid stalling during warm-up or initial world streaming, each newly
//! discovered view is trimmed once, only at a quiet time ([`quiet`]):
//! - at the menu after shader warm-up has released the title
//!   (`crate::pipeline::holding_input` was true and is now false, and world
//!   rendering has not started), or
//! - [`QUIET_AFTER_WORLD`] (120 s) after world rendering begins (detected by
//!   draw rate exceeding [`WORLD_DRAWS_PER_SEC`], rather than cumulative draw
//!   count since launch so sitting in the menu never triggers the world timer).
//!
//! Scans run every [`SCAN_EVERY_SECS`] seconds for the first [`LOOKS`] passes
//! so the background thread does not walk the process address space for the
//! entire session.

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Seconds between address-space scans for newly mapped `DXCache` views.
const SCAN_EVERY_SECS: u64 = 60;
/// Number of scans performed before the background thread exits.
const LOOKS: u32 = 5;
/// Bytes trimmed per `VirtualUnlock` step before briefly yielding.
const PIECE: usize = 64 << 20;

/// Time after world rendering begins before a trim is considered quiet.
const QUIET_AFTER_WORLD: Duration = Duration::from_secs(120);
/// Sustained draw rate (draws/sec) distinguishing active world rendering
/// (~60,000–250,000 draws/sec) from menu rendering (~50–500 draws/sec).
const WORLD_DRAWS_PER_SEC: u64 = 5_000;
/// Minimum sampling window before evaluating draw rate.
const WORLD_SAMPLE_WINDOW: Duration = Duration::from_secs(1);

/// `LARP_DRIVER_CACHE_QUIET=1` (opt-in, default off): trims mapped
/// `%LOCALAPPDATA%\NVIDIA\DXCache\*.nvph` views out of the process working set
/// once at quiet times only ([`quiet_now`]).
fn quiet_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_DRIVER_CACHE_QUIET").is_ok_and(|v| {
            let v = v.trim();
            v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true")
        });
        if on {
            tracing::info!(
                "driver shader cache: views taken out at quiet times only, at the menu after the warm-up or 120 s into the world (LARP_DRIVER_CACHE_QUIET=1)"
            );
        }
        on
    })
}

/// Tracks world entry using draw-rate deltas (`draws/sec`) rather than the
/// monotonic cumulative counter `draw::drawn()`, so extended time in the menu
/// never falsely latches world entry.
#[derive(Default)]
struct WorldTracker {
    last_sample: Option<(Instant, u64)>,
    world_at: Option<Instant>,
}

impl WorldTracker {
    fn observe(&mut self, drawn: u64, now: Instant) -> Option<Duration> {
        if let Some(at) = self.world_at {
            return Some(now.saturating_duration_since(at));
        }
        match self.last_sample {
            None => {
                self.last_sample = Some((now, drawn));
                None
            }
            Some((prev_at, prev_drawn)) => {
                let elapsed = now.saturating_duration_since(prev_at);
                if elapsed < WORLD_SAMPLE_WINDOW {
                    return None;
                }
                let delta = drawn.saturating_sub(prev_drawn);
                self.last_sample = Some((now, drawn));
                let rate = ((delta as u128) * 1_000) / elapsed.as_millis().max(1);
                if rate >= u128::from(WORLD_DRAWS_PER_SEC) {
                    self.world_at = Some(now);
                    Some(Duration::ZERO)
                } else {
                    None
                }
            }
        }
    }
}

/// Whether now is a quiet time for a trim: `held` the warm-up held the title
/// at some point and `holding` it holds it now, `world` the time since the
/// world was first seen (none: not yet).
fn quiet(held: bool, holding: bool, world: Option<Duration>) -> bool {
    if holding {
        return false;
    }
    match world {
        Some(t) => t >= QUIET_AFTER_WORLD,
        None => held,
    }
}

/// [`quiet`] now (polled every second while a trim waits).
fn quiet_now() -> bool {
    static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static TRACKER: Mutex<WorldTracker> = Mutex::new(WorldTracker { last_sample: None, world_at: None });
    let holding = crate::pipeline::holding_input();
    if holding {
        HELD.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let world = TRACKER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .observe(crate::draw::drawn(), Instant::now());
    quiet(HELD.load(std::sync::atomic::Ordering::Relaxed), holding, world)
}

/// Whether a mapped file is the driver's shader cache, by its path as the
/// system gives it (`\Device\HarddiskVolume3\Users\...\NVIDIA\DXCache\x.nvph`).
fn is_driver_cache(path: &str) -> bool {
    path.to_ascii_lowercase().contains("\\nvidia\\dxcache\\")
}

/// Starts the thread once when `LARP_DRIVER_CACHE_QUIET=1` is enabled (called from the frame line's second).
pub(crate) fn second() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        if !quiet_on() {
            return;
        }
        let _ = std::thread::Builder::new()
            .name("larp driver cache trim".into())
            .spawn(run);
    });
}

fn run() {
    let mut done = Vec::new();
    for _ in 0..LOOKS {
        std::thread::sleep(Duration::from_secs(SCAN_EVERY_SECS));
        let views = fresh(find(), &done);
        let views = if !views.is_empty() && !quiet_now() {
            while !quiet_now() {
                std::thread::sleep(Duration::from_secs(1));
            }
            fresh(find(), &done)
        } else {
            views
        };
        if !views.is_empty() {
            let before = working_set();
            for &(base, len) in &views {
                take_out(base, len, Duration::from_millis(2));
            }
            let after = working_set();
            let mb = |b: u64| b >> 20;
            done.extend(views.iter().map(|v| v.0));
            tracing::info!(
                "driver shader cache: {} views of {} MB taken out of the working set once; the working set {} -> {} MB",
                views.len(),
                mb(views.iter().map(|v| v.1 as u64).sum()),
                mb(before),
                mb(after),
            );
        }
    }
}

/// The views of `found` whose base is not among those taken out already.
fn fresh(found: Vec<(usize, usize)>, done: &[usize]) -> Vec<(usize, usize)> {
    found.into_iter().filter(|v| !done.contains(&v.0)).collect()
}

/// The views of the driver's shader cache in the process: base and length.
fn find() -> Vec<(usize, usize)> {
    use windows_sys::Win32::System::Memory::{MEM_MAPPED, MEMORY_BASIC_INFORMATION, VirtualQuery};
    use windows_sys::Win32::System::ProcessStatus::K32GetMappedFileNameW;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut views = Vec::new();
    let mut at = 0usize;
    let mut name = [0u16; 1024];
    loop {
        // SAFETY: plain data filled in by the query.
        let mut m: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a valid out pointer of the right size.
        if unsafe { VirtualQuery(at as *const _, &mut m, size_of_val(&m)) } == 0 {
            break;
        }
        let base = m.BaseAddress as usize;
        // One entry per view: its first region (a view's regions share its allocation base).
        if m.Type == MEM_MAPPED && m.AllocationBase as usize == base {
            // SAFETY: our own process; `name` holds that many characters.
            let n = unsafe {
                K32GetMappedFileNameW(
                    GetCurrentProcess(),
                    base as *const _,
                    name.as_mut_ptr(),
                    name.len() as u32,
                )
            };
            if n > 0 && is_driver_cache(&String::from_utf16_lossy(&name[..n as usize])) {
                views.push((base, view_len(base)));
            }
        }
        match base.checked_add(m.RegionSize) {
            Some(next) if next > at => at = next,
            _ => break,
        }
    }
    views
}

/// The length of the view at `base`: its regions while they share it as
/// their allocation base.
fn view_len(base: usize) -> usize {
    use windows_sys::Win32::System::Memory::{MEMORY_BASIC_INFORMATION, VirtualQuery};
    let mut at = base;
    loop {
        // SAFETY: plain data filled in by the query.
        let mut m: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a valid out pointer of the right size.
        if unsafe { VirtualQuery(at as *const _, &mut m, size_of_val(&m)) } == 0
            || m.AllocationBase as usize != base
        {
            return at - base;
        }
        at = m.BaseAddress as usize + m.RegionSize;
    }
}

/// Takes `[base, base + len)` out of the working set, [`PIECE`] bytes at a
/// time with `pause` between.
fn take_out(base: usize, len: usize, pause: Duration) {
    use windows_sys::Win32::System::Memory::VirtualUnlock;
    let mut at = base;
    while at < base + len {
        let n = PIECE.min(base + len - at);
        // SAFETY: a view of the process's own; on memory that is not locked the call
        // fails with ERROR_NOT_LOCKED and has taken the pages out of the working set.
        unsafe { VirtualUnlock(at as *const _, n) };
        at += n;
        std::thread::sleep(pause);
    }
}

/// The process's working set in bytes.
fn working_set() -> u64 {
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: our own process and a sized structure.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    c.WorkingSetSize as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_wait_for_a_quiet_time() {
        // During the warm-up: never.
        assert!(!quiet(true, true, None));
        assert!(!quiet(true, true, Some(Duration::from_secs(600))));
        // At the menu after the warm-up: yes; no warm-up seen: wait for the world.
        assert!(quiet(true, false, None));
        assert!(!quiet(false, false, None));
        // The world's first two minutes: no; after: yes.
        assert!(!quiet(true, false, Some(Duration::from_secs(9))));
        assert!(quiet(false, false, Some(QUIET_AFTER_WORLD)));
    }

    #[test]
    fn world_tracker_ignores_cumulative_menu_draws_and_latches_on_world_rate() {
        let mut tracker = WorldTracker::default();
        let t0 = Instant::now();
        // Prime the tracker at launch.
        assert_eq!(tracker.observe(0, t0), None);

        // 10 minutes in the menu at 100 draws/sec = 60,000 cumulative draws (>> 1,000):
        // must NOT trigger world entry so the menu-after-warmup branch stays reachable.
        let mut drawn = 0u64;
        for sec in 1..=600u64 {
            drawn += 100;
            assert_eq!(tracker.observe(drawn, t0 + Duration::from_secs(sec)), None);
        }
        assert!(quiet(true, false, None));

        // Enter the world: +50,000 draws in 1 s latches world entry.
        let enter_at = t0 + Duration::from_secs(601);
        assert_eq!(tracker.observe(drawn + 50_000, enter_at), Some(Duration::ZERO));
        assert!(!quiet(true, false, Some(Duration::ZERO)));

        // Still held 119 s into the world, quiet once 120 s have elapsed.
        assert_eq!(
            tracker.observe(drawn + 50_000, enter_at + Duration::from_secs(119)),
            Some(Duration::from_secs(119)),
        );
        assert!(!quiet(true, false, Some(Duration::from_secs(119))));
        assert_eq!(
            tracker.observe(drawn + 50_000, enter_at + QUIET_AFTER_WORLD),
            Some(QUIET_AFTER_WORLD),
        );
        assert!(quiet(false, false, Some(QUIET_AFTER_WORLD)));
    }

    #[test]
    fn a_view_is_taken_out_once() {
        let found = vec![(0x1000_0000, 8 << 30), (0x9000_0000, 2 << 30)];
        assert_eq!(fresh(found.clone(), &[]), found);
        assert_eq!(
            fresh(found.clone(), &[0x1000_0000]),
            vec![(0x9000_0000, 2 << 30)]
        );
        assert!(fresh(found, &[0x1000_0000, 0x9000_0000]).is_empty());
    }

    #[test]
    fn names_the_driver_cache() {
        assert!(is_driver_cache(
            r"\Device\HarddiskVolume3\Users\x\AppData\Local\NVIDIA\DXCache\408da91c99a368bd.nvph"
        ));
        assert!(is_driver_cache(
            r"\Device\HarddiskVolume3\Users\x\AppData\Local\NVIDIA\DxCache\0002a91c.nvph"
        ));
        assert!(!is_driver_cache(
            r"\Device\HarddiskVolume3\Users\x\AppData\Local\D3DSCache\31ef\a.dxcache-shm"
        ));
        assert!(!is_driver_cache(
            r"\Device\HarddiskVolume3\Windows\System32\locale.nls"
        ));
    }

    /// A touched view of a section is in the working set, and out of it
    /// after `take_out`; its bytes stay readable.
    #[test]
    fn takes_a_view_out_of_the_working_set() {
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Memory::{
            CreateFileMappingW, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
            PAGE_READWRITE, UnmapViewOfFile,
        };
        use windows_sys::Win32::System::ProcessStatus::K32QueryWorkingSetEx;
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        const LEN: usize = 8 << 20;
        let resident = |base: usize| {
            let mut q: Vec<[usize; 2]> = (0..LEN / 4096).map(|i| [base + i * 4096, 0]).collect();
            // SAFETY: our own process; `q` holds that many entries of two words.
            assert!(
                unsafe {
                    K32QueryWorkingSetEx(
                        GetCurrentProcess(),
                        q.as_mut_ptr().cast(),
                        (q.len() * 16) as u32,
                    )
                } != 0
            );
            q.iter().filter(|e| e[1] & 1 != 0).count()
        };
        // SAFETY: a section of ours, mapped, written, read and unmapped here.
        unsafe {
            let section = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                std::ptr::null(),
                PAGE_READWRITE,
                0,
                LEN as u32,
                std::ptr::null(),
            );
            assert!(!section.is_null());
            let view = MapViewOfFile(section, FILE_MAP_WRITE, 0, 0, LEN).Value as *mut u8;
            assert!(!view.is_null());
            for i in (0..LEN).step_by(4096) {
                view.add(i).write(i as u8 | 1);
            }
            let base = view as usize;
            assert_eq!(resident(base), LEN / 4096);
            assert_eq!(view_len(base), LEN);
            take_out(base, LEN, Duration::ZERO);
            assert!(
                resident(base) < LEN / 4096 / 8,
                "{} pages still in the working set",
                resident(base)
            );
            assert!(
                (0..LEN)
                    .step_by(4096)
                    .all(|i| view.add(i).read() == i as u8 | 1)
            );
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: view.cast() });
            CloseHandle(section);
        }
    }
}
