/*!
Event Handling
 */

use std::borrow::ToOwned;
use std::collections::HashMap;
use std::convert::TryFrom;
use std::ffi::{c_char, CStr};
use std::iter::FromIterator;
use std::marker::PhantomData;
use std::mem;
use std::ptr;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use crate::gamepad;
use crate::gamepad::{Axis, Button};
use crate::get_error;
use crate::joystick;
use crate::joystick::{HatState, JoystickId};
use crate::keyboard::Keycode;
use crate::keyboard::Mod;
use crate::keyboard::Scancode;
use crate::mouse;
use crate::mouse::{MouseButton, MouseState, MouseWheelDirection};
use crate::pen::{PenAxis, PenDeviceType, PenInputFlags};
use crate::sys;
use crate::sys::events::SDL_EventFilter;
use crate::video::{Display, Orientation};
use crate::Error;
use libc::c_int;
use libc::c_void;
use sys::events::{
    SDL_DisplayEvent, SDL_EventType, SDL_GamepadAxisEvent, SDL_GamepadButtonEvent,
    SDL_GamepadDeviceEvent, SDL_JoyAxisEvent, SDL_JoyButtonEvent, SDL_JoyDeviceEvent,
    SDL_JoyHatEvent, SDL_KeyboardEvent, SDL_MouseButtonEvent, SDL_MouseMotionEvent,
    SDL_MouseWheelEvent,
};
use sys::everything::SDL_DisplayOrientation;
use sys::gamepad::{SDL_GamepadAxis, SDL_GamepadButton};
use sys::stdinc::Uint16;

struct CustomEventTypeMaps {
    type_id_to_sdl_id: HashMap<::std::any::TypeId, u32>,
    /// Payloads of pushed events that nobody has taken yet, by the number in `data2`.
    payloads: HashMap<usize, CustomEventPayload>,
    last_payload: usize,
}

struct CustomEventPayload {
    type_id: ::std::any::TypeId,
    address: usize,
}

impl CustomEventTypeMaps {
    fn new() -> Self {
        CustomEventTypeMaps {
            type_id_to_sdl_id: HashMap::new(),
            payloads: HashMap::new(),
            last_payload: 0,
        }
    }
}

static CUSTOM_EVENT_TYPES: LazyLock<Mutex<CustomEventTypeMaps>> =
    LazyLock::new(|| Mutex::new(CustomEventTypeMaps::new()));

impl crate::EventSubsystem {
    /// Removes all events in the event queue that match the specified event type.
    #[doc(alias = "SDL_FlushEvent")]
    pub fn flush_event(&self, event_type: EventType) {
        unsafe { sys::events::SDL_FlushEvent(event_type.into()) };
    }

    /// Removes all events in the event queue that match the specified type range.
    #[doc(alias = "SDL_FlushEvents")]
    pub fn flush_events(&self, min_type: u32, max_type: u32) {
        unsafe { sys::events::SDL_FlushEvents(min_type, max_type) };
    }

    /// Reads the events at the front of the event queue, until the maximum amount
    /// of events is read.
    ///
    /// The events will _not_ be removed from the queue.
    ///
    /// # Example
    /// ```no_run
    /// use sdl3::event::Event;
    ///
    /// let sdl_context = sdl3::init().unwrap();
    /// let event_subsystem = sdl_context.event().unwrap();
    ///
    /// // Read up to 1024 events
    /// let events: Vec<Event> = event_subsystem.peek_events(1024);
    ///
    /// // Print each one
    /// for event in events {
    ///     println!("{:?}", event);
    /// }
    /// ```
    #[doc(alias = "SDL_PeepEvents")]
    pub fn peek_events<B>(&self, max_amount: u32) -> B
    where
        B: FromIterator<Event>,
    {
        unsafe {
            let mut events = Vec::with_capacity(max_amount as usize);

            let result = {
                let events_ptr = events.as_mut_ptr();

                sys::events::SDL_PeepEvents(
                    events_ptr,
                    max_amount as c_int,
                    sys::events::SDL_PEEKEVENT,
                    sys::events::SDL_EVENT_FIRST.into(),
                    sys::events::SDL_EVENT_LAST.into(),
                )
            };

            if result < 0 {
                // The only error possible is "Couldn't lock event queue"
                panic!("{}", get_error());
            } else {
                events.set_len(result as usize);

                events.into_iter().map(|e| Event::from_ll(e)).collect()
            }
        }
    }

    /// Pushes an event to the event queue.
    pub fn push_event(&self, event: Event) -> Result<(), Error> {
        self.event_sender().push_event(event)
    }

    /// Register a custom SDL event.
    ///
    /// When pushing a user event, you must make sure that the ``type_`` field is set to a
    /// registered SDL event number.
    ///
    /// The ``code``, ``data1``,  and ``data2`` fields can be used to store user defined data.
    ///
    /// See the [SDL documentation](https://wiki.libsdl.org/SDL_UserEvent) for more information.
    ///
    /// # Example
    /// ```ignore
    /// let sdl = sdl3::init().unwrap();
    /// let ev = sdl.event().unwrap();
    ///
    /// let custom_event_type_id = unsafe { ev.register_event().unwrap() };
    /// let event = sdl3::event::Event::User {
    ///    timestamp: 0,
    ///    window_id: 0,
    ///    type_: custom_event_type_id,
    ///    code: 456,
    ///    data1: 0x1234 as *mut libc::c_void,
    ///    data2: 0x5678 as *mut libc::c_void,
    /// };
    ///
    /// ev.push_event(event);
    ///
    /// ```
    #[inline(always)]
    pub unsafe fn register_event(&self) -> Result<u32, Error> {
        Ok(*self.register_events(1)?.first().unwrap())
    }

    /// Registers custom SDL events.
    ///
    /// Returns an error, if no more user events can be created.
    pub unsafe fn register_events(&self, nr: u32) -> Result<Vec<u32>, Error> {
        let result = sys::events::SDL_RegisterEvents(nr as ::libc::c_int);
        const ERR_NR: u32 = u32::MAX - 1;

        match result {
            ERR_NR => Err(Error(
                "No more user events can be created; SDL_EVENT_LAST reached".to_owned(),
            )),
            _ => {
                let event_ids = (result..(result + nr)).collect();
                Ok(event_ids)
            }
        }
    }

    /// Register a custom event
    ///
    /// It returns an error when the same type is registered twice.
    ///
    /// # Example
    /// See [push_custom_event](#method.push_custom_event)
    #[inline(always)]
    pub fn register_custom_event<T: ::std::any::Any>(&self) -> Result<(), Error> {
        use std::any::TypeId;
        let event_id = *(unsafe { self.register_events(1) })?.first().unwrap();
        let mut cet = CUSTOM_EVENT_TYPES.lock().unwrap();
        let type_id = TypeId::of::<Box<T>>();

        if cet.type_id_to_sdl_id.contains_key(&type_id) {
            return Err(Error(
                "The same event type can not be registered twice!".to_owned(),
            ));
        }

        cet.type_id_to_sdl_id.insert(type_id, event_id);

        Ok(())
    }

    /// Push a custom event
    ///
    /// If the event type ``T`` was not registered using
    /// [register_custom_event](#method.register_custom_event),
    /// this method will panic.
    ///
    /// # Example: pushing and receiving a custom event
    /// ```
    /// struct SomeCustomEvent {
    ///     a: i32
    /// }
    ///
    /// let sdl = sdl3::init().unwrap();
    /// let ev = sdl.event().unwrap();
    /// let mut ep = sdl.event_pump().unwrap();
    ///
    /// ev.register_custom_event::<SomeCustomEvent>().unwrap();
    ///
    /// let event = SomeCustomEvent { a: 42 };
    ///
    /// ev.push_custom_event(event);
    ///
    /// let received = ep.poll_event().unwrap(); // or within a for event in ep.poll_iter()
    /// if received.is_user_event() {
    ///     let e2 = received.as_user_event_type::<SomeCustomEvent>().unwrap();
    ///     assert_eq!(e2.a, 42);
    /// }
    /// ```
    pub fn push_custom_event<T: ::std::any::Any + Send>(&self, event: T) -> Result<(), Error> {
        self.event_sender().push_custom_event(event)
    }

    /// Create an event sender that can be sent to other threads.
    ///
    /// An `EventSender` will not keep the event subsystem alive. If the event subsystem is
    /// shut down calls to `push_event` and `push_custom_event` will return errors.
    pub fn event_sender(&self) -> EventSender {
        EventSender { _priv: () }
    }

    /// Create an event watcher which is called every time an event is added to event queue.
    ///
    /// The watcher is disabled when the return value is dropped.
    /// Just calling this function without binding to a variable immediately disables the watcher.
    /// In order to make it persistent, you have to bind in a variable and keep it until it's no
    /// longer needed.
    ///
    /// # Example: dump every event to stderr
    /// ```text
    /// let sdl = sdl3::init().unwrap();
    /// let ev = sdl.event().unwrap();
    ///
    /// // `let _ = ...` is insufficient, as it is dropped immediately.
    /// let _event_watch = ev.add_event_watch(|event| {
    ///     dbg!(event);
    /// });
    /// ```
    pub fn add_event_watch<CB: EventWatchCallback>(&self, callback: CB) -> EventWatch<CB> {
        EventWatch::add(callback)
    }

    #[doc(alias = "SDL_SetEventEnabled")]
    pub fn set_event_enabled(event_type: EventType, enabled: bool) {
        unsafe { sys::events::SDL_SetEventEnabled(event_type.into(), enabled) };
    }

    #[doc(alias = "SDL_EventEnabled")]
    pub fn event_enabled(event_type: EventType) -> bool {
        unsafe { sys::events::SDL_EventEnabled(event_type.into()) }
    }
}

/// Types of events that can be delivered.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
#[repr(u32)]
pub enum EventType {
    First = sys::events::SDL_EVENT_FIRST.0,

    Quit = sys::events::SDL_EVENT_QUIT.0,
    AppTerminating = sys::events::SDL_EVENT_TERMINATING.0,
    AppLowMemory = sys::events::SDL_EVENT_LOW_MEMORY.0,
    AppWillEnterBackground = sys::events::SDL_EVENT_WILL_ENTER_BACKGROUND.0,
    AppDidEnterBackground = sys::events::SDL_EVENT_DID_ENTER_BACKGROUND.0,
    AppWillEnterForeground = sys::events::SDL_EVENT_WILL_ENTER_FOREGROUND.0,
    AppDidEnterForeground = sys::events::SDL_EVENT_DID_ENTER_FOREGROUND.0,

    DisplayAdded = sys::events::SDL_EVENT_DISPLAY_ADDED.0,
    DisplayRemoved = sys::events::SDL_EVENT_DISPLAY_REMOVED.0,
    DisplayOrientation = sys::events::SDL_EVENT_DISPLAY_ORIENTATION.0,
    DisplayMoved = sys::events::SDL_EVENT_DISPLAY_MOVED.0,
    DisplayDesktopModeChanged = sys::events::SDL_EVENT_DISPLAY_DESKTOP_MODE_CHANGED.0,
    DisplayCurrentModeChanged = sys::events::SDL_EVENT_DISPLAY_CURRENT_MODE_CHANGED.0,
    DisplayContentScaleChanged = sys::events::SDL_EVENT_DISPLAY_CONTENT_SCALE_CHANGED.0,

    WindowShown = sys::events::SDL_EVENT_WINDOW_SHOWN.0,
    WindowHidden = sys::events::SDL_EVENT_WINDOW_HIDDEN.0,
    WindowExposed = sys::events::SDL_EVENT_WINDOW_EXPOSED.0,
    WindowMoved = sys::events::SDL_EVENT_WINDOW_MOVED.0,
    WindowResized = sys::events::SDL_EVENT_WINDOW_RESIZED.0,
    WindowPixelSizeChanged = sys::events::SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED.0,
    WindowMinimized = sys::events::SDL_EVENT_WINDOW_MINIMIZED.0,
    WindowMaximized = sys::events::SDL_EVENT_WINDOW_MAXIMIZED.0,
    WindowOccluded = sys::events::SDL_EVENT_WINDOW_OCCLUDED.0,
    WindowRestored = sys::events::SDL_EVENT_WINDOW_RESTORED.0,
    WindowMouseEnter = sys::events::SDL_EVENT_WINDOW_MOUSE_ENTER.0,
    WindowMouseLeave = sys::events::SDL_EVENT_WINDOW_MOUSE_LEAVE.0,
    WindowFocusGained = sys::events::SDL_EVENT_WINDOW_FOCUS_GAINED.0,
    WindowFocusLost = sys::events::SDL_EVENT_WINDOW_FOCUS_LOST.0,
    WindowCloseRequested = sys::events::SDL_EVENT_WINDOW_CLOSE_REQUESTED.0,
    WindowHitTest = sys::events::SDL_EVENT_WINDOW_HIT_TEST.0,
    WindowICCProfileChanged = sys::events::SDL_EVENT_WINDOW_ICCPROF_CHANGED.0,
    WindowDisplayChanged = sys::events::SDL_EVENT_WINDOW_DISPLAY_CHANGED.0,
    WindowEnterFullscreen = sys::events::SDL_EVENT_WINDOW_ENTER_FULLSCREEN.0,
    WindowLeaveFullscreen = sys::events::SDL_EVENT_WINDOW_LEAVE_FULLSCREEN.0,

    // TODO: SysWM = sys::events::SDL_EVENT_SYSWM .0,
    KeyDown = sys::events::SDL_EVENT_KEY_DOWN.0,
    KeyUp = sys::events::SDL_EVENT_KEY_UP.0,
    TextEditing = sys::events::SDL_EVENT_TEXT_EDITING.0,
    TextInput = sys::events::SDL_EVENT_TEXT_INPUT.0,

    MouseMotion = sys::events::SDL_EVENT_MOUSE_MOTION.0,
    MouseButtonDown = sys::events::SDL_EVENT_MOUSE_BUTTON_DOWN.0,
    MouseButtonUp = sys::events::SDL_EVENT_MOUSE_BUTTON_UP.0,
    MouseWheel = sys::events::SDL_EVENT_MOUSE_WHEEL.0,

    JoyAxisMotion = sys::events::SDL_EVENT_JOYSTICK_AXIS_MOTION.0,
    JoyHatMotion = sys::events::SDL_EVENT_JOYSTICK_HAT_MOTION.0,
    JoyButtonDown = sys::events::SDL_EVENT_JOYSTICK_BUTTON_DOWN.0,
    JoyButtonUp = sys::events::SDL_EVENT_JOYSTICK_BUTTON_UP.0,
    JoyDeviceAdded = sys::events::SDL_EVENT_JOYSTICK_ADDED.0,
    JoyDeviceRemoved = sys::events::SDL_EVENT_JOYSTICK_REMOVED.0,

    GamepadAxisMotion = sys::events::SDL_EVENT_GAMEPAD_AXIS_MOTION.0,
    GamepadButtonDown = sys::events::SDL_EVENT_GAMEPAD_BUTTON_DOWN.0,
    GamepadButtonUp = sys::events::SDL_EVENT_GAMEPAD_BUTTON_UP.0,
    GamepadAdded = sys::events::SDL_EVENT_GAMEPAD_ADDED.0,
    GamepadRemoved = sys::events::SDL_EVENT_GAMEPAD_REMOVED.0,
    GamepadRemapped = sys::events::SDL_EVENT_GAMEPAD_REMAPPED.0,
    GamepadTouchpadDown = sys::events::SDL_EVENT_GAMEPAD_TOUCHPAD_DOWN.0,
    GamepadTouchpadMotion = sys::events::SDL_EVENT_GAMEPAD_TOUCHPAD_MOTION.0,
    GamepadTouchpadUp = sys::events::SDL_EVENT_GAMEPAD_TOUCHPAD_UP.0,
    /// Needs the `hidapi` feature.
    #[cfg(feature = "hidapi")]
    GamepadSensorUpdated = sys::events::SDL_EVENT_GAMEPAD_SENSOR_UPDATE.0,

    FingerDown = sys::events::SDL_EVENT_FINGER_DOWN.0,
    FingerUp = sys::events::SDL_EVENT_FINGER_UP.0,
    FingerMotion = sys::events::SDL_EVENT_FINGER_MOTION.0,
    FingerCanceled = sys::events::SDL_EVENT_FINGER_CANCELED.0,
    // the old SDL2 gesture events were removed from SDL3
    // (https://github.com/libsdl-org/SDL_gesture); SDL 3.4 added pinch instead
    PinchBegin = sys::events::SDL_EVENT_PINCH_BEGIN.0,
    PinchUpdate = sys::events::SDL_EVENT_PINCH_UPDATE.0,
    PinchEnd = sys::events::SDL_EVENT_PINCH_END.0,
    ClipboardUpdate = sys::events::SDL_EVENT_CLIPBOARD_UPDATE.0,
    DropFile = sys::events::SDL_EVENT_DROP_FILE.0,
    DropText = sys::events::SDL_EVENT_DROP_TEXT.0,
    DropBegin = sys::events::SDL_EVENT_DROP_BEGIN.0,
    DropComplete = sys::events::SDL_EVENT_DROP_COMPLETE.0,
    DropPosition = sys::events::SDL_EVENT_DROP_POSITION.0,

