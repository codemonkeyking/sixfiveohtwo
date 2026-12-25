use go65_computer::Computer;
use go65_display::{CLEAR_TERMINAL, format_text_page};

use crate::terminal::Output;

/// Shows the page while a full-screen program (vi) runs.
pub trait Screen {
    fn enter(&mut self) {}
    fn paint(&mut self, computer: &Computer);
    fn leave(&mut self) {}
}

/// Paints the text page on a terminal with ANSI escapes.
pub struct AnsiScreen {
    pub out: Output,
}

impl AnsiScreen {
    fn write(&self, text: &str) {
        // Nobody can be told that the output is gone.
        let _ = self.out.borrow_mut().write_all(text.as_bytes());
    }
}

impl Screen for AnsiScreen {
    fn enter(&mut self) {
        self.write(CLEAR_TERMINAL);
    }

    fn paint(&mut self, computer: &Computer) {
        self.write(&format!(
            "\x1b[H{}",
            format_text_page(computer.cpu.bus.text())
        ));
    }

    fn leave(&mut self) {
        self.write(&format!("\x1b[0m{CLEAR_TERMINAL}"));
    }
}
