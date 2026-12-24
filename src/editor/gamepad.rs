//! Gamepads: the stick or the cross walks, A does what Z does, B what X does (menu, back),
//! X is C and Y is V, the shoulder buttons are F.

use crate::game::{Hand, Input};
use gilrs::{Axis, Button, Gilrs};

pub struct Pads(Option<Gilrs>, Hand);

/// What each button does, for the help: (on the gamepad, on the keyboard, what it does).
pub const BUTTONS: [(&str, &str, &str); 7] = [
    ("Stick or cross", "Arrow keys", "walk"),
    ("A (PlayStation: ✖)", "Z", "talk, use, hit"),
    ("B (PlayStation: ○) or Start", "X", "menu, back, run"),
    ("X (PlayStation: □)", "C", "jump"),
    ("Y (PlayStation: △)", "V", "use the item again"),
    ("Shoulder buttons", "F", "your own move"),
    ("Finger on the picture", "Mouse", "tap the buttons of a menu"),
];

impl Default for Pads {
    fn default() -> Self {
        Pads(Gilrs::new().ok(), Hand::Keys)
    }
}

impl Pads {
    /// Add what is pressed on any gamepad.
    pub fn read(&mut self, i: &mut Input) {
        let Some(g) = &mut self.0 else { return };
        while g.next_event().is_some() {}
        let keys = *i;
        for (_, p) in g.gamepads().filter(|(_, p)| p.is_connected()) {
            let (x, y) = (p.value(Axis::LeftStickX), p.value(Axis::LeftStickY));
            let on = |b: Button| p.is_pressed(b);
            i.up |= y > 0.4 || on(Button::DPadUp);
            i.down |= y < -0.4 || on(Button::DPadDown);
            i.left |= x < -0.4 || on(Button::DPadLeft);
            i.right |= x > 0.4 || on(Button::DPadRight);
            i.a |= on(Button::South);
            i.b |= on(Button::East) || on(Button::Start) || on(Button::Select);
            i.c |= on(Button::West);
            i.v |= on(Button::North);
            i.f |= on(Button::LeftTrigger) || on(Button::RightTrigger) || on(Button::LeftTrigger2) || on(Button::RightTrigger2);
        }
        // the one used last gives the names of the buttons in texts
        let any = |i: &Input| i.up || i.down || i.left || i.right || i.a || i.b || i.c || i.v || i.f || i.start;
        if any(&keys) {
            self.1 = Hand::Keys;
        } else if any(i) {
            self.1 = Hand::Pad;
        }
        i.hand = self.1;
    }

    /// The names of the gamepads that are plugged in.
    pub fn names(&self) -> Vec<String> {
        self.0.iter().flat_map(|g| g.gamepads()).filter(|(_, p)| p.is_connected()).map(|(_, p)| p.name().to_string()).collect()
    }
}
