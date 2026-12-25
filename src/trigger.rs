//! Decides when a sheet is on screen. No macOS calls in here, so every case can be tested.

/// Seconds a modifier is held on its own before its shortcuts appear. A shortcut typed in one go
/// is quicker than this, so it never flashes the sheet.
pub const HOLD: f64 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Control,
    Option,
}

/// What the keyboard and mouse are doing right now.
#[derive(Debug)]
pub struct Input {
    pub control: bool,
    pub option: bool,
    pub shift: bool,
    pub command: bool,
    /// Seconds since a modifier last went down or up.
    pub since_modifier: f64,
    /// Seconds since the last key press, click or scroll.
    pub since_other: f64,
}

impl Input {
    /// The modifier that is down with no other modifier.
    pub fn held(&self) -> Option<Modifier> {
        match (self.control, self.option, self.shift || self.command) {
            (true, false, false) => Some(Modifier::Control),
            (false, true, false) => Some(Modifier::Option),
            _ => None,
        }
    }

    /// The modifier whose shortcuts belong on screen. Pressing a key, clicking or scrolling means
    /// the modifier is in use, so the sheet stays away until it is pressed again.
    pub fn sheet(&self) -> Option<Modifier> {
        let alone = self.since_modifier >= HOLD && self.since_other > self.since_modifier;
        self.held().filter(|_| alone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Control went down half a second ago, and nothing else has happened for a minute.
    fn control() -> Input {
        Input { control: true, option: false, shift: false, command: false, since_modifier: 0.5, since_other: 60.0 }
    }

    #[test]
    fn holding_control_or_option_shows_its_sheet() {
        assert_eq!(control().sheet(), Some(Modifier::Control));
        assert_eq!(Input { control: false, option: true, ..control() }.sheet(), Some(Modifier::Option));
    }

    #[test]
    fn nothing_held_shows_nothing() {
        assert_eq!(Input { control: false, ..control() }.sheet(), None);
    }

    #[test]
    fn appears_only_after_the_hold_time() {
        assert_eq!(Input { since_modifier: HOLD - 0.01, ..control() }.sheet(), None);
        assert_eq!(Input { since_modifier: HOLD, ..control() }.sheet(), Some(Modifier::Control));
    }

    #[test]
    fn using_a_shortcut_keeps_it_away_while_the_modifier_stays_down() {
        // Control down, C pressed 0.1 s later, Control still down long after that.
        assert_eq!(Input { since_modifier: 0.5, since_other: 0.4, ..control() }.sheet(), None);
        assert_eq!(Input { since_modifier: 5.0, since_other: 4.9, ..control() }.sheet(), None);
    }

    #[test]
    fn typing_just_before_the_modifier_does_not_block_it() {
        assert_eq!(Input { since_modifier: 0.5, since_other: 0.6, ..control() }.sheet(), Some(Modifier::Control));
    }

    #[test]
    fn combinations_of_modifiers_show_nothing() {
        assert_eq!(Input { shift: true, ..control() }.sheet(), None);
        assert_eq!(Input { command: true, ..control() }.sheet(), None);
        assert_eq!(Input { option: true, ..control() }.sheet(), None);
        assert_eq!(Input { control: false, shift: true, ..control() }.sheet(), None);
        assert_eq!(Input { control: false, command: true, ..control() }.sheet(), None);
    }
}
