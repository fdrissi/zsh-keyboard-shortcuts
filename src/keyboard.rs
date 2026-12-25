//! Asks macOS which modifiers are down. It answers without any permission, and never says which
//! keys were typed.

use crate::trigger::Input;
use objc2_core_graphics::{CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventType};

pub fn input() -> Input {
    let now = CGEventSourceStateID::CombinedSessionState;
    let flags = CGEventSource::flags_state(now);
    let since = |event| CGEventSource::seconds_since_last_event_type(now, event);
    let other = [
        CGEventType::KeyDown,
        CGEventType::LeftMouseDown,
        CGEventType::RightMouseDown,
        CGEventType::OtherMouseDown,
        CGEventType::ScrollWheel,
    ];
    Input {
        control: flags.contains(CGEventFlags::MaskControl),
        option: flags.contains(CGEventFlags::MaskAlternate),
        shift: flags.contains(CGEventFlags::MaskShift),
        command: flags.contains(CGEventFlags::MaskCommand),
        since_modifier: since(CGEventType::FlagsChanged),
        since_other: other.map(since).into_iter().fold(f64::INFINITY, f64::min),
    }
}