    AudioDeviceAdded = sys::events::SDL_EVENT_AUDIO_DEVICE_ADDED.0,
    AudioDeviceRemoved = sys::events::SDL_EVENT_AUDIO_DEVICE_REMOVED.0,

    PenProximityIn = sys::events::SDL_EVENT_PEN_PROXIMITY_IN.0,
    PenProximityOut = sys::events::SDL_EVENT_PEN_PROXIMITY_OUT.0,
    PenDown = sys::events::SDL_EVENT_PEN_DOWN.0,
    PenUp = sys::events::SDL_EVENT_PEN_UP.0,
    PenButtonUp = sys::events::SDL_EVENT_PEN_BUTTON_UP.0,
    PenButtonDown = sys::events::SDL_EVENT_PEN_BUTTON_DOWN.0,
    PenMotion = sys::events::SDL_EVENT_PEN_MOTION.0,
    PenAxis = sys::events::SDL_EVENT_PEN_AXIS.0,

    RenderTargetsReset = sys::events::SDL_EVENT_RENDER_TARGETS_RESET.0,
    RenderDeviceReset = sys::events::SDL_EVENT_RENDER_DEVICE_RESET.0,
    RenderDeviceLost = sys::events::SDL_EVENT_RENDER_DEVICE_LOST.0,

    User = sys::events::SDL_EVENT_USER.0,
    Last = sys::events::SDL_EVENT_LAST.0,
}

impl From<EventType> for u32 {
    fn from(t: EventType) -> u32 {
        t as u32
    }
}
impl From<EventType> for SDL_EventType {
    fn from(t: EventType) -> SDL_EventType {
        SDL_EventType(t as u32)
    }
}

impl TryFrom<u32> for EventType {
    type Error = ();

