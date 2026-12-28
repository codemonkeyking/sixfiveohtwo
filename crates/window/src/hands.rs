//! What the operator holds: the keys that are the joystick, and the mouse
//! (ADR 0157).

use six_computer::pad::*;
use winit::event::{ElementState, MouseButton, MouseScrollDelta};
use winit::keyboard::{Key, NamedKey};

fn stick(key: &Key) -> Option<u8> {
    let Key::Named(key) = key else { return None };
    Some(match key {
        NamedKey::ArrowUp => JOY_UP,
        NamedKey::ArrowDown => JOY_DOWN,
        NamedKey::ArrowLeft => JOY_LEFT,
        NamedKey::ArrowRight => JOY_RIGHT,
        NamedKey::Space => JOY_FIRE,
        _ => return None,
    })
}

/// Works the stick with a key, and reports whether the key is to be typed too.
pub fn key(pad: &Pad, key: &Key, state: ElementState) -> bool {
    let pressed = state == ElementState::Pressed;
    let Some(bits) = stick(key) else {
        return pressed;
    };
    if pressed {
        pad.press_stick(bits);
    } else {
        pad.release_stick(bits);
    }
    pressed && !pad.only()
}

/// Presses or releases a button, and reports whether `MOUSE_KEY` is to be typed.
pub fn button(pad: &Pad, button: MouseButton, state: ElementState) -> bool {
    let bits = match button {
        MouseButton::Left => MOU_LEFT,
        MouseButton::Right => MOU_RIGHT,
        MouseButton::Middle => MOU_MIDDLE,
        _ => return false,
    };
    match state {
        ElementState::Pressed => pad.press_button(bits),
        ElementState::Released => {
            pad.release_button(bits);
            false
        }
    }
}

/// Turns the wheel, and reports the same. A trackpad tells pixels, of which a
/// text row on the screen has `row`. Up is more than 0 there, and less here.
pub fn wheel(pad: &Pad, delta: MouseScrollDelta, row: f64) -> bool {
    pad.turn(match delta {
        MouseScrollDelta::LineDelta(_, rows) => -f64::from(rows),
        MouseScrollDelta::PixelDelta(at) => -at.y / row.max(1.0),
    })
}

#[cfg(test)]
mod tests {
    use ElementState::{Pressed, Released};
    use six_computer::Computer;

    use super::*;

    #[test]
    fn arrows_and_the_space_bar_are_the_stick() {
        let mut m = Computer::new();
        let pad = m.cpu.bus.pad();
        for (named, bits) in [
            (NamedKey::ArrowUp, JOY_UP),
            (NamedKey::ArrowDown, JOY_DOWN),
            (NamedKey::ArrowLeft, JOY_LEFT),
            (NamedKey::ArrowRight, JOY_RIGHT),
            (NamedKey::Space, JOY_FIRE),
        ] {
            let named = Key::Named(named);
            assert!(key(&pad, &named, Pressed), "{named:?} is typed too");
            assert_eq!((m.load(JOY_STK), m.load(JOY_HIT)), (bits, bits));
            m.store(JOY_HIT, 0);
            // The system repeats a held key.
            assert!(key(&pad, &named, Pressed));
            assert_eq!((m.load(JOY_STK), m.load(JOY_HIT)), (bits, 0));
            assert!(!key(&pad, &named, Released));
            assert_eq!(m.load(JOY_STK), 0);
        }
        for other in [Key::Named(NamedKey::Enter), Key::Character("a".into())] {
            assert!(key(&pad, &other, Pressed) && !key(&pad, &other, Released));
        }
        assert_eq!((m.load(JOY_STK), m.load(JOY_HIT)), (0, 0));
    }

    #[test]
    fn a_program_can_have_the_stick_alone() {
        let mut m = Computer::new();
        let pad = m.cpu.bus.pad();
        m.store(JOY_CTL, JOY_ONLY);
        assert!(!key(&pad, &Key::Named(NamedKey::ArrowUp), Pressed));
        assert_eq!(m.load(JOY_STK), JOY_UP);
        assert!(key(&pad, &Key::Character("q".into()), Pressed));
        m.cpu.bus.reset_pad();
        assert!(key(&pad, &Key::Named(NamedKey::ArrowUp), Pressed));
    }

    #[test]
    fn the_wheel_and_a_trackpad_turn_rows() {
        use winit::dpi::PhysicalPosition;
        let mut m = Computer::new();
        let pad = m.cpu.bus.pad();
        pad.point(Some((0.5, 0.5)));
        m.store(MOU_CTL, MOU_TYPED);
        assert!(wheel(&pad, MouseScrollDelta::LineDelta(5.0, -3.0), 20.0));
        assert_eq!(m.load(MOU_WHL), 3);
        m.store(MOU_WHL, 0);
        let pixels = |y| MouseScrollDelta::PixelDelta(PhysicalPosition::new(9.0, y));
        assert!(!wheel(&pad, pixels(10.0), 20.0));
        assert!(wheel(&pad, pixels(30.0), 20.0));
        assert_eq!(m.load(MOU_WHL), 0xfe);
    }

    #[test]
    fn the_mouse_has_three_buttons() {
        let mut m = Computer::new();
        let pad = m.cpu.bus.pad();
        pad.point(Some((0.5, 0.5)));
        for (which, bits) in [
            (MouseButton::Left, MOU_LEFT),
            (MouseButton::Right, MOU_RIGHT),
            (MouseButton::Middle, MOU_MIDDLE),
            (MouseButton::Back, 0),
        ] {
            button(&pad, which, Pressed);
            assert_eq!(m.load(MOU_BTN), MOU_ON | bits);
            button(&pad, which, Released);
            assert_eq!(m.load(MOU_BTN), MOU_ON);
        }
    }
}
