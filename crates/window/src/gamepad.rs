//! Gamepads as the joystick (ADR 0188), on macOS. The library reads them on a
//! thread of its own, and another one here waits for what it tells.

use std::sync::Arc;
use std::thread::Builder;
use std::time::Duration;

use gilrs::{Axis, Button, EventType, Gilrs};
use six_computer::pad::*;

use crate::Screen;

/// How far a stick has to lean, of 1. Less is a thumb that rests on it.
const LEANS: f32 = 0.5;
/// How often the thread looks whether the window is still there.
const LOOKS: Duration = Duration::from_millis(500);

/// What a gamepad holds.
#[derive(Default)]
struct Held {
    /// Right and up are more than 0.
    stick: (f32, f32),
    cross: u8,
    /// A bit for each button that fires.
    fire: u8,
}

/// The bit of a direction button, or else of a button that fires.
fn button(button: Button) -> Option<Result<u8, u8>> {
    Some(match button {
        Button::DPadUp => Ok(JOY_UP),
        Button::DPadDown => Ok(JOY_DOWN),
        Button::DPadLeft => Ok(JOY_LEFT),
        Button::DPadRight => Ok(JOY_RIGHT),
        Button::South => Err(1),
        Button::East => Err(2),
        Button::West => Err(4),
        Button::North => Err(8),
        _ => return None,
    })
}

fn set(held: &mut u8, bit: u8, on: bool) {
    *held = if on { *held | bit } else { *held & !bit };
}

impl Held {
    fn take(&mut self, event: &EventType) {
        let on = matches!(event, EventType::ButtonPressed(..));
        match *event {
            EventType::ButtonPressed(which, _) | EventType::ButtonReleased(which, _) => {
                match button(which) {
                    Some(Ok(bit)) => set(&mut self.cross, bit, on),
                    Some(Err(bit)) => set(&mut self.fire, bit, on),
                    None => {}
                }
            }
            EventType::AxisChanged(Axis::LeftStickX, at, _) => self.stick.0 = at,
            EventType::AxisChanged(Axis::LeftStickY, at, _) => self.stick.1 = at,
            // Nobody tells of its releases.
            EventType::Disconnected => *self = Held::default(),
            _ => {}
        }
    }

    /// The bits of `JOY_STK`.
    fn bits(&self) -> u8 {
        let (x, y) = self.stick;
        let mut bits = self.cross;
        for (on, bit) in [
            (x < -LEANS, JOY_LEFT),
            (x > LEANS, JOY_RIGHT),
            (y < -LEANS, JOY_DOWN),
            (y > LEANS, JOY_UP),
            (self.fire != 0, JOY_FIRE),
        ] {
            if on {
                bits |= bit;
            }
        }
        bits
    }
}

/// Works the stick of the screen's machine with any gamepad, until the screen
/// is closed. Without the library there are only the keys.
pub fn listen(screen: Arc<Screen>) {
    let work = move || {
        let Ok(mut pads) = Gilrs::new() else { return };
        let mut held = Held::default();
        while !screen.closed() {
            if let Some(event) = pads.next_event_blocking(Some(LOOKS)) {
                held.take(&event.event);
                screen.pad().hold(held.bits());
            }
        }
    };
    // Without the thread, too.
    let _ = Builder::new().name("gamepad".into()).spawn(work);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_leans_and_the_cross_points() {
        let mut held = Held::default();
        for (stick, bits) in [
            ((0.0, 0.0), 0),
            ((0.4, -0.4), 0),
            ((0.9, 0.0), JOY_RIGHT),
            ((-0.7, 0.7), JOY_LEFT | JOY_UP),
            ((0.0, -1.0), JOY_DOWN),
        ] {
            held.stick = stick;
            assert_eq!(held.bits(), bits, "{stick:?}");
        }
        held.stick = (0.9, 0.0);
        held.cross = JOY_UP;
        assert_eq!(held.bits(), JOY_UP | JOY_RIGHT);
        held.take(&EventType::Disconnected);
        assert_eq!(held.bits(), 0);
    }

    #[test]
    fn four_buttons_fire_and_the_others_do_nothing() {
        for which in [Button::South, Button::East, Button::West, Button::North] {
            assert!(matches!(button(which), Some(Err(_))), "{which:?}");
        }
        assert_eq!(button(Button::DPadLeft), Some(Ok(JOY_LEFT)));
        assert_eq!(button(Button::Start), None);
        // One is let go while another one is held.
        let mut held = Held::default();
        set(&mut held.fire, 1, true);
        set(&mut held.fire, 2, true);
        set(&mut held.fire, 1, false);
        assert_eq!(held.bits(), JOY_FIRE);
        set(&mut held.fire, 2, false);
        assert_eq!(held.bits(), 0);
    }
}