    fn try_from(n: u32) -> Result<Self, Self::Error> {
        use self::EventType::*;
        use crate::sys::events::*;

        Ok(match SDL_EventType(n) {
            SDL_EVENT_FIRST => First,

            SDL_EVENT_QUIT => Quit,
            SDL_EVENT_TERMINATING => AppTerminating,
            SDL_EVENT_LOW_MEMORY => AppLowMemory,
            SDL_EVENT_WILL_ENTER_BACKGROUND => AppWillEnterBackground,
            SDL_EVENT_DID_ENTER_BACKGROUND => AppDidEnterBackground,
            SDL_EVENT_WILL_ENTER_FOREGROUND => AppWillEnterForeground,
            SDL_EVENT_DID_ENTER_FOREGROUND => AppDidEnterForeground,

            SDL_EVENT_DISPLAY_ADDED => DisplayAdded,
            SDL_EVENT_DISPLAY_REMOVED => DisplayRemoved,
            SDL_EVENT_DISPLAY_ORIENTATION => DisplayOrientation,
            SDL_EVENT_DISPLAY_MOVED => DisplayMoved,
            SDL_EVENT_DISPLAY_DESKTOP_MODE_CHANGED => DisplayDesktopModeChanged,
            SDL_EVENT_DISPLAY_CURRENT_MODE_CHANGED => DisplayCurrentModeChanged,
            SDL_EVENT_DISPLAY_CONTENT_SCALE_CHANGED => DisplayContentScaleChanged,

            SDL_EVENT_WINDOW_SHOWN => WindowShown,
            SDL_EVENT_WINDOW_HIDDEN => WindowHidden,
            SDL_EVENT_WINDOW_EXPOSED => WindowExposed,
            SDL_EVENT_WINDOW_MOVED => WindowMoved,
            SDL_EVENT_WINDOW_RESIZED => WindowResized,
            SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED => WindowPixelSizeChanged,
            SDL_EVENT_WINDOW_MINIMIZED => WindowMinimized,
            SDL_EVENT_WINDOW_MAXIMIZED => WindowMaximized,
            SDL_EVENT_WINDOW_OCCLUDED => WindowOccluded,
            SDL_EVENT_WINDOW_RESTORED => WindowRestored,
            SDL_EVENT_WINDOW_MOUSE_ENTER => WindowMouseEnter,
            SDL_EVENT_WINDOW_MOUSE_LEAVE => WindowMouseLeave,
            SDL_EVENT_WINDOW_FOCUS_GAINED => WindowFocusGained,
            SDL_EVENT_WINDOW_FOCUS_LOST => WindowFocusLost,
            SDL_EVENT_WINDOW_CLOSE_REQUESTED => WindowCloseRequested,
            SDL_EVENT_WINDOW_HIT_TEST => WindowHitTest,
            SDL_EVENT_WINDOW_ICCPROF_CHANGED => WindowICCProfileChanged,
            SDL_EVENT_WINDOW_DISPLAY_CHANGED => WindowDisplayChanged,
            SDL_EVENT_WINDOW_ENTER_FULLSCREEN => WindowEnterFullscreen,
            SDL_EVENT_WINDOW_LEAVE_FULLSCREEN => WindowLeaveFullscreen,

            SDL_EVENT_KEY_DOWN => KeyDown,
            SDL_EVENT_KEY_UP => KeyUp,
            SDL_EVENT_TEXT_EDITING => TextEditing,
            SDL_EVENT_TEXT_INPUT => TextInput,

            SDL_EVENT_MOUSE_MOTION => MouseMotion,
            SDL_EVENT_MOUSE_BUTTON_DOWN => MouseButtonDown,
            SDL_EVENT_MOUSE_BUTTON_UP => MouseButtonUp,
            SDL_EVENT_MOUSE_WHEEL => MouseWheel,

            SDL_EVENT_JOYSTICK_AXIS_MOTION => JoyAxisMotion,
            SDL_EVENT_JOYSTICK_HAT_MOTION => JoyHatMotion,
            SDL_EVENT_JOYSTICK_BUTTON_DOWN => JoyButtonDown,
            SDL_EVENT_JOYSTICK_BUTTON_UP => JoyButtonUp,
            SDL_EVENT_JOYSTICK_ADDED => JoyDeviceAdded,
            SDL_EVENT_JOYSTICK_REMOVED => JoyDeviceRemoved,

            SDL_EVENT_GAMEPAD_AXIS_MOTION => GamepadAxisMotion,
            SDL_EVENT_GAMEPAD_BUTTON_DOWN => GamepadButtonDown,
            SDL_EVENT_GAMEPAD_BUTTON_UP => GamepadButtonUp,
            SDL_EVENT_GAMEPAD_ADDED => GamepadAdded,
            SDL_EVENT_GAMEPAD_REMOVED => GamepadRemoved,
            SDL_EVENT_GAMEPAD_REMAPPED => GamepadRemapped,
            SDL_EVENT_GAMEPAD_TOUCHPAD_DOWN => GamepadTouchpadDown,
            SDL_EVENT_GAMEPAD_TOUCHPAD_MOTION => GamepadTouchpadMotion,
            SDL_EVENT_GAMEPAD_TOUCHPAD_UP => GamepadTouchpadUp,
            #[cfg(feature = "hidapi")]
            SDL_EVENT_GAMEPAD_SENSOR_UPDATE => GamepadSensorUpdated,

            SDL_EVENT_FINGER_DOWN => FingerDown,
            SDL_EVENT_FINGER_UP => FingerUp,
            SDL_EVENT_FINGER_MOTION => FingerMotion,
            SDL_EVENT_FINGER_CANCELED => FingerCanceled,
            SDL_EVENT_PINCH_BEGIN => PinchBegin,
            SDL_EVENT_PINCH_UPDATE => PinchUpdate,
            SDL_EVENT_PINCH_END => PinchEnd,

            SDL_EVENT_CLIPBOARD_UPDATE => ClipboardUpdate,
            SDL_EVENT_DROP_FILE => DropFile,
            SDL_EVENT_DROP_TEXT => DropText,
            SDL_EVENT_DROP_BEGIN => DropBegin,
            SDL_EVENT_DROP_COMPLETE => DropComplete,
            SDL_EVENT_DROP_POSITION => DropPosition,

            SDL_EVENT_AUDIO_DEVICE_ADDED => AudioDeviceAdded,
            SDL_EVENT_AUDIO_DEVICE_REMOVED => AudioDeviceRemoved,

            SDL_EVENT_PEN_PROXIMITY_IN => PenProximityIn,
            SDL_EVENT_PEN_PROXIMITY_OUT => PenProximityOut,
            SDL_EVENT_PEN_DOWN => PenDown,
            SDL_EVENT_PEN_UP => PenUp,
            SDL_EVENT_PEN_BUTTON_UP => PenButtonUp,
            SDL_EVENT_PEN_BUTTON_DOWN => PenButtonDown,
            SDL_EVENT_PEN_MOTION => PenMotion,
            SDL_EVENT_PEN_AXIS => PenAxis,

            SDL_EVENT_RENDER_TARGETS_RESET => RenderTargetsReset,
            SDL_EVENT_RENDER_DEVICE_RESET => RenderDeviceReset,
            SDL_EVENT_RENDER_DEVICE_LOST => RenderDeviceLost,

            SDL_EVENT_USER => User,
            SDL_EVENT_LAST => Last,

            _ => return Err(()),
        })
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
/// An enum of display events.
pub enum DisplayEvent {
    None,
    Orientation(Orientation),
    Added,
    Removed,
    Moved,
    DesktopModeChanged,
    CurrentModeChanged,
    ContentScaleChanged,
}

impl DisplayEvent {
    #[allow(clippy::match_same_arms)]
    fn from_ll(id: u32, data1: i32) -> DisplayEvent {
        match SDL_EventType(id) {
            sys::events::SDL_EVENT_DISPLAY_ORIENTATION => {
                let orientation = if data1 > SDL_DisplayOrientation::PORTRAIT_FLIPPED.0 {
                    Orientation::Unknown
                } else {
                    let sdl_orientation = SDL_DisplayOrientation(data1);
                    Orientation::from_ll(sdl_orientation)
                };
                DisplayEvent::Orientation(orientation)
            }
            sys::events::SDL_EVENT_DISPLAY_ADDED => DisplayEvent::Added,
            sys::events::SDL_EVENT_DISPLAY_REMOVED => DisplayEvent::Removed,
            sys::events::SDL_EVENT_DISPLAY_MOVED => DisplayEvent::Moved,
            sys::events::SDL_EVENT_DISPLAY_DESKTOP_MODE_CHANGED => DisplayEvent::DesktopModeChanged,
            sys::events::SDL_EVENT_DISPLAY_CURRENT_MODE_CHANGED => DisplayEvent::CurrentModeChanged,
            sys::events::SDL_EVENT_DISPLAY_CONTENT_SCALE_CHANGED => {
                DisplayEvent::ContentScaleChanged
            }
            _ => DisplayEvent::None,
        }
    }

    fn to_ll(self) -> (u32, i32) {
        match self {
            DisplayEvent::Orientation(orientation) => (
                sys::events::SDL_EVENT_DISPLAY_ORIENTATION.into(),
                orientation.to_ll().into(),
            ),
            DisplayEvent::Added => (sys::events::SDL_EVENT_DISPLAY_ADDED.into(), 0),
            DisplayEvent::Removed => (sys::events::SDL_EVENT_DISPLAY_REMOVED.into(), 0),
            DisplayEvent::None => panic!("DisplayEvent::None cannot be converted"),
            DisplayEvent::Moved => (sys::events::SDL_EVENT_DISPLAY_MOVED.into(), 0),
            DisplayEvent::DesktopModeChanged => (
                sys::events::SDL_EVENT_DISPLAY_DESKTOP_MODE_CHANGED.into(),
                0,
            ),
            DisplayEvent::CurrentModeChanged => (
                sys::events::SDL_EVENT_DISPLAY_CURRENT_MODE_CHANGED.into(),
                0,
            ),
            DisplayEvent::ContentScaleChanged => (
                sys::events::SDL_EVENT_DISPLAY_CONTENT_SCALE_CHANGED.into(),
                0,
            ),
        }
    }

    pub fn is_same_kind_as(&self, other: &DisplayEvent) -> bool {
        matches!(
            (self, other),
            (Self::None, Self::None)
                | (Self::Orientation(_), Self::Orientation(_))
                | (Self::Added, Self::Added)
                | (Self::Removed, Self::Removed)
        )
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
/// An enum of window events.
pub enum WindowEvent {
    None,
    Shown,
    Hidden,
    Exposed,
    Moved(i32, i32),
    Resized(i32, i32),
    PixelSizeChanged(i32, i32),
    Minimized,
    Maximized,
    Occluded,
    Restored,
    MouseEnter,
    MouseLeave,
    FocusGained,
    FocusLost,
    CloseRequested,
    HitTest(i32, i32),
    ICCProfChanged,
    DisplayChanged(i32),
    EnterFullscreen,
    LeaveFullscreen,
}

impl WindowEvent {
    #[allow(clippy::match_same_arms)]
    fn from_ll(id: u32, data1: i32, data2: i32) -> WindowEvent {
        match EventType::try_from(id) {
            Ok(ev) => match ev {
                EventType::WindowShown => WindowEvent::Shown,
                EventType::WindowHidden => WindowEvent::Hidden,
                EventType::WindowExposed => WindowEvent::Exposed,
                EventType::WindowMoved => WindowEvent::Moved(data1, data2),
                EventType::WindowResized => WindowEvent::Resized(data1, data2),
                EventType::WindowPixelSizeChanged => WindowEvent::PixelSizeChanged(data1, data2),
                EventType::WindowMinimized => WindowEvent::Minimized,
                EventType::WindowMaximized => WindowEvent::Maximized,
                EventType::WindowOccluded => WindowEvent::Occluded,
                EventType::WindowRestored => WindowEvent::Restored,
                EventType::WindowMouseEnter => WindowEvent::MouseEnter,
                EventType::WindowMouseLeave => WindowEvent::MouseLeave,
                EventType::WindowFocusGained => WindowEvent::FocusGained,
                EventType::WindowFocusLost => WindowEvent::FocusLost,
                EventType::WindowCloseRequested => WindowEvent::CloseRequested,
                EventType::WindowHitTest => WindowEvent::HitTest(data1, data2),
                EventType::WindowICCProfileChanged => WindowEvent::ICCProfChanged,
                EventType::WindowDisplayChanged => WindowEvent::DisplayChanged(data1),
                EventType::WindowEnterFullscreen => WindowEvent::EnterFullscreen,
                EventType::WindowLeaveFullscreen => WindowEvent::LeaveFullscreen,
                _ => WindowEvent::None,
            },
            Err(_) => WindowEvent::None,
        }
    }

    fn to_ll(self) -> (EventType, i32, i32) {
        match self {
            WindowEvent::None => panic!("Cannot convert WindowEvent::None"),
            WindowEvent::Shown => (EventType::WindowShown, 0, 0),
            WindowEvent::Hidden => (EventType::WindowHidden, 0, 0),
            WindowEvent::Exposed => (EventType::WindowExposed, 0, 0),
            WindowEvent::Moved(d1, d2) => (EventType::WindowMoved, d1, d2),
            WindowEvent::Resized(d1, d2) => (EventType::WindowResized, d1, d2),
            WindowEvent::PixelSizeChanged(d1, d2) => (EventType::WindowPixelSizeChanged, d1, d2),
            WindowEvent::Minimized => (EventType::WindowMinimized, 0, 0),
            WindowEvent::Maximized => (EventType::WindowMaximized, 0, 0),
            WindowEvent::Occluded => (EventType::WindowOccluded, 0, 0),
            WindowEvent::Restored => (EventType::WindowRestored, 0, 0),
            WindowEvent::MouseEnter => (EventType::WindowMouseEnter, 0, 0),
            WindowEvent::MouseLeave => (EventType::WindowMouseLeave, 0, 0),
            WindowEvent::FocusGained => (EventType::WindowFocusGained, 0, 0),
            WindowEvent::FocusLost => (EventType::WindowFocusLost, 0, 0),
            WindowEvent::CloseRequested => (EventType::WindowCloseRequested, 0, 0),
            WindowEvent::HitTest(d1, d2) => (EventType::WindowHitTest, d1, d2),
            WindowEvent::ICCProfChanged => (EventType::WindowICCProfileChanged, 0, 0),
            WindowEvent::DisplayChanged(d1) => (EventType::WindowDisplayChanged, d1, 0),
            WindowEvent::EnterFullscreen => (EventType::WindowEnterFullscreen, 0, 0),
            WindowEvent::LeaveFullscreen => (EventType::WindowLeaveFullscreen, 0, 0),
        }
    }

    pub fn is_same_kind_as(&self, other: &WindowEvent) -> bool {
        matches!(
            (self, other),
            (Self::None, Self::None)
                | (Self::Shown, Self::Shown)
                | (Self::Hidden, Self::Hidden)
                | (Self::Exposed, Self::Exposed)
                | (Self::Moved(_, _), Self::Moved(_, _))
                | (Self::Resized(_, _), Self::Resized(_, _))
                | (Self::PixelSizeChanged(_, _), Self::PixelSizeChanged(_, _))
                | (Self::Minimized, Self::Minimized)
                | (Self::Maximized, Self::Maximized)
                | (Self::Restored, Self::Restored)
                | (Self::MouseEnter, Self::MouseEnter)
                | (Self::MouseLeave, Self::MouseLeave)
                | (Self::FocusGained, Self::FocusGained)
                | (Self::FocusLost, Self::FocusLost)
                | (Self::CloseRequested, Self::CloseRequested)
                | (Self::HitTest(_, _), Self::HitTest(_, _))
                | (Self::ICCProfChanged, Self::ICCProfChanged)
                | (Self::DisplayChanged(_), Self::DisplayChanged(_))
                | (Self::EnterFullscreen, Self::EnterFullscreen)
                | (Self::LeaveFullscreen, Self::LeaveFullscreen)
        )
    }
}

#[derive(Clone, PartialEq, Debug)]
/// Different event types.
pub enum Event {
    Quit {
        timestamp: u64,
    },
    AppTerminating {
        timestamp: u64,
    },
    AppLowMemory {
        timestamp: u64,
    },
    AppWillEnterBackground {
        timestamp: u64,
    },
    AppDidEnterBackground {
        timestamp: u64,
    },
    AppWillEnterForeground {
        timestamp: u64,
    },
    AppDidEnterForeground {
        timestamp: u64,
    },

    Window {
        timestamp: u64,
        window_id: u32,
        win_event: WindowEvent,
    },

    // TODO: SysWMEvent
    KeyDown {
        timestamp: u64,
        window_id: u32,
        keycode: Option<Keycode>,
        scancode: Option<Scancode>,
        keymod: Mod,
        repeat: bool,
        which: u32,
        raw: Uint16,
    },
    KeyUp {
        timestamp: u64,
        window_id: u32,
        keycode: Option<Keycode>,
        scancode: Option<Scancode>,
        keymod: Mod,
        repeat: bool,
        which: u32,
        raw: Uint16,
    },

    TextEditing {
        timestamp: u64,
        window_id: u32,
        text: String,
        start: i32,
        length: i32,
    },

    TextInput {
        timestamp: u64,
        window_id: u32,
        text: String,
    },

    MouseMotion {
        timestamp: u64,
        window_id: u32,
        which: u32,
        mousestate: MouseState,
        x: f32,
        y: f32,
        xrel: f32,
        yrel: f32,
    },

    MouseButtonDown {
        timestamp: u64,
        window_id: u32,
        which: u32,
        mouse_btn: MouseButton,
        clicks: u8,
        x: f32,
        y: f32,
    },
    MouseButtonUp {
        timestamp: u64,
        window_id: u32,
        which: u32,
        mouse_btn: MouseButton,
        clicks: u8,
        x: f32,
        y: f32,
    },

    MouseWheel {
        timestamp: u64,
        window_id: u32,
        which: u32,
        x: f32,
        y: f32,
        direction: MouseWheelDirection,
        mouse_x: f32,
        mouse_y: f32,
        integer_x: i32,
        integer_y: i32,
    },

    JoyAxisMotion {
        timestamp: u64,
        /// The joystick's `id`
        which: JoystickId,
        axis_idx: u8,
        value: i16,
    },

    JoyHatMotion {
        timestamp: u64,
        /// The joystick's `id`
        which: JoystickId,
        hat_idx: u8,
        state: HatState,
    },

    JoyButtonDown {
        timestamp: u64,
        /// The joystick's `id`
        which: JoystickId,
        button_idx: u8,
    },
    JoyButtonUp {
        timestamp: u64,
        /// The joystick's `id`
        which: JoystickId,
        button_idx: u8,
    },

    JoyDeviceAdded {
        timestamp: u64,
        /// The newly added joystick's instance id
        which: JoystickId,
    },
    JoyDeviceRemoved {
        timestamp: u64,
        /// The joystick's `id`
        which: JoystickId,
    },

    GamepadAxisMotion {
        timestamp: u64,
        /// The gamepad's joystick instance id
        which: JoystickId,
        axis: Axis,
        value: i16,
    },

    GamepadButtonDown {
        timestamp: u64,
        /// The gamepad's joystick instance id
        which: JoystickId,
        button: Button,
    },
    GamepadButtonUp {
        timestamp: u64,
        /// The gamepad's joystick instance id
        which: JoystickId,
        button: Button,
    },

    GamepadAdded {
        timestamp: u64,
        /// The newly added gamepad's joystick instance id
        which: JoystickId,
    },
    GamepadRemoved {
        timestamp: u64,
        /// The gamepad's joystick instance id
        which: JoystickId,
    },
    GamepadRemapped {
        timestamp: u64,
        /// The gamepad's joystick instance id
        which: JoystickId,
    },

    GamepadTouchpadDown {
        timestamp: u64,
        /// The joystick instance id
        which: JoystickId,
        /// The index of the touchpad
        touchpad: i32,
        /// The index of the finger on the touchpad
        finger: i32,
        /// Normalized in the range 0...1 with 0 being on the left
        x: f32,
        /// Normalized in the range 0...1 with 0 being at the top
        y: f32,
        /// Normalized in the range 0...1
        pressure: f32,
    },
    GamepadTouchpadMotion {
        timestamp: u64,
        /// The joystick instance id
        which: JoystickId,
        /// The index of the touchpad
        touchpad: i32,
        /// The index of the finger on the touchpad
        finger: i32,
        /// Normalized in the range 0...1 with 0 being on the left
        x: f32,
        /// Normalized in the range 0...1 with 0 being at the top
        y: f32,
        /// Normalized in the range 0...1
        pressure: f32,
    },
    GamepadTouchpadUp {
        timestamp: u64,
        /// The joystick instance id
        which: JoystickId,
        /// The index of the touchpad
        touchpad: i32,
        /// The index of the finger on the touchpad
        finger: i32,
        /// Normalized in the range 0...1 with 0 being on the left
        x: f32,
        /// Normalized in the range 0...1 with 0 being at the top
        y: f32,
        /// Normalized in the range 0...1
        pressure: f32,
    },

    /// Triggered when the gyroscope or accelerometer is updated.
    ///
    /// Needs the `hidapi` feature.
    #[cfg(feature = "hidapi")]
    GamepadSensorUpdated {
        timestamp: u64,
        which: JoystickId,
        sensor: crate::sensor::SensorType,
        /// Data from the sensor.
        ///
        /// See the `sensor` module for more information.
        data: [f32; 3],
        /// When the sensor was read, in nanoseconds. Not necessarily synchronized with the
        /// system clock.
        sensor_timestamp: u64,
    },

    FingerDown {
        timestamp: u64,
        touch_id: u64,
        finger_id: u64,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: u32,
    },
    FingerUp {
        timestamp: u64,
        touch_id: u64,
        finger_id: u64,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: u32,
    },
    FingerMotion {
        timestamp: u64,
        touch_id: u64,
        finger_id: u64,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: u32,
    },
    FingerCanceled {
        timestamp: u64,
        touch_id: u64,
        finger_id: u64,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: u32,
    },

    /// A pinch gesture started.
    PinchBegin {
        timestamp: u64,
        /// The scale change since the last pinch update. `< 1.0` is "zoom out", `> 1.0` is "zoom in".
        scale: f32,
        window_id: u32,
    },
    /// A pinch gesture changed.
    PinchUpdate {
        timestamp: u64,
        /// The scale change since the last pinch update. `< 1.0` is "zoom out", `> 1.0` is "zoom in".
        scale: f32,
        window_id: u32,
    },
    /// A pinch gesture ended.
    PinchEnd {
        timestamp: u64,
        /// The scale change since the last pinch update. `< 1.0` is "zoom out", `> 1.0` is "zoom in".
        scale: f32,
        window_id: u32,
    },

    /// The clipboard changed.
    ClipboardUpdate {
        timestamp: u64,
        /// Whether this program made the change.
        owner: bool,
        /// The MIME types now on the clipboard. Empty on platforms that don't report them.
        mime_types: Vec<String>,
    },

    DropFile {
        timestamp: u64,
        window_id: u32,
        filename: String,
        /// X coordinate of the drop, relative to the window.
        x: f32,
        /// Y coordinate of the drop, relative to the window.
        y: f32,
        /// The app the drop came from, if known.
        source: Option<String>,
    },
    DropText {
        timestamp: u64,
        window_id: u32,
        filename: String,
        /// X coordinate of the drop, relative to the window.
        x: f32,
        /// Y coordinate of the drop, relative to the window.
        y: f32,
        /// The app the drop came from, if known.
        source: Option<String>,
    },
    DropBegin {
        timestamp: u64,
        window_id: u32,
    },
    DropComplete {
        timestamp: u64,
        window_id: u32,
        /// X coordinate of the drop, relative to the window.
        x: f32,
        /// Y coordinate of the drop, relative to the window.
        y: f32,
    },
    DropPosition {
        timestamp: u64,
        window_id: u32,
        x: f32,
        y: f32,
    },

    AudioDeviceAdded {
        timestamp: u64,
        which: u32,
        iscapture: bool,
    },
    AudioDeviceRemoved {
        timestamp: u64,
        which: u32,
        iscapture: bool,
    },

    PenProximityIn {
        timestamp: u64,
        which: u32,
        window: u32,
        /// Everything the pen was doing at the time of the event. Needs SDL 3.4.16, otherwise
        /// empty.
        pen_state: PenInputFlags,
        /// Whether the pen touches the display itself. Needs SDL 3.4.18, otherwise `Unknown`.
        device_type: PenDeviceType,
    },
    PenProximityOut {
        timestamp: u64,
        which: u32,
        window: u32,
        /// Everything the pen was doing at the time of the event. Needs SDL 3.4.16, otherwise
        /// empty.
        pen_state: PenInputFlags,
        /// Whether the pen touches the display itself. Needs SDL 3.4.18, otherwise `Unknown`.
        device_type: PenDeviceType,
    },
    PenDown {
        timestamp: u64,
        which: u32,
        window: u32,
        x: f32,
        y: f32,
        eraser: bool,
        /// Everything the pen was doing at the time of the event.
        pen_state: PenInputFlags,
        /// Whether the pen touches the display itself. Needs SDL 3.4.18, otherwise `Unknown`.
        device_type: PenDeviceType,
    },
    PenUp {
        timestamp: u64,
        which: u32,
        window: u32,
        x: f32,
        y: f32,
        eraser: bool,
        /// Everything the pen was doing at the time of the event.
        pen_state: PenInputFlags,
        /// Whether the pen touches the display itself. Needs SDL 3.4.18, otherwise `Unknown`.
        device_type: PenDeviceType,
    },
    PenMotion {
        timestamp: u64,
        which: u32,
        window: u32,
        x: f32,
        y: f32,
        /// Everything the pen was doing at the time of the event.
        pen_state: PenInputFlags,
        /// Whether the pen touches the display itself. Needs SDL 3.4.18, otherwise `Unknown`.
        device_type: PenDeviceType,
    },
    PenButtonUp {
        timestamp: u64,
        which: u32,
        window: u32,
        x: f32,
        y: f32,
        button: u8,
        /// Everything the pen was doing at the time of the event.
        pen_state: PenInputFlags,
        /// Whether the pen touches the display itself. Needs SDL 3.4.18, otherwise `Unknown`.
        device_type: PenDeviceType,
    },
    PenButtonDown {
        timestamp: u64,
        which: u32,
        window: u32,
        x: f32,
        y: f32,
        button: u8,
        /// Everything the pen was doing at the time of the event.
        pen_state: PenInputFlags,
        /// Whether the pen touches the display itself. Needs SDL 3.4.18, otherwise `Unknown`.
        device_type: PenDeviceType,
    },
    PenAxis {
        timestamp: u64,
        which: u32,
        window: u32,
        x: f32,
        y: f32,
        axis: PenAxis,
        value: f32,
        /// Everything the pen was doing at the time of the event.
        pen_state: PenInputFlags,
        /// Whether the pen touches the display itself. Needs SDL 3.4.18, otherwise `Unknown`.
        device_type: PenDeviceType,
    },

    RenderTargetsReset {
        timestamp: u64,
        /// The window containing the renderer.
        window_id: u32,
    },
    RenderDeviceReset {
        timestamp: u64,
        /// The window containing the renderer.
        window_id: u32,
    },
    /// The rendering device is permanently lost. The renderer must be recreated.
    RenderDeviceLost {
        timestamp: u64,
        /// The window containing the renderer.
        window_id: u32,
    },

    User {
        timestamp: u64,
        window_id: u32,
        type_: u32,
        code: i32,
        data1: *mut c_void,
        data2: *mut c_void,
    },

    Unknown {
        timestamp: u64,
        type_: u32,
    },

    Display {
        timestamp: u64,
        display: Display,
        display_event: DisplayEvent,
    },
}

/// This does not auto-derive because `User`'s `data` fields can be used to
/// store pointers to types that are `!Send`. Dereferencing these as pointers
/// requires using `unsafe` and ensuring your own safety guarantees.
unsafe impl Send for Event {}

/// This does not auto-derive because `User`'s `data` fields can be used to
/// store pointers to types that are `!Sync`. Dereferencing these as pointers
/// requires using `unsafe` and ensuring your own safety guarantees.
unsafe impl Sync for Event {}

// TODO: Remove this when from_utf8 is updated in Rust
// This would honestly be nice if it took &self instead of self,
// but Event::User's raw pointers kind of removes that possibility.
impl Event {
    #[inline]
    fn window_id_to_ll(window_id: u32) -> sys::video::SDL_WindowID {
        sys::video::SDL_WindowID(window_id)
    }

    #[inline]
    fn keyboard_id_to_ll(id: u32) -> sys::keyboard::SDL_KeyboardID {
        sys::keyboard::SDL_KeyboardID(id)
    }

    #[inline]
    fn mouse_id_to_ll(id: u32) -> sys::mouse::SDL_MouseID {
        sys::mouse::SDL_MouseID(id)
    }

    #[inline]
    fn mouse_button_flags_to_ll(state: u32) -> sys::mouse::SDL_MouseButtonFlags {
        sys::mouse::SDL_MouseButtonFlags(state)
    }

    #[inline]
    fn mouse_button_flags_from_ll(flags: sys::mouse::SDL_MouseButtonFlags) -> u32 {
        flags.0
    }

    #[inline]
    fn keymod_to_ll(keymod: Mod) -> sys::keycode::SDL_Keymod {
        sys::keycode::SDL_Keymod(keymod.bits())
    }

    #[inline]
    fn joystick_id_to_ll(id: JoystickId) -> sys::joystick::SDL_JoystickID {
        id.into()
    }

    #[inline]
    fn window_id_from_ll(id: sys::video::SDL_WindowID) -> u32 {
        id.0
    }

    #[inline]
    fn keyboard_id_from_ll(id: sys::keyboard::SDL_KeyboardID) -> u32 {
        id.0
    }

    #[inline]
    fn mouse_id_from_ll(id: sys::mouse::SDL_MouseID) -> u32 {
        id.0
    }

    #[inline]
    fn joystick_id_from_ll(id: sys::joystick::SDL_JoystickID) -> JoystickId {
        JoystickId::from(id)
    }

    #[inline]
    fn keymod_from_ll(ll: sys::keycode::SDL_Keymod) -> Mod {
        Mod::from_bits_truncate(ll.0)
    }

    #[inline]
    fn pen_id_from_ll(id: sys::pen::SDL_PenID) -> u32 {
        id.0
    }

    #[inline]
    fn touch_id_from_ll(id: sys::touch::SDL_TouchID) -> u64 {
        id.0
    }

    #[inline]
    fn finger_id_from_ll(id: sys::touch::SDL_FingerID) -> u64 {
        id.0
    }

    #[inline]
    fn audio_device_id_from_ll(id: sys::audio::SDL_AudioDeviceID) -> u32 {
        id.0
    }

    /// Null becomes an empty string, invalid UTF-8 is replaced.
    ///
    /// # Safety
    ///
    /// `text` must be null or point to a valid C string.
    unsafe fn text_from_ll(text: *const c_char) -> String {
        if text.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }

    /// Null becomes an empty list.
    ///
    /// # Safety
    ///
    /// `mime_types` must be null or point to `count` pointers, each null or a valid C string.
    unsafe fn mime_types_from_ll(mime_types: *mut *const c_char, count: i32) -> Vec<String> {
        if mime_types.is_null() {
            return Vec::new();
        }
        (0..usize::try_from(count).unwrap_or(0))
            .map(|i| unsafe { Self::text_from_ll(*mime_types.add(i)) })
            .collect()
    }

    // Required to be public since this is a wrapper on FFI and access to low level
    // data types might be required for other dependencies
    pub fn to_ll(&self) -> Option<sys::events::SDL_Event> {
        let mut ret = mem::MaybeUninit::uninit();
        match *self {
            Event::User {
                window_id,
                type_,
                code,
                data1,
                data2,
                timestamp,
            } => {
                let event = sys::events::SDL_UserEvent {
                    r#type: type_,
                    timestamp,
                    windowID: Self::window_id_to_ll(window_id),
                    code,
                    data1,
                    data2,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_UserEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::Quit { timestamp } => {
                let event = sys::events::SDL_QuitEvent {
                    r#type: sys::events::SDL_EVENT_QUIT,
                    timestamp,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_QuitEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::Window {
                timestamp,
                window_id,
                win_event,
            } => {
                let (win_event_id, data1, data2) = win_event.to_ll();
                let event = sys::events::SDL_WindowEvent {
                    r#type: win_event_id.into(),
                    timestamp,
                    windowID: Self::window_id_to_ll(window_id),
                    data1,
                    data2,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_WindowEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::KeyDown {
                timestamp,
                window_id,
                keycode,
                scancode,
                keymod,
                repeat,
                which,
                raw,
            } => {
                let event = SDL_KeyboardEvent {
                    r#type: sys::events::SDL_EVENT_KEY_DOWN,
                    timestamp,
                    windowID: Self::window_id_to_ll(window_id),
                    repeat,
                    scancode: scancode?.into(),
                    which: Self::keyboard_id_to_ll(which),
                    down: true,
                    key: keycode?.into(),
                    r#mod: Self::keymod_to_ll(keymod),
                    raw,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_KeyboardEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::KeyUp {
                timestamp,
                window_id,
                keycode,
                scancode,
                keymod,
                repeat,
                which,
                raw,
            } => {
                let event = SDL_KeyboardEvent {
                    r#type: sys::events::SDL_EVENT_KEY_UP,
                    timestamp,
                    windowID: Self::window_id_to_ll(window_id),
                    repeat,
                    scancode: scancode?.into(),
                    which: Self::keyboard_id_to_ll(which),
                    down: false,
                    key: keycode?.into(),
                    r#mod: Self::keymod_to_ll(keymod),
                    raw,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_KeyboardEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::MouseMotion {
                timestamp,
                window_id,
                which,
                mousestate,
                x,
                y,
                xrel,
                yrel,
            } => {
                let state = mousestate.to_sdl_state();
                let event = SDL_MouseMotionEvent {
                    r#type: sys::events::SDL_EVENT_MOUSE_MOTION,
                    timestamp,
                    windowID: Self::window_id_to_ll(window_id),
                    which: Self::mouse_id_to_ll(which),
                    state: Self::mouse_button_flags_to_ll(state),
                    x,
                    y,
                    xrel,
                    yrel,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_MouseMotionEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::MouseButtonDown {
                timestamp,
                window_id,
                which,
                mouse_btn,
                clicks,
                x,
                y,
            } => {
                let event = SDL_MouseButtonEvent {
                    r#type: sys::events::SDL_EVENT_MOUSE_BUTTON_DOWN,
                    timestamp,
                    windowID: Self::window_id_to_ll(window_id),
                    which: Self::mouse_id_to_ll(which),
                    button: mouse_btn as u8,
                    down: true,
                    clicks,
                    x,
                    y,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_MouseButtonEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::MouseButtonUp {
                timestamp,
                window_id,
                which,
                mouse_btn,
                clicks,
                x,
                y,
            } => {
                let event = sys::events::SDL_MouseButtonEvent {
                    r#type: sys::events::SDL_EVENT_MOUSE_BUTTON_UP,
                    timestamp,
                    windowID: Self::window_id_to_ll(window_id),
                    which: Self::mouse_id_to_ll(which),
                    button: mouse_btn as u8,
                    clicks,
                    x,
                    y,
                    down: false,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_MouseButtonEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::MouseWheel {
                timestamp,
                window_id,
                which,
                x,
                y,
                direction,
                mouse_x,
                mouse_y,
                integer_x,
                integer_y,
            } => {
                let event = SDL_MouseWheelEvent {
                    r#type: sys::events::SDL_EVENT_MOUSE_WHEEL,
                    timestamp,
                    windowID: Self::window_id_to_ll(window_id),
                    which: Self::mouse_id_to_ll(which),
                    x,
                    y,
                    direction: direction.into(),
                    mouse_x,
                    mouse_y,
                    integer_x,
                    integer_y,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_MouseWheelEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::JoyAxisMotion {
                timestamp,
                which,
                axis_idx,
                value,
            } => {
                let event = SDL_JoyAxisEvent {
                    r#type: sys::events::SDL_EVENT_JOYSTICK_AXIS_MOTION,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    axis: axis_idx,
                    value,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_JoyAxisEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::JoyHatMotion {
                timestamp,
                which,
                hat_idx,
                state,
            } => {
                let hatvalue = state.to_raw();
                let event = SDL_JoyHatEvent {
                    r#type: sys::events::SDL_EVENT_JOYSTICK_HAT_MOTION,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    hat: hat_idx,
                    value: hatvalue,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_JoyHatEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::JoyButtonDown {
                timestamp,
                which,
                button_idx,
            } => {
                let event = SDL_JoyButtonEvent {
                    r#type: sys::events::SDL_EVENT_JOYSTICK_BUTTON_DOWN,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    button: button_idx,
                    down: true,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_JoyButtonEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::JoyButtonUp {
                timestamp,
                which,
                button_idx,
            } => {
                let event = SDL_JoyButtonEvent {
                    r#type: sys::events::SDL_EVENT_JOYSTICK_BUTTON_UP,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    button: button_idx,
                    down: false,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_JoyButtonEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::JoyDeviceAdded { timestamp, which } => {
                let event = SDL_JoyDeviceEvent {
                    r#type: sys::events::SDL_EVENT_JOYSTICK_ADDED,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_JoyDeviceEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::JoyDeviceRemoved { timestamp, which } => {
                let event = SDL_JoyDeviceEvent {
                    r#type: sys::events::SDL_EVENT_JOYSTICK_REMOVED,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_JoyDeviceEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::GamepadAxisMotion {
                timestamp,
                which,
                axis,
                value,
            } => {
                let event = SDL_GamepadAxisEvent {
                    r#type: sys::events::SDL_EVENT_GAMEPAD_AXIS_MOTION,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    axis: axis.into(),
                    value,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_GamepadAxisEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }
            Event::GamepadButtonDown {
                timestamp,
                which,
                button,
            } => {
                let event = SDL_GamepadButtonEvent {
                    r#type: sys::events::SDL_EVENT_GAMEPAD_BUTTON_DOWN,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    // This conversion turns an i32 into a u8; signed-to-unsigned conversions
                    // are a bit of a code smell, but that appears to be how SDL defines it.
                    button: button.into(),
                    down: true,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_GamepadButtonEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::GamepadButtonUp {
                timestamp,
                which,
                button,
            } => {
                let event = SDL_GamepadButtonEvent {
                    r#type: sys::events::SDL_EVENT_GAMEPAD_BUTTON_UP,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    button: button.into(),
                    down: false,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_GamepadButtonEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::GamepadAdded { timestamp, which } => {
                let event = SDL_GamepadDeviceEvent {
                    r#type: sys::events::SDL_EVENT_GAMEPAD_ADDED,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_GamepadDeviceEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::GamepadRemoved { timestamp, which } => {
                let event = SDL_GamepadDeviceEvent {
                    r#type: sys::events::SDL_EVENT_GAMEPAD_REMOVED,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_GamepadDeviceEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::GamepadRemapped { timestamp, which } => {
                let event = SDL_GamepadDeviceEvent {
                    r#type: sys::events::SDL_EVENT_GAMEPAD_REMAPPED,
                    timestamp,
                    which: Self::joystick_id_to_ll(which),
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_GamepadDeviceEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::PinchBegin {
                timestamp,
                scale,
                window_id,
            }
            | Event::PinchUpdate {
                timestamp,
                scale,
                window_id,
            }
            | Event::PinchEnd {
                timestamp,
                scale,
                window_id,
            } => {
                let r#type = match self {
                    Event::PinchBegin { .. } => sys::events::SDL_EVENT_PINCH_BEGIN,
                    Event::PinchUpdate { .. } => sys::events::SDL_EVENT_PINCH_UPDATE,
                    _ => sys::events::SDL_EVENT_PINCH_END,
                };
                let event = sys::events::SDL_PinchFingerEvent {
                    r#type,
                    timestamp,
                    scale,
                    windowID: Self::window_id_to_ll(window_id),
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_PinchFingerEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            Event::Display {
                timestamp,
                display,
                display_event,
            } => {
                let display_event = display_event.to_ll();
                let event = SDL_DisplayEvent {
                    r#type: SDL_EventType(display_event.0),
                    displayID: display.id,
                    data1: display_event.1,
                    data2: 0,
                    timestamp,
                    ..Default::default()
                };
                unsafe {
                    ptr::copy(
                        &event,
                        ret.as_mut_ptr() as *mut sys::events::SDL_DisplayEvent,
                        1,
                    );
                    Some(ret.assume_init())
                }
            }

            _ => {
                // don't know how to convert!
                None
            }
        }
    }

    /// Converts a raw `SDL_Event` into an [`Event`].
    ///
    /// # Safety
    ///
    /// `raw` must be a valid, fully initialized event as produced by SDL (for
    /// example from `SDL_PollEvent` or an event watch callback). In particular,
    /// the union member selected by `raw.type` must be initialized and hold
    /// valid data for that event type, including any pointers it carries
    /// (text, drop file names, user data, etc.). Passing an event whose type
    /// tag doesn't match its contents is undefined behavior.
    pub unsafe fn from_ll(raw: sys::events::SDL_Event) -> Event {
        let raw_type = unsafe { raw.r#type };

        // if event type has not been defined, treat it as a UserEvent
        let event_type: EventType = EventType::try_from(raw_type).unwrap_or(EventType::User);
        unsafe {
            match event_type {
                EventType::WindowShown
                | EventType::WindowHidden
                | EventType::WindowExposed
                | EventType::WindowMoved
                | EventType::WindowResized
                | EventType::WindowPixelSizeChanged
                | EventType::WindowMinimized
                | EventType::WindowMaximized
                | EventType::WindowOccluded
                | EventType::WindowRestored
                | EventType::WindowMouseEnter
                | EventType::WindowMouseLeave
                | EventType::WindowFocusGained
                | EventType::WindowFocusLost
                | EventType::WindowCloseRequested
                | EventType::WindowHitTest
                | EventType::WindowICCProfileChanged
                | EventType::WindowDisplayChanged
                | EventType::WindowEnterFullscreen
                | EventType::WindowLeaveFullscreen => {
                    let event = raw.window;
                    Event::Window {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        win_event: WindowEvent::from_ll(
                            event.r#type.into(),
                            event.data1,
                            event.data2,
                        ),
                    }
                }

                EventType::Quit => {
                    let event = raw.quit;
                    Event::Quit {
                        timestamp: event.timestamp,
                    }
                }
                EventType::AppTerminating => {
                    let event = raw.common;
                    Event::AppTerminating {
                        timestamp: event.timestamp,
                    }
                }
                EventType::AppLowMemory => {
                    let event = raw.common;
                    Event::AppLowMemory {
                        timestamp: event.timestamp,
                    }
                }
                EventType::AppWillEnterBackground => {
                    let event = raw.common;
                    Event::AppWillEnterBackground {
                        timestamp: event.timestamp,
                    }
                }
                EventType::AppDidEnterBackground => {
                    let event = raw.common;
                    Event::AppDidEnterBackground {
                        timestamp: event.timestamp,
                    }
                }
                EventType::AppWillEnterForeground => {
                    let event = raw.common;
                    Event::AppWillEnterForeground {
                        timestamp: event.timestamp,
                    }
                }
                EventType::AppDidEnterForeground => {
                    let event = raw.common;
                    Event::AppDidEnterForeground {
                        timestamp: event.timestamp,
                    }
                }

                EventType::DisplayOrientation
                | EventType::DisplayAdded
                | EventType::DisplayRemoved
                | EventType::DisplayMoved
                | EventType::DisplayDesktopModeChanged
                | EventType::DisplayCurrentModeChanged
                | EventType::DisplayContentScaleChanged => {
                    let event = raw.display;

                    Event::Display {
                        timestamp: event.timestamp,
                        display: Display::from_ll(event.displayID),
                        display_event: DisplayEvent::from_ll(event.r#type.into(), event.data1),
                    }
                }

                // TODO: SysWMEventType
                EventType::KeyDown => {
                    let event = raw.key;

                    Event::KeyDown {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        keycode: Keycode::from_u32(event.key.0),
                        scancode: Scancode::from_i32(event.scancode.into()),
                        keymod: Self::keymod_from_ll(event.r#mod),
                        repeat: event.repeat,
                        which: Self::keyboard_id_from_ll(event.which),
                        raw: event.raw,
                    }
                }
                EventType::KeyUp => {
                    let event = raw.key;

                    Event::KeyUp {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        keycode: Keycode::from_u32(event.key.0),
                        scancode: Scancode::from_i32(event.scancode.into()),
                        keymod: Self::keymod_from_ll(event.r#mod),
                        repeat: event.repeat,
                        which: Self::keyboard_id_from_ll(event.which),
                        raw: event.raw,
                    }
                }
                EventType::TextEditing => {
                    let event = raw.edit;

                    Event::TextEditing {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        text: Self::text_from_ll(event.text),
                        start: event.start,
                        length: event.length,
                    }
                }
                EventType::TextInput => {
                    let event = raw.text;

                    Event::TextInput {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        text: Self::text_from_ll(event.text),
                    }
                }

                EventType::MouseMotion => {
                    let event = raw.motion;

                    Event::MouseMotion {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        which: Self::mouse_id_from_ll(event.which),
                        mousestate: mouse::MouseState::from_sdl_state(
                            Self::mouse_button_flags_from_ll(event.state),
                        ),
                        x: event.x,
                        y: event.y,
                        xrel: event.xrel,
                        yrel: event.yrel,
                    }
                }
                EventType::MouseButtonDown => {
                    let event = raw.button;

                    Event::MouseButtonDown {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        which: Self::mouse_id_from_ll(event.which),
                        mouse_btn: mouse::MouseButton::from_ll(event.button),
                        clicks: event.clicks,
                        x: event.x,
                        y: event.y,
                    }
                }
                EventType::MouseButtonUp => {
                    let event = raw.button;

                    Event::MouseButtonUp {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        which: Self::mouse_id_from_ll(event.which),
                        mouse_btn: mouse::MouseButton::from_ll(event.button),
                        clicks: event.clicks,
                        x: event.x,
                        y: event.y,
                    }
                }
                EventType::MouseWheel => {
                    let event = raw.wheel;

                    Event::MouseWheel {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        which: Self::mouse_id_from_ll(event.which),
                        x: event.x,
                        y: event.y,
                        // `From<SDL_MouseWheelDirection>` panics on negative values.
                        direction: MouseWheelDirection::from_ll(event.direction.0 as u32),
                        mouse_x: event.mouse_x,
                        mouse_y: event.mouse_y,
                        integer_x: event.integer_x,
                        integer_y: event.integer_y,
                    }
                }

                EventType::JoyAxisMotion => {
                    let event = raw.jaxis;
                    Event::JoyAxisMotion {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        axis_idx: event.axis,
                        value: event.value,
                    }
                }
                EventType::JoyHatMotion => {
                    let event = raw.jhat;
                    Event::JoyHatMotion {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        hat_idx: event.hat,
                        state: joystick::HatState::from_raw(event.value),
                    }
                }
                EventType::JoyButtonDown => {
                    let event = raw.jbutton;
                    Event::JoyButtonDown {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        button_idx: event.button,
                    }
                }
                EventType::JoyButtonUp => {
                    let event = raw.jbutton;
                    Event::JoyButtonUp {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        button_idx: event.button,
                    }
                }
                EventType::JoyDeviceAdded => {
                    let event = raw.jdevice;
                    Event::JoyDeviceAdded {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                    }
                }
                EventType::JoyDeviceRemoved => {
                    let event = raw.jdevice;
                    Event::JoyDeviceRemoved {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                    }
                }

                EventType::GamepadAxisMotion => {
                    let event = raw.gaxis;
                    let Some(axis) = gamepad::Axis::from_ll(SDL_GamepadAxis(event.axis.into()))
                    else {
                        return Event::Unknown {
                            timestamp: event.timestamp,
                            type_: raw_type,
                        };
                    };

                    Event::GamepadAxisMotion {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        axis,
                        value: event.value,
                    }
                }
                EventType::GamepadButtonDown => {
                    let event = raw.gbutton;
                    let Some(button) =
                        gamepad::Button::from_ll(SDL_GamepadButton(event.button.into()))
                    else {
                        return Event::Unknown {
                            timestamp: event.timestamp,
                            type_: raw_type,
                        };
                    };

                    Event::GamepadButtonDown {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        button,
                    }
                }
                EventType::GamepadButtonUp => {
                    let event = raw.gbutton;
                    let Some(button) =
                        gamepad::Button::from_ll(SDL_GamepadButton(event.button.into()))
                    else {
                        return Event::Unknown {
                            timestamp: event.timestamp,
                            type_: raw_type,
                        };
                    };

                    Event::GamepadButtonUp {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        button,
                    }
                }
                EventType::GamepadAdded => {
                    let event = raw.gdevice;
                    Event::GamepadAdded {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                    }
                }
                EventType::GamepadRemoved => {
                    let event = raw.gdevice;
                    Event::GamepadRemoved {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                    }
                }
                EventType::GamepadRemapped => {
                    let event = raw.gdevice;
                    Event::GamepadRemapped {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                    }
                }
                EventType::GamepadTouchpadDown => {
                    let event = raw.gtouchpad;
                    Event::GamepadTouchpadDown {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        touchpad: event.touchpad,
                        finger: event.finger,
                        x: event.x,
                        y: event.y,
                        pressure: event.pressure,
                    }
                }
                EventType::GamepadTouchpadMotion => {
                    let event = raw.gtouchpad;
                    Event::GamepadTouchpadMotion {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        touchpad: event.touchpad,
                        finger: event.finger,
                        x: event.x,
                        y: event.y,
                        pressure: event.pressure,
                    }
                }
                EventType::GamepadTouchpadUp => {
                    let event = raw.gtouchpad;
                    Event::GamepadTouchpadUp {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        touchpad: event.touchpad,
                        finger: event.finger,
                        x: event.x,
                        y: event.y,
                        pressure: event.pressure,
                    }
                }
                #[cfg(feature = "hidapi")]
                EventType::GamepadSensorUpdated => {
                    let event = raw.gsensor;
                    Event::GamepadSensorUpdated {
                        timestamp: event.timestamp,
                        which: Self::joystick_id_from_ll(event.which),
                        sensor: crate::sensor::SensorType::from_ll(event.sensor),
                        data: event.data,
                        sensor_timestamp: event.sensor_timestamp,
                    }
                }

                EventType::FingerDown => {
                    let event = raw.tfinger;
                    Event::FingerDown {
                        timestamp: event.timestamp,
                        touch_id: Self::touch_id_from_ll(event.touchID),
                        finger_id: Self::finger_id_from_ll(event.fingerID),
                        x: event.x,
                        y: event.y,
                        dx: event.dx,
                        dy: event.dy,
                        pressure: event.pressure,
                        window_id: Self::window_id_from_ll(event.windowID),
                    }
                }
                EventType::FingerUp => {
                    let event = raw.tfinger;
                    Event::FingerUp {
                        timestamp: event.timestamp,
                        touch_id: Self::touch_id_from_ll(event.touchID),
                        finger_id: Self::finger_id_from_ll(event.fingerID),
                        x: event.x,
                        y: event.y,
                        dx: event.dx,
                        dy: event.dy,
                        pressure: event.pressure,
                        window_id: Self::window_id_from_ll(event.windowID),
                    }
                }
                EventType::FingerMotion => {
                    let event = raw.tfinger;
                    Event::FingerMotion {
                        timestamp: event.timestamp,
                        touch_id: Self::touch_id_from_ll(event.touchID),
                        finger_id: Self::finger_id_from_ll(event.fingerID),
                        x: event.x,
                        y: event.y,
                        dx: event.dx,
                        dy: event.dy,
                        pressure: event.pressure,
                        window_id: Self::window_id_from_ll(event.windowID),
                    }
                }
                EventType::FingerCanceled => {
                    let event = raw.tfinger;
                    Event::FingerCanceled {
                        timestamp: event.timestamp,
                        touch_id: Self::touch_id_from_ll(event.touchID),
                        finger_id: Self::finger_id_from_ll(event.fingerID),
                        x: event.x,
                        y: event.y,
                        dx: event.dx,
                        dy: event.dy,
                        pressure: event.pressure,
                        window_id: Self::window_id_from_ll(event.windowID),
                    }
                }
                EventType::PinchBegin => {
                    let event = raw.pinch;
                    Event::PinchBegin {
                        timestamp: event.timestamp,
                        scale: event.scale,
                        window_id: Self::window_id_from_ll(event.windowID),
                    }
                }
                EventType::PinchUpdate => {
                    let event = raw.pinch;
                    Event::PinchUpdate {
                        timestamp: event.timestamp,
                        scale: event.scale,
                        window_id: Self::window_id_from_ll(event.windowID),
                    }
                }
                EventType::PinchEnd => {
                    let event = raw.pinch;
                    Event::PinchEnd {
                        timestamp: event.timestamp,
                        scale: event.scale,
                        window_id: Self::window_id_from_ll(event.windowID),
                    }
                }

                EventType::ClipboardUpdate => {
                    let event = raw.clipboard;
                    Event::ClipboardUpdate {
                        timestamp: event.timestamp,
                        owner: event.owner,
                        mime_types: Self::mime_types_from_ll(
                            event.mime_types,
                            event.num_mime_types,
                        ),
                    }
                }
                EventType::DropFile => {
                    let event = raw.drop;

                    Event::DropFile {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        filename: Self::text_from_ll(event.data),
                        x: event.x,
                        y: event.y,
                        source: (!event.source.is_null()).then(|| Self::text_from_ll(event.source)),
                    }
                }
                EventType::DropText => {
                    let event = raw.drop;

                    Event::DropText {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        filename: Self::text_from_ll(event.data),
                        x: event.x,
                        y: event.y,
                        source: (!event.source.is_null()).then(|| Self::text_from_ll(event.source)),
                    }
                }
                EventType::DropBegin => {
                    let event = raw.drop;

                    Event::DropBegin {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                    }
                }
                EventType::DropComplete => {
                    let event = raw.drop;

                    Event::DropComplete {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        x: event.x,
                        y: event.y,
                    }
                }
                EventType::DropPosition => {
                    let event = raw.drop;

                    Event::DropPosition {
                        timestamp: event.timestamp,
                        window_id: Self::window_id_from_ll(event.windowID),
                        x: event.x,
                        y: event.y,
                    }
                }
                EventType::AudioDeviceAdded => {
                    let event = raw.adevice;
                    Event::AudioDeviceAdded {
                        timestamp: event.timestamp,
                        which: Self::audio_device_id_from_ll(event.which),
                        // false if an audio output device, true if an audio capture device
                        iscapture: event.recording,
                    }
                }
                EventType::AudioDeviceRemoved => {
                    let event = raw.adevice;
                    Event::AudioDeviceRemoved {
                        timestamp: event.timestamp,
                        which: Self::audio_device_id_from_ll(event.which),
                        // false if an audio output device, true if an audio capture device
                        iscapture: event.recording,
                    }
                }

                EventType::PenProximityIn => {
                    let event = raw.pproximity;
                    Event::PenProximityIn {
                        timestamp: event.timestamp,
                        which: Self::pen_id_from_ll(event.which),
                        window: Self::window_id_from_ll(event.windowID),
                        pen_state: PenInputFlags::from_ll(event.pen_state),
                        device_type: PenDeviceType::from_ll(event.device_type),
                    }
                }
                EventType::PenProximityOut => {
                    let event = raw.pproximity;
                    Event::PenProximityOut {
                        timestamp: event.timestamp,
                        which: Self::pen_id_from_ll(event.which),
                        window: Self::window_id_from_ll(event.windowID),
                        pen_state: PenInputFlags::from_ll(event.pen_state),
                        device_type: PenDeviceType::from_ll(event.device_type),
                    }
                }
                EventType::PenDown => {
                    let event = raw.ptouch;
                    Event::PenDown {
                        timestamp: event.timestamp,
                        which: Self::pen_id_from_ll(event.which),
                        window: Self::window_id_from_ll(event.windowID),
                        x: event.x,
                        y: event.y,
                        eraser: event.eraser,
                        pen_state: PenInputFlags::from_ll(event.pen_state),
                        device_type: PenDeviceType::from_ll(event.device_type),
                    }
                }
                EventType::PenUp => {
                    let event = raw.ptouch;
                    Event::PenUp {
                        timestamp: event.timestamp,
                        which: Self::pen_id_from_ll(event.which),
                        window: Self::window_id_from_ll(event.windowID),
                        x: event.x,
                        y: event.y,
                        eraser: event.eraser,
                        pen_state: PenInputFlags::from_ll(event.pen_state),
                        device_type: PenDeviceType::from_ll(event.device_type),
                    }
                }
                EventType::PenMotion => {
                    let event = raw.pmotion;
                    Event::PenMotion {
                        timestamp: event.timestamp,
                        which: Self::pen_id_from_ll(event.which),
                        window: Self::window_id_from_ll(event.windowID),
                        x: event.x,
                        y: event.y,
                        pen_state: PenInputFlags::from_ll(event.pen_state),
                        device_type: PenDeviceType::from_ll(event.device_type),
                    }
                }

                EventType::PenButtonUp => {
                    let event = raw.pbutton;
                    Event::PenButtonUp {
                        timestamp: event.timestamp,
                        which: Self::pen_id_from_ll(event.which),
                        window: Self::window_id_from_ll(event.windowID),
                        x: event.x,
                        y: event.y,
                        button: event.button,
                        pen_state: PenInputFlags::from_ll(event.pen_state),
                        device_type: PenDeviceType::from_ll(event.device_type),
                    }
                }
                EventType::PenButtonDown => {
                    let event = raw.pbutton;
                    Event::PenButtonDown {
                        timestamp: event.timestamp,
                        which: Self::pen_id_from_ll(event.which),
                        window: Self::window_id_from_ll(event.windowID),
                        x: event.x,
                        y: event.y,
                        button: event.button,
                        pen_state: PenInputFlags::from_ll(event.pen_state),
                        device_type: PenDeviceType::from_ll(event.device_type),
                    }
                }
                EventType::PenAxis => {
                    let event = raw.paxis;
                    Event::PenAxis {
                        timestamp: event.timestamp,
                        which: Self::pen_id_from_ll(event.which),
                        window: Self::window_id_from_ll(event.windowID),
                        x: event.x,
                        y: event.y,
                        axis: PenAxis::from_ll(event.axis),
                        value: event.value,
                        pen_state: PenInputFlags::from_ll(event.pen_state),
                        device_type: PenDeviceType::from_ll(event.device_type),
                    }
                }

                EventType::RenderTargetsReset => Event::RenderTargetsReset {
                    timestamp: raw.render.timestamp,
                    window_id: Self::window_id_from_ll(raw.render.windowID),
                },
                EventType::RenderDeviceReset => Event::RenderDeviceReset {
                    timestamp: raw.render.timestamp,
                    window_id: Self::window_id_from_ll(raw.render.windowID),
                },
                EventType::RenderDeviceLost => Event::RenderDeviceLost {
                    timestamp: raw.render.timestamp,
                    window_id: Self::window_id_from_ll(raw.render.windowID),
                },

                // Range markers, but SDL_PushEvent accepts them.
                EventType::First | EventType::Last => Event::Unknown {
                    timestamp: raw.common.timestamp,
                    type_: raw_type,
                },

                // If we have no other match and the event type is >= 32768
                // this is a user event
                EventType::User => {
                    if raw_type < 32_768 {
                        // The type is unknown to us.
                        // It's a newer sdl3 type.
                        let event = raw.common;

                        Event::Unknown {
                            timestamp: event.timestamp,
                            type_: event.r#type,
                        }
                    } else {
                        let event = raw.user;

                        Event::User {
                            timestamp: event.timestamp,
                            window_id: Self::window_id_from_ll(event.windowID),
                            type_: raw_type,
                            code: event.code,
                            data1: event.data1,
                            data2: event.data2,
                        }
                    }
                }
            }
        } // close unsafe & match
    }

    pub fn is_user_event(&self) -> bool {
        matches!(*self, Event::User { .. })
    }

    /// Takes the value out of an event pushed with
    /// [`push_custom_event`](crate::EventSubsystem::push_custom_event).
    ///
    /// Returns `None` if the event wasn't pushed that way, if its value isn't a `T`, or if the
    /// value has already been taken from this event or a clone of it.
    pub fn as_user_event_type<T: ::std::any::Any>(&self) -> Option<T> {
        use std::any::TypeId;

        let (data1, data2) = match *self {
            Event::User { data1, data2, .. } => (data1, data2),
            _ => return None,
        };

        let mut cet = CUSTOM_EVENT_TYPES.lock().unwrap();
        let payload = cet.payloads.get(&(data2 as usize))?;
        if payload.type_id != TypeId::of::<Box<T>>() || payload.address != data1 as usize {
            return None;
        }
        cet.payloads.remove(&(data2 as usize));
        drop(cet);

        // SAFETY: `push_custom_event` got this pointer from a `Box<T>`, and removing the entry
        // means nobody else can take it.
        let event_box: Box<T> = unsafe { Box::from_raw(data1 as *mut T) };

        Some(*event_box)
    }

    /// Returns `true` if they are the same "kind" of events.
    ///
    /// # Example:
    ///
    /// ```
    /// use sdl3::event::Event;
    /// use sdl3::joystick::JoystickId;
    ///
    /// let ev1 = Event::JoyButtonDown {
    ///     timestamp: 0,
    ///     which: JoystickId::new(0),
    ///     button_idx: 0,
    /// };
    /// let ev2 = Event::JoyButtonDown {
    ///     timestamp: 1,
    ///     which: JoystickId::new(1),
    ///     button_idx: 1,
    /// };
    ///
    /// assert!(ev1 != ev2); // The events aren't equal (they contain different values).
    /// assert!(ev1.is_same_kind_as(&ev2)); // But they are of the same kind!
    /// ```
    pub fn is_same_kind_as(&self, other: &Event) -> bool {
        match (self, other) {
            (Self::Quit { .. }, Self::Quit { .. })
            | (Self::AppTerminating { .. }, Self::AppTerminating { .. })
            | (Self::AppLowMemory { .. }, Self::AppLowMemory { .. })
            | (Self::AppWillEnterBackground { .. }, Self::AppWillEnterBackground { .. })
            | (Self::AppDidEnterBackground { .. }, Self::AppDidEnterBackground { .. })
            | (Self::AppWillEnterForeground { .. }, Self::AppWillEnterForeground { .. })
            | (Self::AppDidEnterForeground { .. }, Self::AppDidEnterForeground { .. })
            | (Self::Display { .. }, Self::Display { .. })
            | (Self::Window { .. }, Self::Window { .. })
            | (Self::KeyDown { .. }, Self::KeyDown { .. })
            | (Self::KeyUp { .. }, Self::KeyUp { .. })
            | (Self::TextEditing { .. }, Self::TextEditing { .. })
            | (Self::TextInput { .. }, Self::TextInput { .. })
            | (Self::MouseMotion { .. }, Self::MouseMotion { .. })
            | (Self::MouseButtonDown { .. }, Self::MouseButtonDown { .. })
            | (Self::MouseButtonUp { .. }, Self::MouseButtonUp { .. })
            | (Self::MouseWheel { .. }, Self::MouseWheel { .. })
            | (Self::JoyAxisMotion { .. }, Self::JoyAxisMotion { .. })
            | (Self::JoyHatMotion { .. }, Self::JoyHatMotion { .. })
            | (Self::JoyButtonDown { .. }, Self::JoyButtonDown { .. })
            | (Self::JoyButtonUp { .. }, Self::JoyButtonUp { .. })
            | (Self::JoyDeviceAdded { .. }, Self::JoyDeviceAdded { .. })
            | (Self::JoyDeviceRemoved { .. }, Self::JoyDeviceRemoved { .. })
            | (Self::GamepadAxisMotion { .. }, Self::GamepadAxisMotion { .. })
            | (Self::GamepadButtonDown { .. }, Self::GamepadButtonDown { .. })
            | (Self::GamepadButtonUp { .. }, Self::GamepadButtonUp { .. })
            | (Self::GamepadAdded { .. }, Self::GamepadAdded { .. })
            | (Self::GamepadRemoved { .. }, Self::GamepadRemoved { .. })
            | (Self::GamepadRemapped { .. }, Self::GamepadRemapped { .. })
            | (Self::GamepadTouchpadDown { .. }, Self::GamepadTouchpadDown { .. })
            | (Self::GamepadTouchpadMotion { .. }, Self::GamepadTouchpadMotion { .. })
            | (Self::GamepadTouchpadUp { .. }, Self::GamepadTouchpadUp { .. })
            | (Self::FingerDown { .. }, Self::FingerDown { .. })
            | (Self::FingerUp { .. }, Self::FingerUp { .. })
            | (Self::FingerMotion { .. }, Self::FingerMotion { .. })
            | (Self::FingerCanceled { .. }, Self::FingerCanceled { .. })
            | (Self::PinchBegin { .. }, Self::PinchBegin { .. })
            | (Self::PinchUpdate { .. }, Self::PinchUpdate { .. })
            | (Self::PinchEnd { .. }, Self::PinchEnd { .. })
            | (Self::ClipboardUpdate { .. }, Self::ClipboardUpdate { .. })
            | (Self::DropFile { .. }, Self::DropFile { .. })
            | (Self::DropText { .. }, Self::DropText { .. })
            | (Self::DropBegin { .. }, Self::DropBegin { .. })
            | (Self::DropComplete { .. }, Self::DropComplete { .. })
            | (Self::DropPosition { .. }, Self::DropPosition { .. })
            | (Self::AudioDeviceAdded { .. }, Self::AudioDeviceAdded { .. })
            | (Self::AudioDeviceRemoved { .. }, Self::AudioDeviceRemoved { .. })
            | (Self::RenderTargetsReset { .. }, Self::RenderTargetsReset { .. })
            | (Self::RenderDeviceReset { .. }, Self::RenderDeviceReset { .. })
            | (Self::RenderDeviceLost { .. }, Self::RenderDeviceLost { .. })
            | (Self::User { .. }, Self::User { .. })
            | (Self::Unknown { .. }, Self::Unknown { .. }) => true,
            #[cfg(feature = "hidapi")]
            (Self::GamepadSensorUpdated { .. }, Self::GamepadSensorUpdated { .. }) => true,
            _ => false,
        }
    }

    /// Returns the `timestamp` field of the event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    /// use sdl3::joystick::JoystickId;
    ///
    /// let ev = Event::JoyButtonDown {
    ///     timestamp: 12,
    ///     which: JoystickId::new(0),
    ///     button_idx: 0,
    /// };
    /// assert!(ev.get_timestamp() == 12);
    /// ```
    pub fn get_timestamp(&self) -> u64 {
        *match self {
            Self::Quit { timestamp, .. } => timestamp,
            Self::Window { timestamp, .. } => timestamp,
            Self::AppTerminating { timestamp, .. } => timestamp,
            Self::AppLowMemory { timestamp, .. } => timestamp,
            Self::AppWillEnterBackground { timestamp, .. } => timestamp,
            Self::AppDidEnterBackground { timestamp, .. } => timestamp,
            Self::AppWillEnterForeground { timestamp, .. } => timestamp,
            Self::AppDidEnterForeground { timestamp, .. } => timestamp,
            Self::Display { timestamp, .. } => timestamp,
            Self::KeyDown { timestamp, .. } => timestamp,
            Self::KeyUp { timestamp, .. } => timestamp,
            Self::TextEditing { timestamp, .. } => timestamp,
            Self::TextInput { timestamp, .. } => timestamp,
            Self::MouseMotion { timestamp, .. } => timestamp,
            Self::MouseButtonDown { timestamp, .. } => timestamp,
            Self::MouseButtonUp { timestamp, .. } => timestamp,
            Self::MouseWheel { timestamp, .. } => timestamp,
            Self::JoyAxisMotion { timestamp, .. } => timestamp,
            Self::JoyHatMotion { timestamp, .. } => timestamp,
            Self::JoyButtonDown { timestamp, .. } => timestamp,
            Self::JoyButtonUp { timestamp, .. } => timestamp,
            Self::JoyDeviceAdded { timestamp, .. } => timestamp,
            Self::JoyDeviceRemoved { timestamp, .. } => timestamp,
            Self::GamepadAxisMotion { timestamp, .. } => timestamp,
            Self::GamepadButtonDown { timestamp, .. } => timestamp,
            Self::GamepadButtonUp { timestamp, .. } => timestamp,
            Self::GamepadAdded { timestamp, .. } => timestamp,
            Self::GamepadRemoved { timestamp, .. } => timestamp,
            Self::GamepadRemapped { timestamp, .. } => timestamp,
            Self::GamepadTouchpadDown { timestamp, .. } => timestamp,
            Self::GamepadTouchpadMotion { timestamp, .. } => timestamp,
            Self::GamepadTouchpadUp { timestamp, .. } => timestamp,
            #[cfg(feature = "hidapi")]
            Self::GamepadSensorUpdated { timestamp, .. } => timestamp,
            Self::FingerDown { timestamp, .. } => timestamp,
            Self::FingerUp { timestamp, .. } => timestamp,
            Self::FingerMotion { timestamp, .. } => timestamp,
            Self::FingerCanceled { timestamp, .. } => timestamp,
            Self::PinchBegin { timestamp, .. } => timestamp,
            Self::PinchUpdate { timestamp, .. } => timestamp,
            Self::PinchEnd { timestamp, .. } => timestamp,
            Self::ClipboardUpdate { timestamp, .. } => timestamp,
            Self::DropFile { timestamp, .. } => timestamp,
            Self::DropText { timestamp, .. } => timestamp,
            Self::DropBegin { timestamp, .. } => timestamp,
            Self::DropComplete { timestamp, .. } => timestamp,
            Self::DropPosition { timestamp, .. } => timestamp,
            Self::AudioDeviceAdded { timestamp, .. } => timestamp,
            Self::AudioDeviceRemoved { timestamp, .. } => timestamp,
            Self::PenProximityIn { timestamp, .. } => timestamp,
            Self::PenProximityOut { timestamp, .. } => timestamp,
            Self::PenDown { timestamp, .. } => timestamp,
            Self::PenUp { timestamp, .. } => timestamp,
            Self::PenMotion { timestamp, .. } => timestamp,
            Self::PenButtonUp { timestamp, .. } => timestamp,
            Self::PenButtonDown { timestamp, .. } => timestamp,
            Self::PenAxis { timestamp, .. } => timestamp,
            Self::RenderTargetsReset { timestamp, .. } => timestamp,
            Self::RenderDeviceReset { timestamp, .. } => timestamp,
            Self::RenderDeviceLost { timestamp, .. } => timestamp,
            Self::User { timestamp, .. } => timestamp,
            Self::Unknown { timestamp, .. } => timestamp,
        }
    }

    /// Returns the `window_id` field of the event if it's present (not all events have it!).
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    /// use sdl3::joystick::JoystickId;
    ///
    /// let ev = Event::JoyButtonDown {
    ///     timestamp: 0,
    ///     which: JoystickId::new(0),
    ///     button_idx: 0,
    /// };
    /// assert!(ev.get_window_id() == None);
    ///
    /// let another_ev = Event::DropBegin {
    ///     timestamp: 0,
    ///     window_id: 3,
    /// };
    /// assert!(another_ev.get_window_id() == Some(3));
    /// ```
    pub fn get_window_id(&self) -> Option<u32> {
        match self {
            Self::Window { window_id, .. } => Some(*window_id),
            Self::KeyDown { window_id, .. } => Some(*window_id),
            Self::KeyUp { window_id, .. } => Some(*window_id),
            Self::TextEditing { window_id, .. } => Some(*window_id),
            Self::TextInput { window_id, .. } => Some(*window_id),
            Self::MouseMotion { window_id, .. } => Some(*window_id),
            Self::MouseButtonDown { window_id, .. } => Some(*window_id),
            Self::MouseButtonUp { window_id, .. } => Some(*window_id),
            Self::MouseWheel { window_id, .. } => Some(*window_id),
            Self::FingerDown { window_id, .. } => Some(*window_id),
            Self::FingerUp { window_id, .. } => Some(*window_id),
            Self::FingerMotion { window_id, .. } => Some(*window_id),
            Self::FingerCanceled { window_id, .. } => Some(*window_id),
            Self::PinchBegin { window_id, .. } => Some(*window_id),
            Self::PinchUpdate { window_id, .. } => Some(*window_id),
            Self::PinchEnd { window_id, .. } => Some(*window_id),
            Self::DropFile { window_id, .. } => Some(*window_id),
            Self::DropText { window_id, .. } => Some(*window_id),
            Self::DropBegin { window_id, .. } => Some(*window_id),
            Self::DropComplete { window_id, .. } => Some(*window_id),
            Self::DropPosition { window_id, .. } => Some(*window_id),
            Self::PenProximityIn { window, .. } => Some(*window),
            Self::PenProximityOut { window, .. } => Some(*window),
            Self::PenDown { window, .. } => Some(*window),
            Self::PenUp { window, .. } => Some(*window),
            Self::PenMotion { window, .. } => Some(*window),
            Self::PenButtonUp { window, .. } => Some(*window),
            Self::PenButtonDown { window, .. } => Some(*window),
            Self::PenAxis { window, .. } => Some(*window),
            Self::RenderTargetsReset { window_id, .. } => Some(*window_id),
            Self::RenderDeviceReset { window_id, .. } => Some(*window_id),
            Self::RenderDeviceLost { window_id, .. } => Some(*window_id),
            Self::User { window_id, .. } => Some(*window_id),
            _ => None,
        }
    }

    /// Returns `true` if this is a window event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(ev.is_window());
    ///
    /// let ev = Event::AppLowMemory {
    ///     timestamp: 0,
    /// };
    /// assert!(ev.is_window());
    ///
    /// let another_ev = Event::TextInput {
    ///     timestamp: 0,
    ///     window_id: 0,
    ///     text: String::new(),
    /// };
    /// assert!(another_ev.is_window() == false); // Not a window event!
    /// ```
    pub fn is_window(&self) -> bool {
        matches!(
            self,
            Self::Quit { .. }
                | Self::AppTerminating { .. }
                | Self::AppLowMemory { .. }
                | Self::AppWillEnterBackground { .. }
                | Self::AppDidEnterBackground { .. }
                | Self::AppWillEnterForeground { .. }
                | Self::AppDidEnterForeground { .. }
                | Self::Window { .. }
        )
    }

    /// Returns `true` if this is a keyboard event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    /// use sdl3::keyboard::Mod;
    ///
    /// let ev = Event::KeyDown {
    ///     timestamp: 0,
    ///     window_id: 0,
    ///     keycode: None,
    ///     scancode: None,
    ///     keymod: Mod::empty(),
    ///     repeat: false,
    ///     which: 0,
    ///     raw: 0,
    /// };
    /// assert!(ev.is_keyboard());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_keyboard() == false); // Not a keyboard event!
    /// ```
    pub fn is_keyboard(&self) -> bool {
        matches!(self, Self::KeyDown { .. } | Self::KeyUp { .. })
    }

    /// Returns `true` if this is a text event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::TextInput {
    ///     timestamp: 0,
    ///     window_id: 0,
    ///     text: String::new(),
    /// };
    /// assert!(ev.is_text());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_text() == false); // Not a text event!
    /// ```
    pub fn is_text(&self) -> bool {
        matches!(self, Self::TextEditing { .. } | Self::TextInput { .. })
    }

    /// Returns `true` if this is a mouse event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    /// use sdl3::mouse::MouseWheelDirection;
    ///
    /// let ev = Event::MouseWheel {
    ///     timestamp: 0,
    ///     window_id: 0,
    ///     which: 0,
    ///     x: 0.0,
    ///     y: 0.0,
    ///     direction: MouseWheelDirection::Normal,
    ///     mouse_x: 0.0,
    ///     mouse_y: 0.0,
    ///     integer_x: 0,
    ///     integer_y: 0,
    /// };
    /// assert!(ev.is_mouse());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_mouse() == false); // Not a mouse event!
    /// ```
    pub fn is_mouse(&self) -> bool {
        matches!(
            self,
            Self::MouseMotion { .. }
                | Self::MouseButtonDown { .. }
                | Self::MouseButtonUp { .. }
                | Self::MouseWheel { .. }
        )
    }

    /// Returns `true` if this is a gamepad event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    /// use sdl3::joystick::JoystickId;
    ///
    /// let ev = Event::GamepadAdded {
    ///     timestamp: 0,
    ///     which: JoystickId::new(0),
    /// };
    /// assert!(ev.is_gamepad());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_gamepad() == false); // Not a gamepad event!
    /// ```
    pub fn is_gamepad(&self) -> bool {
        match self {
            Self::GamepadAxisMotion { .. }
            | Self::GamepadButtonDown { .. }
            | Self::GamepadButtonUp { .. }
            | Self::GamepadAdded { .. }
            | Self::GamepadRemoved { .. }
            | Self::GamepadRemapped { .. }
            | Self::GamepadTouchpadDown { .. }
            | Self::GamepadTouchpadMotion { .. }
            | Self::GamepadTouchpadUp { .. } => true,
            #[cfg(feature = "hidapi")]
            Self::GamepadSensorUpdated { .. } => true,
            _ => false,
        }
    }

    /// Returns `true` if this is a gamepad event.
    ///
    /// **Deprecated**: Use [`is_gamepad()`](Self::is_gamepad) instead.
    #[deprecated(since = "0.18.0", note = "renamed to is_gamepad()")]
    pub fn is_controller(&self) -> bool {
        self.is_gamepad()
    }

    /// Returns `true` if this is a joy event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    /// use sdl3::joystick::JoystickId;
    ///
    /// let ev = Event::JoyButtonUp {
    ///     timestamp: 0,
    ///     which: JoystickId::new(0),
    ///     button_idx: 0,
    /// };
    /// assert!(ev.is_joy());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_joy() == false); // Not a joy event!
    /// ```
    pub fn is_joy(&self) -> bool {
        matches!(
            self,
            Self::JoyAxisMotion { .. }
                | Self::JoyHatMotion { .. }
                | Self::JoyButtonDown { .. }
                | Self::JoyButtonUp { .. }
                | Self::JoyDeviceAdded { .. }
                | Self::JoyDeviceRemoved { .. }
        )
    }

    /// Returns `true` if this is a finger event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::FingerMotion {
    ///     timestamp: 0,
    ///     touch_id: 0,
    ///     finger_id: 0,
    ///     x: 0.,
    ///     y: 0.,
    ///     dx: 0.,
    ///     dy: 0.,
    ///     pressure: 0.,
    ///     window_id: 0,
    /// };
    /// assert!(ev.is_finger());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_finger() == false); // Not a finger event!
    /// ```
    pub fn is_finger(&self) -> bool {
        matches!(
            self,
            Self::FingerDown { .. }
                | Self::FingerUp { .. }
                | Self::FingerMotion { .. }
                | Self::FingerCanceled { .. }
        )
    }

    /// Returns `true` if this is a pinch gesture event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::PinchUpdate {
    ///     timestamp: 0,
    ///     scale: 1.5,
    ///     window_id: 0,
    /// };
    /// assert!(ev.is_pinch());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_pinch() == false); // Not a pinch event!
    /// ```
    pub fn is_pinch(&self) -> bool {
        matches!(
            self,
            Self::PinchBegin { .. } | Self::PinchUpdate { .. } | Self::PinchEnd { .. }
        )
    }

    /// Returns `true` if this is a pen event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    /// use sdl3::pen::{PenDeviceType, PenInputFlags};
    ///
    /// let ev = Event::PenDown {
    ///     timestamp: 0,
    ///     which: 0,
    ///     window: 0,
    ///     x: 0.,
    ///     y: 0.,
    ///     eraser: false,
    ///     pen_state: PenInputFlags::DOWN,
    ///     device_type: PenDeviceType::Unknown,
    /// };
    /// assert!(ev.is_pen());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_pen() == false); // Not a pen event!
    /// ```
    pub fn is_pen(&self) -> bool {
        matches!(
            self,
            Self::PenProximityIn { .. }
                | Self::PenProximityOut { .. }
                | Self::PenDown { .. }
                | Self::PenUp { .. }
                | Self::PenMotion { .. }
                | Self::PenButtonUp { .. }
                | Self::PenButtonDown { .. }
                | Self::PenAxis { .. }
        )
    }

    /// Returns `true` if this is a drop event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::DropBegin {
    ///     timestamp: 0,
    ///     window_id: 3,
    /// };
    /// assert!(ev.is_drop());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_drop() == false); // Not a drop event!
    /// ```
    pub fn is_drop(&self) -> bool {
        matches!(
            self,
            Self::DropFile { .. }
                | Self::DropText { .. }
                | Self::DropBegin { .. }
                | Self::DropComplete { .. }
                | Self::DropPosition { .. }
        )
    }

    /// Returns `true` if this is an audio event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::AudioDeviceAdded {
    ///     timestamp: 0,
    ///     which: 3,
    ///     iscapture: false,
    /// };
    /// assert!(ev.is_audio());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_audio() == false); // Not an audio event!
    /// ```
    pub fn is_audio(&self) -> bool {
        matches!(
            self,
            Self::AudioDeviceAdded { .. } | Self::AudioDeviceRemoved { .. }
        )
    }

    /// Returns `true` if this is a render event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::RenderTargetsReset {
    ///     timestamp: 0,
    ///     window_id: 3,
    /// };
    /// assert!(ev.is_render());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_render() == false); // Not a render event!
    /// ```
    pub fn is_render(&self) -> bool {
        matches!(
            self,
            Self::RenderTargetsReset { .. }
                | Self::RenderDeviceReset { .. }
                | Self::RenderDeviceLost { .. }
        )
    }

    /// Returns `true` if this is a user event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::User {
    ///     timestamp: 0,
    ///     window_id: 0,
    ///     type_: 0,
    ///     code: 0,
    ///     data1: ::std::ptr::null_mut(),
    ///     data2: ::std::ptr::null_mut(),
    /// };
    /// assert!(ev.is_user());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_user() == false); // Not a user event!
    /// ```
    pub fn is_user(&self) -> bool {
        matches!(self, Self::User { .. })
    }

    /// Returns `true` if this is an unknown event.
    ///
    /// # Example
    ///
    /// ```
    /// use sdl3::event::Event;
    ///
    /// let ev = Event::Unknown {
    ///     timestamp: 0,
    ///     type_: 0,
    /// };
    /// assert!(ev.is_unknown());
    ///
    /// let another_ev = Event::Quit {
    ///     timestamp: 0,
    /// };
    /// assert!(another_ev.is_unknown() == false); // Not an unknown event!
    /// ```
    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown { .. })
    }

    // Returns `None` if the event cannot be converted to its raw form (should not happen).
    pub fn get_converted_coords<T: crate::render::RenderTarget>(
        &self,
        canvas: &crate::render::Canvas<T>,
    ) -> Option<Event> {
        let mut raw = self.to_ll()?;
        unsafe {
            sys::render::SDL_ConvertEventToRenderCoordinates(canvas.raw(), &mut raw);
        }
        // SAFETY: `raw` came from `to_ll` and was only adjusted in place by SDL.
        Some(unsafe { Self::from_ll(raw) })
    }

    // Returns `true` on success and false if the event cannot be converted to its raw form (should not happen)
    pub fn convert_coords<T: crate::render::RenderTarget>(
        &mut self,
        canvas: &crate::render::Canvas<T>,
    ) -> bool {
        if let Some(mut raw) = self.to_ll() {
            unsafe {
                sys::render::SDL_ConvertEventToRenderCoordinates(canvas.raw(), &mut raw);
            }
            // SAFETY: `raw` came from `to_ll` and was only adjusted in place by SDL.
            *self = unsafe { Self::from_ll(raw) };
            true
        } else {
            false
        }
    }
}

unsafe fn poll_event() -> Option<Event> {
    let mut raw = mem::MaybeUninit::uninit();
    let has_pending = sys::events::SDL_PollEvent(raw.as_mut_ptr());

    if has_pending {
        Some(Event::from_ll(raw.assume_init()))
    } else {
        None
    }
}

unsafe fn wait_event() -> Event {
    let mut raw = mem::MaybeUninit::uninit();
    let success = sys::events::SDL_WaitEvent(raw.as_mut_ptr());

    if success {
        Event::from_ll(raw.assume_init())
    } else {
        panic!("{}", get_error())
    }
}

unsafe fn wait_event_timeout(timeout: u32) -> Option<Event> {
    let mut raw = mem::MaybeUninit::uninit();
    let success = sys::events::SDL_WaitEventTimeout(raw.as_mut_ptr(), timeout as c_int);

    if success {
        Some(Event::from_ll(raw.assume_init()))
    } else {
        None
    }
}

impl crate::EventPump {
    /// Polls for currently pending events.
    ///
    /// If no events are pending, `None` is returned.
    pub fn poll_event(&mut self) -> Option<Event> {
        unsafe { poll_event() }
    }

    /// Returns a polling iterator that calls `poll_event()`.
    /// The iterator will terminate once there are no more pending events.
    ///
    /// # Example
    /// ```no_run
    /// let sdl_context = sdl3::init().unwrap();
    /// let mut event_pump = sdl_context.event_pump().unwrap();
    ///
    /// for event in event_pump.poll_iter() {
    ///     use sdl3::event::Event;
    ///     match event {
    ///         Event::KeyDown {..} => { /*...*/ }
    ///         _ => ()
    ///     }
    /// }
    /// ```
    pub fn poll_iter(&mut self) -> EventPollIterator<'_> {
        EventPollIterator {
            _marker: PhantomData,
        }
    }

    /// Pumps the event loop, gathering events from the input devices.
    #[doc(alias = "SDL_PumpEvents")]
    pub fn pump_events(&mut self) {
        unsafe {
            sys::events::SDL_PumpEvents();
        };
    }

    /// Waits indefinitely for the next available event.
    pub fn wait_event(&mut self) -> Event {
        unsafe { wait_event() }
    }

    /// Waits until the specified timeout for the next available event.
    ///
    /// Returns `None` if no event is available within the timeout.
    pub fn wait_event_timeout(&mut self, timeout: Duration) -> Option<Event> {
        let timeout_ms = timeout.as_millis().min(i32::MAX as u128) as u32;
        unsafe { wait_event_timeout(timeout_ms) }
    }

    /// Convenience method that calls [`wait_event_timeout`](Self::wait_event_timeout)
    /// with a timeout in milliseconds.
    pub fn wait_event_timeout_ms(&mut self, timeout_ms: u32) -> Option<Event> {
        unsafe { wait_event_timeout(timeout_ms) }
    }

    /// Returns a waiting iterator that calls `wait_event()`.
    ///
    /// Note: The iterator will never terminate.
    pub fn wait_iter(&mut self) -> EventWaitIterator<'_> {
        EventWaitIterator {
            _marker: PhantomData,
        }
    }

    /// Returns an iterator that waits for events up to the specified timeout.
    ///
    /// The iterator yields events until the total time since the iterator was
    /// created exceeds the timeout duration. This means the iterator will
    /// terminate after the timeout even if events are continuously available.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use std::time::Duration;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let sdl = sdl3::init()?;
    /// let mut event_pump = sdl.event_pump()?;
    ///
    /// // Collect events for up to 100ms
    /// for event in event_pump.wait_timeout_iter(Duration::from_millis(100)) {
    ///     // handle event
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn wait_timeout_iter(&mut self, timeout: Duration) -> EventWaitTimeoutIterator<'_> {
        EventWaitTimeoutIterator {
            _marker: PhantomData,
            deadline: Instant::now() + timeout,
            has_polled: false,
        }
    }

    /// Convenience method that calls [`wait_timeout_iter`](Self::wait_timeout_iter)
    /// with a timeout in milliseconds.
    pub fn wait_timeout_iter_ms(&mut self, timeout_ms: u32) -> EventWaitTimeoutIterator<'_> {
        self.wait_timeout_iter(Duration::from_millis(timeout_ms as u64))
    }

    #[inline]
    pub fn keyboard_state(&self) -> crate::keyboard::KeyboardState {
        crate::keyboard::KeyboardState::new(self)
    }

    #[inline]
    #[track_caller]
    pub fn mouse_state(&self) -> crate::mouse::MouseState {
        crate::mouse::MouseState::new(self)
    }

    #[inline]
    #[track_caller]
    pub fn relative_mouse_state(&self) -> crate::mouse::RelativeMouseState {
        crate::mouse::RelativeMouseState::new(self)
    }
}

/// An iterator that calls `EventPump::poll_event()`.
#[must_use = "iterators are lazy and do nothing unless consumed"]
pub struct EventPollIterator<'a> {
    _marker: PhantomData<&'a ()>,
}

impl Iterator for EventPollIterator<'_> {
    type Item = Event;

    fn next(&mut self) -> Option<Event> {
        unsafe { poll_event() }
    }
}

/// An iterator that calls `EventPump::wait_event()`.
#[must_use = "iterators are lazy and do nothing unless consumed"]
pub struct EventWaitIterator<'a> {
    _marker: PhantomData<&'a ()>,
}

impl Iterator for EventWaitIterator<'_> {
    type Item = Event;
    fn next(&mut self) -> Option<Event> {
        unsafe { Some(wait_event()) }
    }
}

/// An iterator that waits for events until a deadline is reached.
///
/// Created by [`EventPump::wait_timeout_iter`](crate::EventPump::wait_timeout_iter).
///
/// The iterator yields events until the current time exceeds the deadline.
/// The timeout is applied to the total iteration time, not per-event,
/// ensuring the iterator terminates after the specified duration even if
/// events are continuously available.
#[must_use = "iterators are lazy and do nothing unless consumed"]
pub struct EventWaitTimeoutIterator<'a> {
    _marker: PhantomData<&'a ()>,
    deadline: Instant,
    has_polled: bool,
}

impl Iterator for EventWaitTimeoutIterator<'_> {
    type Item = Event;
    fn next(&mut self) -> Option<Event> {
        let now = Instant::now();
        // If deadline passed and we've polled at least once, stop.
        // This ensures Duration::ZERO still polls for pending events.
        if now >= self.deadline && self.has_polled {
            return None;
        }
        self.has_polled = true;
        let remaining = self.deadline.saturating_duration_since(now);
        // Convert to milliseconds, clamping to i32::MAX for SDL
        let timeout_ms = remaining.as_millis().min(i32::MAX as u128) as u32;
        unsafe { wait_event_timeout(timeout_ms) }
    }
}

/// A sendible type that can push events to the event queue.
pub struct EventSender {
    _priv: (),
}

impl EventSender {
    /// Pushes an event to the event queue.
    #[doc(alias = "SDL_PushEvent")]
    pub fn push_event(&self, event: Event) -> Result<(), Error> {
        match event.to_ll() {
            Some(mut raw_event) => {
                let ok = unsafe { sys::events::SDL_PushEvent(&mut raw_event) };
                if ok {
                    Ok(())
                } else {
                    Err(get_error())
                }
            }
            None => Err(Error(
                "Cannot push unsupported event type to the queue".to_owned(),
            )),
        }
    }

    /// Push a custom event
    ///
    /// If the event type ``T`` was not registered using
    /// [EventSubsystem::register_custom_event](crate::EventSubsystem::register_custom_event),
    /// this method will panic.
    ///
    /// # Example: pushing and receiving a custom event
    /// ```
    /// struct SomeCustomEvent {
    ///     a: i32
    /// }
    ///
    /// let sdl = sdl3::init().unwrap();
    /// let ev = sdl.event().unwrap();
    /// let mut ep = sdl.event_pump().unwrap();
    ///
    /// ev.register_custom_event::<SomeCustomEvent>().unwrap();
    ///
    /// let event = SomeCustomEvent { a: 42 };
    ///
    /// ev.push_custom_event(event);
    ///
    /// let received = ep.poll_event().unwrap(); // or within a for event in ep.poll_iter()
    /// if received.is_user_event() {
    ///     let e2 = received.as_user_event_type::<SomeCustomEvent>().unwrap();
    ///     assert_eq!(e2.a, 42);
    /// }
    /// ```
    ///
    /// The value can be taken on another thread, so it has to be [`Send`]:
    /// ```compile_fail,E0277
    /// # let sdl = sdl3::init().unwrap();
    /// # let ev = sdl.event().unwrap();
    /// ev.event_sender().push_custom_event(std::rc::Rc::new(42));
    /// ```
    pub fn push_custom_event<T: ::std::any::Any + Send>(&self, event: T) -> Result<(), Error> {
        use std::any::TypeId;
        let mut cet = CUSTOM_EVENT_TYPES.lock().unwrap();
        let type_id = TypeId::of::<Box<T>>();

        let user_event_id = *match cet.type_id_to_sdl_id.get(&type_id) {
            Some(id) => id,
            None => {
                return Err(Error(
                    "Type is not registered as a custom event type!".to_owned(),
                ));
            }
        };

        let data1 = Box::into_raw(Box::new(event)) as *mut c_void;
        cet.last_payload += 1;
        let payload = cet.last_payload;
        cet.payloads.insert(
            payload,
            CustomEventPayload {
                type_id,
                address: data1 as usize,
            },
        );
        drop(cet);

        let event = Event::User {
            timestamp: 0,
            window_id: 0,
            type_: user_event_id,
            code: 0,
            data1,
            data2: payload as *mut c_void,
        };

        self.push_event(event.clone()).inspect_err(|_| {
            // It never got into the queue, so free the value here.
            drop(event.as_user_event_type::<T>());
        })
    }
}

/// A callback trait for [`EventSubsystem::add_event_watch`](crate::EventSubsystem::add_event_watch).
pub trait EventWatchCallback: Send + 'static {
    fn callback(&mut self, event: Event);
}

/// An handler for the event watch callback.
/// One must bind this struct in a variable as long as you want to keep the callback active.
/// For further information, see
/// [`EventSubsystem::add_event_watch`](crate::EventSubsystem::add_event_watch).
pub struct EventWatch<CB: EventWatchCallback> {
    activated: bool,
    callback: Box<CB>,
}

impl<CB: EventWatchCallback> EventWatch<CB> {
    fn add(callback: CB) -> EventWatch<CB> {
        let f = Box::new(callback);
        let mut watch = EventWatch {
            activated: false,
            callback: f,
        };
        watch.activate();
        watch
    }

    /// Activates the event watch.
    /// Does nothing if it is already activated.
    pub fn activate(&mut self) {
        if !self.activated {
            self.activated = true;
            unsafe { sys::events::SDL_AddEventWatch(self.filter(), self.callback()) };
        }
    }

    /// Deactivates the event watch.
    /// Does nothing if it is already activated.
    pub fn deactivate(&mut self) {
        if self.activated {
            self.activated = false;
            unsafe { sys::events::SDL_RemoveEventWatch(self.filter(), self.callback()) };
        }
    }

    /// Returns if the event watch is activated.
    pub fn activated(&self) -> bool {
        self.activated
    }

    /// Set the activation state of the event watch.
    pub fn set_activated(&mut self, activate: bool) {
        if activate {
            self.activate();
        } else {
            self.deactivate();
        }
    }

    fn filter(&self) -> SDL_EventFilter {
        Some(event_callback_marshall::<CB>)
    }

    fn callback(&mut self) -> *mut c_void {
        &mut *self.callback as *mut _ as *mut c_void
    }
}

impl<CB: EventWatchCallback> Drop for EventWatch<CB> {
    fn drop(&mut self) {
        self.deactivate();
    }
}

extern "C" fn event_callback_marshall<CB: EventWatchCallback>(
    user_data: *mut c_void,
    event: *mut sdl3_sys::events::SDL_Event,
) -> bool {
    let f: &mut CB = unsafe { &mut *(user_data as *mut _) };
    let event = unsafe { Event::from_ll(*event) };
    f.callback(event);
    false
}

impl<F: FnMut(Event) + Send + 'static> EventWatchCallback for F {
    fn callback(&mut self, event: Event) {
        self(event)
    }
}

#[cfg(test)]
mod test {
    use crate::pen::{PenDeviceType, PenInputFlags};
    use crate::sys;
    use crate::video::Display;
    use std::ffi::c_char;
    use std::ptr;

    use super::super::gamepad::{Axis, Button};
    use super::super::joystick::{HatState, JoystickId};
    use super::super::keyboard::{Keycode, Mod, Scancode};
    use super::super::mouse::{MouseButton, MouseState, MouseWheelDirection};
    use super::super::video::Orientation;
    use super::DisplayEvent;
    use super::Event;
    use super::WindowEvent;

    // Tests a round-trip conversion from an Event type to
    // the SDL event type and back, to make sure it's sane.
    #[test]
    fn test_to_from_ll() {
        {
            let e = Event::Quit { timestamp: 0 };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::Display {
                timestamp: 0,
                display: Display::from_ll(sys::video::SDL_DisplayID(1)),
                display_event: DisplayEvent::Orientation(Orientation::LandscapeFlipped),
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        for win_event in [
            WindowEvent::HitTest(1, 2),
            WindowEvent::ICCProfChanged,
            WindowEvent::DisplayChanged(3),
        ] {
            let e = Event::Window {
                timestamp: 0,
                window_id: 0,
                win_event,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::Window {
                timestamp: 0,
                window_id: 0,
                win_event: WindowEvent::Resized(1, 2),
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::KeyDown {
                timestamp: 0,
                window_id: 1,
                keycode: Some(Keycode::Q),
                scancode: Some(Scancode::Q),
                keymod: Mod::all(),
                repeat: false,
                which: 0,
                raw: 0,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::KeyUp {
                timestamp: 123,
                window_id: 0,
                keycode: Some(Keycode::R),
                scancode: Some(Scancode::R),
                keymod: Mod::empty(),
                repeat: true,
                which: 0,
                raw: 0,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::MouseMotion {
                timestamp: 0,
                window_id: 0,
                which: 1,
                mousestate: MouseState::from_sdl_state(1),
                x: 3.,
                y: 91.,
                xrel: -1.,
                yrel: 43.,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::MouseButtonDown {
                timestamp: 5634,
                window_id: 2,
                which: 0,
                mouse_btn: MouseButton::Left,
                clicks: 1,
                x: 543.,
                y: 345.,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::MouseButtonUp {
                timestamp: 0,
                window_id: 2,
                which: 0,
                mouse_btn: MouseButton::Left,
                clicks: 1,
                x: 543.,
                y: 345.,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::MouseWheel {
                timestamp: 1,
                window_id: 0,
                which: 32,
                x: 23.,
                y: 91.,
                direction: MouseWheelDirection::Flipped,
                mouse_x: 2.,
                mouse_y: 3.,
                integer_x: -3,
                integer_y: 5,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::JoyAxisMotion {
                timestamp: 0,
                which: JoystickId::new(1),
                axis_idx: 1,
                value: 12,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::JoyHatMotion {
                timestamp: 0,
                which: JoystickId::new(3),
                hat_idx: 1,
                state: HatState::Left,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::JoyButtonDown {
                timestamp: 0,
                which: JoystickId::new(0),
                button_idx: 3,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::JoyButtonUp {
                timestamp: 9876,
                which: JoystickId::new(1),
                button_idx: 2,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::JoyDeviceAdded {
                timestamp: 0,
                which: JoystickId::new(1),
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::JoyDeviceRemoved {
                timestamp: 0,
                which: JoystickId::new(2),
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::GamepadAxisMotion {
                timestamp: 53,
                which: JoystickId::new(0),
                axis: Axis::LeftX,
                value: 3,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::GamepadButtonDown {
                timestamp: 0,
                which: JoystickId::new(1),
                button: Button::Guide,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::GamepadButtonUp {
                timestamp: 654214,
                which: JoystickId::new(0),
                button: Button::DPadRight,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::GamepadAdded {
                timestamp: 543,
                which: JoystickId::new(3),
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::GamepadRemoved {
                timestamp: 555,
                which: JoystickId::new(3),
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::GamepadRemapped {
                timestamp: 654,
                which: JoystickId::new(0),
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::PinchBegin {
                timestamp: 700,
                scale: 1.0,
                window_id: 2,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::PinchUpdate {
                timestamp: 701,
                scale: 1.25,
                window_id: 2,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
        {
            let e = Event::PinchEnd {
                timestamp: 702,
                scale: 0.5,
                window_id: 2,
            };
            let e2 = unsafe { Event::from_ll(e.clone().to_ll().unwrap()) };
            assert_eq!(e, e2);
        }
    }

    #[test]
    fn test_from_ll_keymod_keydown_unknown_bits() {
        let mut raw_event = Event::KeyDown {
            timestamp: 0,
            window_id: 1,
            keycode: Some(Keycode::Q),
            scancode: Some(Scancode::Q),
            keymod: Mod::empty(),
            repeat: false,
            which: 0,
            raw: 0,
        }
        .to_ll()
        .unwrap();

        // Simulate SDL setting bits unknown to us, see PR #780
        raw_event.key.r#mod = sys::keycode::SDL_Keymod(0xffff);

        if let Event::KeyDown { keymod, .. } = unsafe { Event::from_ll(raw_event) } {
            assert_eq!(keymod, Mod::all());
        } else {
            panic!()
        }
    }

    #[test]
    fn test_from_ll_render_device_lost() {
        let raw_event = sys::events::SDL_Event {
            render: sys::events::SDL_RenderEvent {
                r#type: sys::events::SDL_EVENT_RENDER_DEVICE_LOST,
                timestamp: 7,
                windowID: sys::video::SDL_WindowID(3),
                ..Default::default()
            },
        };
        // SAFETY: The event type matches the initialized render member.
        let event = unsafe { Event::from_ll(raw_event) };
        assert_eq!(
            event,
            Event::RenderDeviceLost {
                timestamp: 7,
                window_id: 3,
            }
        );
        assert!(event.is_same_kind_as(&Event::RenderDeviceLost {
            timestamp: 8,
            window_id: 4,
        }));
        assert!(!event.is_same_kind_as(&Event::RenderDeviceReset {
            timestamp: 7,
            window_id: 3,
        }));
        assert_eq!(event.get_window_id(), Some(3));
        assert!(event.is_render());
        assert_eq!(event.get_timestamp(), 7);
    }

    #[test]
    fn test_from_ll_keymod_keyup_unknown_bits() {
        let mut raw_event = Event::KeyUp {
            timestamp: 0,
            window_id: 1,
            keycode: Some(Keycode::Q),
            scancode: Some(Scancode::Q),
            keymod: Mod::empty(),
            repeat: false,
            which: 0,
            raw: 0,
        }
        .to_ll()
        .unwrap();

        // Simulate SDL setting bits unknown to us, see PR #780
        raw_event.key.r#mod = sys::keycode::SDL_Keymod(0xffff);

        if let Event::KeyUp { keymod, .. } = unsafe { Event::from_ll(raw_event) } {
            assert_eq!(keymod, Mod::all());
        } else {
            panic!()
        }
    }

    fn from_raw_gamepad_axis(axis: u8) -> Event {
        // SAFETY: The event type matches the initialized gaxis member.
        unsafe {
            Event::from_ll(sys::events::SDL_Event {
                gaxis: sys::events::SDL_GamepadAxisEvent {
                    r#type: sys::events::SDL_EVENT_GAMEPAD_AXIS_MOTION,
                    timestamp: 7,
                    which: sys::joystick::SDL_JoystickID(1),
                    axis,
                    value: 42,
                    ..Default::default()
                },
            })
        }
    }

    fn from_raw_gamepad_button(r#type: sys::events::SDL_EventType, button: u8) -> Event {
        // SAFETY: Callers only pass gamepad button event types.
        unsafe {
            Event::from_ll(sys::events::SDL_Event {
                gbutton: sys::events::SDL_GamepadButtonEvent {
                    r#type,
                    timestamp: 7,
                    which: sys::joystick::SDL_JoystickID(1),
                    button,
                    ..Default::default()
                },
            })
        }
    }

    fn from_raw_text_input(text: *const c_char) -> Event {
        // SAFETY: Callers pass null or a pointer to a live C string.
        unsafe {
            Event::from_ll(sys::events::SDL_Event {
                text: sys::events::SDL_TextInputEvent {
                    r#type: sys::events::SDL_EVENT_TEXT_INPUT,
                    timestamp: 7,
                    windowID: sys::video::SDL_WindowID(1),
                    text,
                    ..Default::default()
                },
            })
        }
    }

    fn from_raw_text_editing(text: *const c_char) -> Event {
        // SAFETY: Callers pass null or a pointer to a live C string.
        unsafe {
            Event::from_ll(sys::events::SDL_Event {
                edit: sys::events::SDL_TextEditingEvent {
                    r#type: sys::events::SDL_EVENT_TEXT_EDITING,
                    timestamp: 7,
                    windowID: sys::video::SDL_WindowID(1),
                    text,
                    start: 2,
                    length: 3,
                    ..Default::default()
                },
            })
        }
    }

    fn from_raw_drop(r#type: sys::events::SDL_EventType, data: *const c_char) -> Event {
        // SAFETY: Callers pass null or a pointer to a live C string.
        unsafe {
            Event::from_ll(sys::events::SDL_Event {
                drop: sys::events::SDL_DropEvent {
                    r#type,
                    timestamp: 7,
                    windowID: sys::video::SDL_WindowID(1),
                    data,
                    ..Default::default()
                },
            })
        }
    }

    fn text_input(text: &str) -> Event {
        Event::TextInput {
            timestamp: 7,
            window_id: 1,
            text: text.to_owned(),
        }
    }

    fn text_editing(text: &str) -> Event {
        Event::TextEditing {
            timestamp: 7,
            window_id: 1,
            text: text.to_owned(),
            start: 2,
            length: 3,
        }
    }

    #[test]
    fn test_from_ll_gamepad_axis() {
        assert_eq!(
            from_raw_gamepad_axis(sys::gamepad::SDL_GAMEPAD_AXIS_LEFTY.0 as u8),
            Event::GamepadAxisMotion {
                timestamp: 7,
                which: JoystickId::new(1),
                axis: Axis::LeftY,
                value: 42,
            }
        );
    }

    #[test]
    fn test_from_ll_gamepad_axis_unknown() {
        for axis in [sys::gamepad::SDL_GAMEPAD_AXIS_COUNT.0 as u8, u8::MAX] {
            assert_eq!(
                from_raw_gamepad_axis(axis),
                Event::Unknown {
                    timestamp: 7,
                    type_: sys::events::SDL_EVENT_GAMEPAD_AXIS_MOTION.0,
                }
            );
        }
    }

    #[test]
    fn test_from_ll_gamepad_button() {
        let button = sys::gamepad::SDL_GAMEPAD_BUTTON_START.0 as u8;
        assert_eq!(
            from_raw_gamepad_button(sys::events::SDL_EVENT_GAMEPAD_BUTTON_DOWN, button),
            Event::GamepadButtonDown {
                timestamp: 7,
                which: JoystickId::new(1),
                button: Button::Start,
            }
        );
        assert_eq!(
            from_raw_gamepad_button(sys::events::SDL_EVENT_GAMEPAD_BUTTON_UP, button),
            Event::GamepadButtonUp {
                timestamp: 7,
                which: JoystickId::new(1),
                button: Button::Start,
            }
        );
    }

    #[test]
    fn test_from_ll_gamepad_button_down_unknown() {
        assert_eq!(
            from_raw_gamepad_button(sys::events::SDL_EVENT_GAMEPAD_BUTTON_DOWN, u8::MAX),
            Event::Unknown {
                timestamp: 7,
                type_: sys::events::SDL_EVENT_GAMEPAD_BUTTON_DOWN.0,
            }
        );
    }

    #[test]
    fn test_from_ll_gamepad_button_up_unknown() {
        assert_eq!(
            from_raw_gamepad_button(sys::events::SDL_EVENT_GAMEPAD_BUTTON_UP, u8::MAX),
            Event::Unknown {
                timestamp: 7,
                type_: sys::events::SDL_EVENT_GAMEPAD_BUTTON_UP.0,
            }
        );
    }

    #[test]
    fn test_from_ll_text_valid() {
        let text = c"h\u{e9}llo".as_ptr();
        assert_eq!(from_raw_text_input(text), text_input("h\u{e9}llo"));
        assert_eq!(from_raw_text_editing(text), text_editing("h\u{e9}llo"));
    }

    #[test]
    fn test_from_ll_text_input_invalid_utf8() {
        assert_eq!(
            from_raw_text_input(c"a\xffb".as_ptr()),
            text_input("a\u{fffd}b")
        );
    }

    #[test]
    fn test_from_ll_text_editing_invalid_utf8() {
        assert_eq!(
            from_raw_text_editing(c"a\xffb".as_ptr()),
            text_editing("a\u{fffd}b")
        );
    }

    #[test]
    fn test_from_ll_text_input_null() {
        assert_eq!(from_raw_text_input(ptr::null()), text_input(""));
    }

    #[test]
    fn test_from_ll_text_editing_null() {
        assert_eq!(from_raw_text_editing(ptr::null()), text_editing(""));
    }

    #[test]
    fn test_from_ll_drop_null() {
        assert_eq!(
            from_raw_drop(sys::events::SDL_EVENT_DROP_FILE, ptr::null()),
            Event::DropFile {
                timestamp: 7,
                window_id: 1,
                filename: String::new(),
                x: 0.0,
                y: 0.0,
                source: None,
            }
        );
        assert_eq!(
            from_raw_drop(sys::events::SDL_EVENT_DROP_TEXT, ptr::null()),
            Event::DropText {
                timestamp: 7,
                window_id: 1,
                filename: String::new(),
                x: 0.0,
                y: 0.0,
                source: None,
            }
        );
    }

    #[test]
    fn test_from_ll_drop_position_and_source() {
        let raw_event = sys::events::SDL_Event {
            drop: sys::events::SDL_DropEvent {
                r#type: sys::events::SDL_EVENT_DROP_FILE,
                timestamp: 7,
                windowID: sys::video::SDL_WindowID(1),
                x: 12.0,
                y: 34.0,
                source: c"files".as_ptr(),
                data: c"/tmp/a.txt".as_ptr(),
                ..Default::default()
            },
        };
        assert_eq!(
            // SAFETY: The strings are static.
            unsafe { Event::from_ll(raw_event) },
            Event::DropFile {
                timestamp: 7,
                window_id: 1,
                filename: "/tmp/a.txt".to_string(),
                x: 12.0,
                y: 34.0,
                source: Some("files".to_string()),
            }
        );
    }

    fn from_raw_clipboard(mime_types: *mut *const c_char, num_mime_types: i32) -> Event {
        // SAFETY: Callers pass null or an array of `num_mime_types` live C strings.
        unsafe {
            Event::from_ll(sys::events::SDL_Event {
                clipboard: sys::events::SDL_ClipboardEvent {
                    r#type: sys::events::SDL_EVENT_CLIPBOARD_UPDATE,
                    timestamp: 7,
                    owner: true,
                    num_mime_types,
                    mime_types,
                    ..Default::default()
                },
            })
        }
    }

    #[test]
    fn test_from_ll_clipboard() {
        let clipboard_update = |mime_types: &[&str]| Event::ClipboardUpdate {
            timestamp: 7,
            owner: true,
            mime_types: mime_types.iter().map(|s| s.to_string()).collect(),
        };

        let mut raw = [c"text/plain".as_ptr(), c"image/png".as_ptr()];
        assert_eq!(
            from_raw_clipboard(raw.as_mut_ptr(), 2),
            clipboard_update(&["text/plain", "image/png"])
        );
        assert_eq!(
            from_raw_clipboard(raw.as_mut_ptr(), -1),
            clipboard_update(&[])
        );
        assert_eq!(
            from_raw_clipboard(ptr::null_mut(), 0),
            clipboard_update(&[])
        );
    }

    #[test]
    fn test_from_ll_pen() {
        let raw_event = sys::events::SDL_Event {
            pbutton: sys::events::SDL_PenButtonEvent {
                r#type: sys::events::SDL_EVENT_PEN_BUTTON_DOWN,
                timestamp: 7,
                windowID: sys::video::SDL_WindowID(1),
                which: sys::pen::SDL_PenID(2),
                pen_state: sys::pen::SDL_PEN_INPUT_DOWN | sys::pen::SDL_PEN_INPUT_BUTTON_2,
                x: 12.0,
                y: 34.0,
                button: 2,
                down: true,
                device_type: sys::pen::SDL_PEN_DEVICE_TYPE_INDIRECT,
                ..Default::default()
            },
        };
        // SAFETY: The event type matches the initialized pbutton member.
        let event = unsafe { Event::from_ll(raw_event) };
        assert_eq!(
            event,
            Event::PenButtonDown {
                timestamp: 7,
                which: 2,
                window: 1,
                x: 12.0,
                y: 34.0,
                button: 2,
                pen_state: PenInputFlags::DOWN | PenInputFlags::BUTTON_2,
                device_type: PenDeviceType::Indirect,
            }
        );
        assert_eq!(event.get_window_id(), Some(1));
    }

    #[test]
    fn test_from_ll_mouse_wheel_unknown_direction() {
        let raw_event = sys::events::SDL_Event {
            wheel: sys::events::SDL_MouseWheelEvent {
                r#type: sys::events::SDL_EVENT_MOUSE_WHEEL,
                direction: sys::mouse::SDL_MouseWheelDirection(-1),
                ..Default::default()
            },
        };
        // SAFETY: The event type matches the initialized wheel member.
        match unsafe { Event::from_ll(raw_event) } {
            Event::MouseWheel { direction, .. } => {
                assert_eq!(direction, MouseWheelDirection::Unknown(u32::MAX));
            }
            event => panic!("unexpected event: {event:?}"),
        }
    }

    #[test]
    fn test_from_ll_first_and_last() {
        for r#type in [sys::events::SDL_EVENT_FIRST, sys::events::SDL_EVENT_LAST] {
            let raw_event = sys::events::SDL_Event {
                common: sys::events::SDL_CommonEvent {
                    r#type: r#type.0,
                    timestamp: 7,
                    ..Default::default()
                },
            };
            // SAFETY: Only the common header is read for these types.
            assert_eq!(
                unsafe { Event::from_ll(raw_event) },
                Event::Unknown {
                    timestamp: 7,
                    type_: r#type.0,
                }
            );
        }
    }
}
