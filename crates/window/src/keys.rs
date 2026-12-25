use winit::keyboard::{Key, ModifiersState, NamedKey};

/// What a key press asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    /// Bytes for the program.
    Keys(Vec<u8>),
    CtrlC,
    None,
}

/// The byte of a key that prints nothing (ADR 0059 and ADR 0060).
fn named(key: NamedKey) -> Option<u8> {
    Some(match key {
        NamedKey::Enter => 0x0d,
        NamedKey::Escape => 0x1b,
        NamedKey::Backspace | NamedKey::Delete => 0x7f,
        NamedKey::ArrowLeft => 0x08,
        NamedKey::ArrowRight => 0x15,
        NamedKey::ArrowUp => 0x10,
        NamedKey::ArrowDown => 0x0e,
        NamedKey::PageDown => 0x06,
        NamedKey::PageUp => 0x02,
        NamedKey::Insert => 0x0f,
        NamedKey::Home => 0x01,
        NamedKey::End => 0x05,
        NamedKey::Tab => 0x09,
        _ => return None,
    })
}

/// Ctrl with a letter: page forward, page back (ADR 0060), the end of input
/// (ADR 0065), and the start and end of the line (ADR 0145).
fn chord(key: &Key) -> Press {
    let Key::Character(letter) = key else {
        return Press::None;
    };
    match letter.to_ascii_lowercase().as_str() {
        "c" => Press::CtrlC,
        "f" => Press::Keys(vec![0x06]),
        "b" => Press::Keys(vec![0x02]),
        "d" => Press::Keys(vec![0x04]),
        "a" => Press::Keys(vec![0x01]),
        "e" => Press::Keys(vec![0x05]),
        _ => Press::None,
    }
}

/// The printable ASCII of an accent key, whose own character may be another.
fn accent(c: char) -> Option<u8> {
    let c = match c {
        '\u{2dc}' | '\u{303}' => '~',
        '\u{2c6}' | '\u{302}' => '^',
        '\u{300}' => '`',
        '\u{b4}' | '\u{301}' => '\'',
        '\u{a8}' | '\u{308}' => '"',
        c => c,
    };
    u8::try_from(c).ok().filter(u8::is_ascii_graphic)
}

/// Turns key presses into bytes.
#[derive(Default)]
pub struct Keyboard {
    pub modifiers: ModifiersState,
    /// An accent key that waits for a letter. Programs read only ASCII, so all
    /// it can make is the accent itself, with the space bar or typed twice.
    /// macOS leaves this to the input method; that one shows a menu while a
    /// letter is held, and vi needs the letter to repeat.
    accent: Option<u8>,
}

