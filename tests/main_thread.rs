// The check is off in `test-mode`.
#![cfg(not(feature = "test-mode"))]

use std::sync::mpsc::channel;
use std::thread;

/// Once SDL has quit, another thread can become the main thread. The old one can't come back while
/// that thread is using SDL.
#[test]
fn former_main_thread_cannot_init_again() {
    drop(sdl3::init().unwrap());

    let (ready_tx, ready_rx) = channel();
    let (done_tx, done_rx) = channel::<()>();
    let other = thread::spawn(move || {
        let _sdl = sdl3::init().unwrap();
        ready_tx.send(()).unwrap();
        let _ = done_rx.recv();
    });
    ready_rx.recv().unwrap();

    let second = sdl3::init().map(drop);
    drop(done_tx);
    other.join().unwrap();
    assert!(second.is_err());

    // Free again now that the other thread is done.
    sdl3::init().unwrap();
}
