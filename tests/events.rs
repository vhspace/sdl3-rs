use sdl3::event;
use std::sync::Mutex;

// Since only one `Sdl` context instance can be created at a time, running tests in parallel causes
// 'Cannot initialize `Sdl` more than once at a time' error. To avoid it, run tests in serial by
// locking this mutex.
static CONTEXT_MUTEX: Mutex<()> = Mutex::new(());

#[test]
fn test_events() {
    let _lock = CONTEXT_MUTEX.lock();
    let sdl = sdl3::init().unwrap();
    let ev = sdl.event().unwrap();
    let mut ep = sdl.event_pump().unwrap();

    test1(&ev);
    test2(&ev, &mut ep);

    drop(ev);
    drop(ep);

    // event subsystem needs to be dropped before we can add Custom User Event (only after a poll)
    let ev = sdl.event().unwrap();
    let mut ep = sdl.event_pump().unwrap();

    test3(&ev);
    test4(&ev, &mut ep);
    test5(&ev, &mut ep);
    test6(&ev, &mut ep);
}

fn test1(ev: &sdl3::EventSubsystem) {
    let user_event1_id = unsafe { ev.register_event().unwrap() };
    let user_event2_id = unsafe { ev.register_event().unwrap() };
    assert_ne!(user_event1_id, user_event2_id);
}

fn test2(ev: &sdl3::EventSubsystem, ep: &mut sdl3::EventPump) {
    let user_event_id = unsafe { ev.register_event().unwrap() };

    let event = event::Event::User {
        timestamp: 0,
        window_id: 0,
        type_: user_event_id,
        code: 456,
        data1: 0x12_34 as *mut libc::c_void,
        data2: 0x56_78 as *mut libc::c_void,
    };

    let (w1, t1, c1, a1, a2) = match event {
        event::Event::User {
            window_id: w1,
            type_: t1,
            code: c1,
            data1: a1,
            data2: a2,
            ..
        } => (w1, t1, c1, a1, a2),
        _ => panic!("expected user event"),
    };
    ev.push_event(event.clone()).unwrap();
    let received = ep.poll_event().unwrap();
    // Do not check for timestamp here because it is always modified by
    // SDL_PushEvent.
    match &received {
        &event::Event::User {
            window_id: w2,
            type_: t2,
            code: c2,
            data1: b1,
            data2: b2,
            ..
        } => {
            assert_eq!(w1, w2);
            assert_eq!(t1, t2);
            assert_eq!(c1, c2);
            assert_eq!(a1, b1);
            assert_eq!(a2, b2);
        }
        other => panic!("Received non User event: {other:?}"),
    }
}

#[allow(unused)]
struct SomeEventTypeTest3 {
    a: u32,
}

#[allow(unused)]
struct SomeOtherEventTypeTest3 {
    b: u32,
}

fn test3(ev: &sdl3::EventSubsystem) {
    ev.register_custom_event::<SomeEventTypeTest3>().unwrap();
    ev.register_custom_event::<SomeOtherEventTypeTest3>()
        .unwrap();

    assert!(ev.register_custom_event::<SomeEventTypeTest3>().is_err());
}

struct SomeEventTypeTest4 {
    a: u32,
}

fn test4(ev: &sdl3::EventSubsystem, ep: &mut sdl3::EventPump) {
    ev.register_custom_event::<SomeEventTypeTest4>().unwrap();
    let event = SomeEventTypeTest4 { a: 42 };
    ev.push_custom_event(event).unwrap();

    let received = ep.poll_event().unwrap();
    if received.is_user_event() {
        let e2 = received.as_user_event_type::<SomeEventTypeTest4>().unwrap();
        assert_eq!(e2.a, 42);
    }
}

/// Polling stops at the end of the batch SDL started earlier, so one pass may not get there.
fn next_user_event(ep: &mut sdl3::EventPump) -> event::Event {
    (0..3)
        .find_map(|_| ep.poll_iter().find(|e| e.is_user_event()))
        .unwrap()
}

struct SomeEventTypeTest5 {
    text: String,
}

/// The payload can only be taken once, no matter how many copies of the event there are.
fn test5(ev: &sdl3::EventSubsystem, ep: &mut sdl3::EventPump) {
    ev.register_custom_event::<SomeEventTypeTest5>().unwrap();
    ev.push_custom_event(SomeEventTypeTest5 {
        text: "hello".to_owned(),
    })
    .unwrap();

    let received = next_user_event(ep);
    let copy = received.clone();

    // Asking for the wrong type leaves the payload alone.
    assert!(received
        .as_user_event_type::<SomeEventTypeTest4>()
        .is_none());

    let payload = received.as_user_event_type::<SomeEventTypeTest5>().unwrap();
    assert!(received
        .as_user_event_type::<SomeEventTypeTest5>()
        .is_none());
    assert!(copy.as_user_event_type::<SomeEventTypeTest5>().is_none());
    assert_eq!(payload.text, "hello");
}

/// User events that didn't come from `push_custom_event` have no payload to take.
fn test6(ev: &sdl3::EventSubsystem, ep: &mut sdl3::EventPump) {
    let type_ = unsafe { ev.register_event().unwrap() };
    ev.push_event(event::Event::User {
        timestamp: 0,
        window_id: 0,
        type_,
        code: 0,
        data1: 0x1234 as *mut _,
        data2: 0x5678 as *mut _,
    })
    .unwrap();

    let received = next_user_event(ep);
    assert!(received
        .as_user_event_type::<SomeEventTypeTest5>()
        .is_none());
}

#[test]
fn test_event_sender_no_subsystem() {
    let _lock = CONTEXT_MUTEX.lock();
    let sdl = sdl3::init().unwrap();
    let ev = sdl.event().unwrap();
    let tx = ev.event_sender();

    assert!(tx
        .push_event(sdl3::event::Event::Window {
            timestamp: 0,
            window_id: 0,
            win_event: sdl3::event::WindowEvent::Shown,
        })
        .is_ok());

    drop(ev);

    // Should return an error now the evet subsystem has been shut down
    assert!(tx
        .push_event(sdl3::event::Event::Window {
            timestamp: 0,
            window_id: 0,
            win_event: sdl3::event::WindowEvent::Hidden,
        })
        .is_err());
}