impl Keyboard {
    /// Takes a key with the text it types. Keys with Command are not for the
    /// program.
    pub fn press(&mut self, key: &Key, text: Option<&str>) -> Press {
        // Shift comes before the letter; it is not one.
        if let Key::Named(NamedKey::Shift | NamedKey::Alt | NamedKey::AltGraph) = key {
            return Press::None;
        }
        let waiting = self.accent.take();
        let modifiers = self.modifiers;
        if modifiers == ModifiersState::CONTROL
            && let chord @ (Press::CtrlC | Press::Keys(_)) = chord(key)
        {
            return chord;
        }
        if let Key::Named(key) = key
            && let Some(byte) = named(*key)
        {
            return Press::Keys(vec![byte]);
        }
        // AltGr is Ctrl and Alt on some systems, and types text.
        if modifiers.super_key() || (modifiers.control_key() && !modifiers.alt_key()) {
            return Press::None;
        }
        let bytes: Vec<u8> = match (key, text) {
            (Key::Dead(c), None) => {
                let now = c.and_then(accent);
                if waiting.is_none() || waiting != now {
                    self.accent = now;
                    return Press::None;
                }
                now.into_iter().collect()
            }
            (_, Some(" ")) => vec![waiting.unwrap_or(b' ')],
            (_, text) => {
                let typed = text.unwrap_or_default().bytes();
                typed.filter(|b| matches!(b, b' '..=b'~')).collect()
            }
        };
        if bytes.is_empty() {
            Press::None
        } else {
            Press::Keys(bytes)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: ModifiersState = ModifiersState::empty();

    fn press(key: &Key, text: Option<&str>, modifiers: ModifiersState) -> Press {
        let mut keyboard = Keyboard {
            modifiers,
            ..Keyboard::default()
        };
        keyboard.press(key, text)
    }

    fn keys(b: u8) -> Press {
        Press::Keys(vec![b])
    }

    #[test]
    fn keys_that_print_nothing_have_bytes() {
        for (key, want) in [
            (NamedKey::Enter, 0x0d),
            (NamedKey::Escape, 0x1b),
            (NamedKey::Backspace, 0x7f),
            (NamedKey::Delete, 0x7f),
            (NamedKey::ArrowLeft, 0x08),
            (NamedKey::ArrowRight, 0x15),
            (NamedKey::ArrowUp, 0x10),
            (NamedKey::ArrowDown, 0x0e),
            (NamedKey::PageDown, 0x06),
            (NamedKey::PageUp, 0x02),
            (NamedKey::Insert, 0x0f),
            (NamedKey::Home, 0x01),
            (NamedKey::End, 0x05),
            (NamedKey::Tab, 0x09),
        ] {
            // winit gives some of them a text too.
            assert_eq!(
                press(&Key::Named(key), Some("\r"), NONE),
                keys(want),
                "{key:?}"
            );
        }
        assert_eq!(press(&Key::Named(NamedKey::F1), None, NONE), Press::None);
        assert_eq!(
            press(&Key::Named(NamedKey::Space), Some(" "), NONE),
            keys(b' ')
        );
    }

    #[test]
    fn ctrl_chords() {
        let ctrl = |c: &str| {
            press(
                &Key::Character(c.into()),
                Some("\x06"),
                ModifiersState::CONTROL,
            )
        };
        assert_eq!(ctrl("f"), keys(0x06));
        assert_eq!(ctrl("b"), keys(0x02));
        assert_eq!(ctrl("D"), keys(0x04));
        assert_eq!(ctrl("a"), keys(0x01));
        assert_eq!(ctrl("e"), keys(0x05));
        assert_eq!(ctrl("c"), Press::CtrlC);
        assert_eq!(ctrl("x"), Press::None);
        let more = ModifiersState::CONTROL | ModifiersState::SHIFT;
        assert_eq!(
            press(&Key::Character("C".into()), Some("\x03"), more),
            Press::None
        );
    }

    #[test]
    fn text_is_printable_ascii() {
        let text =
            |text: &str, modifiers| press(&Key::Character(text.into()), Some(text), modifiers);
        assert_eq!(text("a", NONE), keys(b'a'));
        assert_eq!(text("A", ModifiersState::SHIFT), keys(b'A'));
        assert_eq!(text("~", ModifiersState::ALT), keys(b'~'));
        assert_eq!(
            text("@", ModifiersState::ALT | ModifiersState::CONTROL),
            keys(b'@')
        );
        assert_eq!(text("é", NONE), Press::None);
        assert_eq!(text("v", ModifiersState::SUPER), Press::None);
        assert_eq!(text("x", ModifiersState::CONTROL), Press::None);
        assert_eq!(text("ü~\n", NONE), keys(b'~'));
    }

    #[test]
    fn an_accent_key_types_its_accent_with_the_space_bar_or_twice() {
        let mut keyboard = Keyboard::default();
        let dead = |c| (Key::Dead(Some(c)), None);
        let space = || (Key::Named(NamedKey::Space), Some(" "));
        let letter = |c: &'static str| (Key::Character(c.into()), Some(c));
        let shift = || (Key::Named(NamedKey::Shift), None);
        for ((key, text), want) in [
            (dead('^'), Press::None),
            (space(), keys(b'^')),
            (space(), keys(b' ')),
            (dead('\u{2dc}'), Press::None),
            (shift(), Press::None),
            (dead('\u{2dc}'), keys(b'~')),
            (space(), keys(b' ')),
            // An accent is lost before a letter, as the letter's own is.
            (dead('\u{b4}'), Press::None),
            (letter("e"), keys(b'e')),
            (space(), keys(b' ')),
            (dead('`'), Press::None),
            (dead('\u{a8}'), Press::None),
            (space(), keys(b'"')),
            // Linux composes itself.
            (dead('^'), Press::None),
            ((Key::Named(NamedKey::Space), Some("^")), keys(b'^')),
        ] {
            assert_eq!(keyboard.press(&key, text), want, "{key:?}");
        }
    }
}
