//! Ticks, delays, the performance counter and timer callbacks.

use crate::sys;
use libc::c_void;
use std::collections::BTreeMap;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};

type CallbackSlot = Arc<Mutex<Option<TimerCallback>>>;

/// Callbacks of all live timers. SDL is given a key into this map rather than a pointer, since
/// `SDL_RemoveTimer` doesn't wait for a callback that is running or about to run.
static CALLBACKS: Mutex<BTreeMap<usize, CallbackSlot>> = Mutex::new(BTreeMap::new());
static NEXT_KEY: AtomicUsize = AtomicUsize::new(0);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Constructs a new timer using the boxed closure `callback`.
///
/// The timer is started immediately and will be canceled either:
///
/// * When the timer is dropped.
/// * When the callback returns a non-positive continuation interval.
///
/// The callback is run in a thread that is created and managed internally
/// by SDL3 from C. The callback **must not panic!**
#[must_use = "if unused the Timer will be dropped immediately"]
#[doc(alias = "SDL_AddTimer")]
pub fn add_timer(delay: u32, callback: TimerCallback) -> Timer {
    let key = NEXT_KEY.fetch_add(1, Ordering::Relaxed);
    let slot = Arc::new(Mutex::new(Some(callback)));

    // The callback can fire before SDL_AddTimer returns, so it has to be registered first.
    lock(&CALLBACKS).insert(key, slot);
    let raw =
        unsafe { sys::timer::SDL_AddTimer(delay, Some(c_timer_callback), key as *mut c_void) };

    Timer { key, raw }
}

/// Gets the number of milliseconds elapsed since the timer subsystem was initialized.
///
/// It's recommended to use another library for timekeeping, such as `time`.
#[doc(alias = "SDL_GetTicks")]
pub fn ticks() -> u64 {
    unsafe { sys::timer::SDL_GetTicks() }
}

/// Sleeps the current thread for the specified amount of milliseconds.
///
/// It's recommended to use `std::thread::sleep()` instead.
#[doc(alias = "SDL_Delay")]
pub fn delay(ms: u32) {
    unsafe { sys::timer::SDL_Delay(ms) }
}

#[doc(alias = "SDL_GetPerformanceCounter")]
pub fn performance_counter() -> u64 {
    unsafe { sys::timer::SDL_GetPerformanceCounter() }
}

#[doc(alias = "SDL_GetPerformanceFrequency")]
pub fn performance_frequency() -> u64 {
    unsafe { sys::timer::SDL_GetPerformanceFrequency() }
}

/// Type alias for the timer callback function.
pub type TimerCallback = Box<dyn FnMut() -> u32 + Send + 'static>;

/// A running timer, created by [`add_timer`].
///
/// Dropping it cancels the timer without waiting for the callback: if the callback is already
/// running on SDL's timer thread, it may finish after the drop. In that case the closure is
/// dropped on that thread once the call returns. Use [`Timer::into_inner`] to wait for it instead.
///
/// A timer may be dropped from within its own callback.
pub struct Timer {
    key: usize,
    raw: sys::timer::SDL_TimerID,
}

impl Timer {
    /// Returns the closure as a trait-object and cancels the timer
    /// by consuming it.
    ///
    /// If the callback is currently running, this blocks until it returns. Calling this from
    /// within the timer's own callback, or while holding a lock that the callback needs, will
    /// therefore deadlock (or panic, on targets without threads).
    pub fn into_inner(self) -> TimerCallback {
        let slot = ManuallyDrop::new(self).cancel();
        let callback = lock(&slot).take();
        callback.expect("timer callback already taken")
    }

    /// Must be called only once. The returned slot may own other timers, so it's handed to the
    /// caller to be dropped after the registry is unlocked.
    fn cancel(&self) -> CallbackSlot {
        // On Emscripten, SDL_RemoveTimer frees an entry that SDL still writes to after the callback
        // returns. When called from the callback, let it stop the timer by returning 0 instead.
        let in_callback = cfg!(target_os = "emscripten")
            && lock(&CALLBACKS)
                .get(&self.key)
                .is_some_and(|slot| matches!(slot.try_lock(), Err(TryLockError::WouldBlock)));
        if !in_callback {
            unsafe { sys::timer::SDL_RemoveTimer(self.raw) };
        }

        let slot = lock(&CALLBACKS).remove(&self.key);
        slot.expect("timer canceled twice")
    }
}

impl Drop for Timer {
    #[inline]
    #[doc(alias = "SDL_RemoveTimer")]
    fn drop(&mut self) {
        self.cancel();
    }
}

extern "C" fn c_timer_callback(
    userdata: *mut c_void,
    _timer_id: sys::timer::SDL_TimerID,
    _interval: u32,
) -> u32 {
    let key = userdata as usize;
    let slot = lock(&CALLBACKS).get(&key).cloned();
    let Some(slot) = slot else {
        return 0;
    };

    let interval = match lock(&slot).as_mut() {
        Some(callback) => callback(),
        None => 0,
    };

    // See `Timer::cancel`.
    if cfg!(target_os = "emscripten") && !lock(&CALLBACKS).contains_key(&key) {
        return 0;
    }
    interval
}

