use go65_computer::Computer;
use go65_display::{Device, Screen, Sink};
use go65_monitor::{self as monitor, Output};

use crate::screenshot::MODE;

/// The screen as it changes: in the window, or as text on the terminal.
pub struct Live {
    device: Device,
    out: Output,
    /// The number of the picture that was painted last (`Devices::picture`).
    painted: u64,
}

impl Live {
    /// Without a sink it paints on the terminal.
    pub fn new(computer: &Computer, sink: Option<Box<dyn Sink>>, out: Output) -> Self {
        let mut device = Device::default();
        device.sink = sink;
        Live {
            device,
            out,
            painted: computer.cpu.bus.picture(),
        }
    }

    pub fn flush(&mut self, computer: &Computer) {
        let bus = &computer.cpu.bus;
        if self.painted != bus.picture() {
            self.painted = bus.picture();
            self.device.mark_dirty();
        }
        let screen = Screen {
            mode: computer.cpu.core.memory[MODE],
            text: bus.text(),
            shown: Some(bus.shown()),
            other: Some(bus.other()),
        };
        // Nobody can be told that the output is gone.
        let _ = self.device.flush(&screen, &mut *self.out.borrow_mut());
    }
}

/// In a window every wait for a key shows the screen.
impl monitor::Screen for Live {
    fn paint(&mut self, computer: &Computer) {
        self.flush(computer);
    }
}