#[cfg(not(target_os = "macos"))]
#[cfg(test)]
mod test {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::mpsc::{channel, Sender};
    use std::sync::{Arc, Barrier, Mutex, MutexGuard};
    use std::time::Duration;

    use crate::timer::{add_timer, lock, Timer};

    /// All timers share one SDL thread, so a blocking callback would delay the other tests' timers.
    fn serialize() -> MutexGuard<'static, ()> {
        static SERIAL: Mutex<()> = Mutex::new(());
        lock(&SERIAL)
    }

    /// Reports when the closure that captured it is dropped.
    struct NotifyOnDrop(Sender<()>);

    impl Drop for NotifyOnDrop {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    #[test]
    fn test_timer_runs_multiple_times() {
        let _serial = serialize();
        let _sdl_context = crate::sdl::init().unwrap();
        //let timer_subsystem = sdl_context.timer().unwrap();

        let local_num = Arc::new(Mutex::new(0));
        let timer_num = local_num.clone();

        let _timer = add_timer(
            20,
            Box::new(move || {
                let mut num = timer_num.lock().unwrap();
                if *num < 9 {
                    *num += 1;
                    20
                } else {
                    0
                }
            }),
        );

        std::thread::sleep(Duration::from_millis(250));
        let num = local_num.lock().unwrap();
        assert_eq!(*num, 9);
    }

    #[test]
    fn test_timer_runs_at_least_once() {
        let _serial = serialize();
        let _sdl_context = crate::sdl::init().unwrap();
        //let timer_subsystem = sdl_context.timer().unwrap();

        let local_flag = Arc::new(Mutex::new(false));
        let timer_flag = local_flag.clone();

        let _timer = add_timer(
            20,
            Box::new(move || {
                let mut flag = timer_flag.lock().unwrap();
                *flag = true;
                0
            }),
        );

        std::thread::sleep(Duration::from_millis(50));
        let flag = local_flag.lock().unwrap();
        assert!(*flag);
    }

    #[test]
    fn test_timer_can_be_recreated() {
        let _serial = serialize();
        let _sdl_context = crate::sdl::init().unwrap();
        //let timer_subsystem = sdl_context.timer().unwrap();

        let local_num = Arc::new(Mutex::new(0));
        let timer_num = local_num.clone();

        // Run the timer once and reclaim its closure.
        let timer_1 = add_timer(
            20,
            Box::new(move || {
                let mut num = timer_num.lock().unwrap();
                *num += 1;
                0
            }),
        );

        // Reclaim closure after timer runs.
        std::thread::sleep(Duration::from_millis(50));
        let closure = timer_1.into_inner();

        // Create a second timer and increment again.
        let _timer_2 = add_timer(20, closure);
        std::thread::sleep(Duration::from_millis(50));

        // Check that timer was incremented twice.
        let num = local_num.lock().unwrap();
        assert_eq!(*num, 2);
    }

    #[test]
    fn test_timer_drop_keeps_running_closure_alive() {
        let _serial = serialize();
        let _sdl_context = crate::sdl::init().unwrap();

        let started = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let (dropped_tx, dropped_rx) = channel();

        let timer = add_timer(1, {
            let started = started.clone();
            let release = release.clone();
            let notify = NotifyOnDrop(dropped_tx);
            Box::new(move || {
                let _captured = &notify;
                // Don't touch the captures after `started`, so that a regression fails cleanly.
                let release = release.clone();
                started.clone().wait();
                release.wait();
                0
            })
        });

        started.wait();
        drop(timer);
        let dropped_while_running = dropped_rx.try_recv().is_ok();
        release.wait();

        assert!(!dropped_while_running);
        dropped_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("closure leaked");
    }

    #[test]
    fn test_timer_into_inner_waits_for_running_callback() {
        let _serial = serialize();
        let _sdl_context = crate::sdl::init().unwrap();

        let started = Arc::new(Barrier::new(2));
        let finished = Arc::new(AtomicBool::new(false));

        let timer = add_timer(1, {
            let started = started.clone();
            let finished = finished.clone();
            Box::new(move || {
                started.wait();
                std::thread::sleep(Duration::from_millis(50));
                finished.store(true, Ordering::SeqCst);
                0
            })
        });

        started.wait();
        let _closure = timer.into_inner();
        assert!(finished.load(Ordering::SeqCst));
    }

    #[test]
    fn test_timer_can_be_dropped_from_its_own_callback() {
        let _serial = serialize();
        let _sdl_context = crate::sdl::init().unwrap();

        let own_timer = Arc::new(Mutex::new(None::<Timer>));
        let calls = Arc::new(AtomicU32::new(0));
        let (dropped_tx, dropped_rx) = channel();

        // Held until the timer is stored, in case the callback fires first.
        let mut own_timer_guard = own_timer.lock().unwrap();
        *own_timer_guard = Some(add_timer(1, {
            let own_timer = own_timer.clone();
            let calls = calls.clone();
            let notify = NotifyOnDrop(dropped_tx);
            Box::new(move || {
                let _captured = &notify;
                calls.fetch_add(1, Ordering::SeqCst);
                let timer = own_timer.lock().unwrap().take();
                drop(timer);
                1
            })
        }));
        drop(own_timer_guard);

        dropped_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("closure not dropped");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
