//! Runs the program beside its window. A window system wants the main thread,
//! so the program gets another one, and has all to itself what cannot move
//! between threads.

use std::num::NonZeroU32;
use std::panic::resume_unwind;
use std::rc::Rc;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, OnceLock};
use std::thread::{Builder, JoinHandle, Result as Joined};

use six_computer::pad::MOUSE_KEY;
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Icon, Window, WindowId};

use crate::keys::{Keyboard, Press};
use crate::{Canvas, Screen, hands, place};

/// The size in points: a bitmap whose pixels are doubled. The text page is 16
/// points lower.
const SIZE: LogicalSize<u32> = LogicalSize::new(640, 400);

/// The side of the window's icon in pixels.
const ICON: u32 = 128;

/// What the main thread has unless told otherwise. Tests have less.
const STACK: usize = 8 << 20;

type Reply = Sender<Option<Arc<Screen>>>;

/// Opens the window of a program.
pub struct Opener(Sender<Reply>);

impl Opener {
    /// Opens the window and waits until it is there. Without a display there is
    /// none.
    pub fn open(self) -> Option<Arc<Screen>> {
        let (reply, screen) = channel();
        self.0.send(reply).ok()?;
        screen.recv().ok().flatten()
    }
}

/// Closes the window when the program ends, in whatever way.
#[derive(Clone, Default)]
struct Opened(Arc<OnceLock<Arc<Screen>>>);

impl Drop for Opened {
    fn drop(&mut self) {
        if let Some(screen) = self.0.get() {
            screen.close();
        }
    }
}

/// Runs a program that may open a window, and gives its result. It must be
/// called on the main thread. When the window is closed, or the application
/// quits, the program has time to end.
pub fn run<T: Send + 'static>(program: impl FnOnce(Opener) -> T + Send + 'static) -> T {
    let (asks, asked) = channel();
    let opened = Opened::default();
    let closes = opened.clone();
    let thread = Builder::new().stack_size(STACK).spawn(move || {
        let _closes = closes;
        program(Opener(asks))
    });
    let mut thread = Some(thread.expect("a thread for the program"));
    let mut result = None;
    // An opener that is gone will not ask.
    if let Ok(reply) = asked.recv() {
        // Without a window the program goes on in the terminal.
        match EventLoop::<()>::with_user_event().build() {
            Err(_) => {
                let _ = reply.send(None);
            }
            Ok(events) => {
                let wake = events.create_proxy();
                // The loop may be gone when the program paints for the last time.
                let screen = Screen::new(move || {
                    let _ = wake.send_event(());
                });
                let mut app = App {
                    screen,
                    opened,
                    reply: Some(reply),
                    view: None,
                    keyboard: Keyboard::default(),
                    thread: thread.take(),
                    result: None,
                };
                // If the loop fails, the program ends like one whose window
                // was closed.
                let _ = events.run_app(&mut app);
                app.wait();
                result = app.result.take();
            }
        }
    }
    let result = result.or_else(|| thread.map(JoinHandle::join));
    match result.expect("the program was waited for") {
        Ok(result) => result,
        Err(panic) => resume_unwind(panic),
    }
}

/// The icon for the title bar and the task bar. Only X11 and Windows show it.
fn window_icon() -> Option<Icon> {
    Icon::from_rgba(crate::icon(ICON as usize, 0.0), ICON, ICON).ok()
}

/// The window and what draws into it.
struct View {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    canvas: Canvas,
}

impl View {
    fn open(events: &ActiveEventLoop) -> Result<Self, String> {
        let attributes = Window::default_attributes()
            .with_title(crate::TITLE)
            .with_inner_size(SIZE)
            .with_window_icon(window_icon());
        let window = events.create_window(attributes);
        let window = Rc::new(window.map_err(|err| err.to_string())?);
        let context = Context::new(window.clone()).map_err(|err| err.to_string())?;
        let surface = Surface::new(&context, window.clone()).map_err(|err| err.to_string())?;
        Ok(View {
            window,
            surface,
            canvas: Canvas::new()?,
        })
    }

    fn draw(&mut self, screen: &Screen) -> Result<(), softbuffer::SoftBufferError> {
        let size = self.window.inner_size();
        let sides = (NonZeroU32::new(size.width), NonZeroU32::new(size.height));
        // A window can be so small that it has no pixels.
        let (Some(width), Some(height)) = sides else {
            return Ok(());
        };
        self.surface.resize(width, height)?;
        let mut pixels = self.surface.buffer_mut()?;
        let picture = screen.picture();
        let canvas = &mut self.canvas;
        canvas.draw(picture.as_deref(), size.width as usize, &mut pixels);
        self.window.pre_present_notify();
        pixels.present()
    }
}

struct App<T> {
    screen: Arc<Screen>,
    opened: Opened,
    /// The program waits for this answer.
    reply: Option<Reply>,
    view: Option<View>,
    keyboard: Keyboard,
    thread: Option<JoinHandle<T>>,
    result: Option<Joined<T>>,
}

impl<T> App<T> {
    fn answer(&mut self, screen: Option<Arc<Screen>>) {
        if let Some(reply) = self.reply.take() {
            // The program waits, so it is there.
            let _ = reply.send(screen);
        }
    }

    fn point(&self, at: PhysicalPosition<f64>) {
        let at = self.view.as_ref().and_then(|view| {
            let size = view.window.inner_size();
            let size = (size.width as usize, size.height as usize);
            place(&*self.screen.picture()?, size, (at.x, at.y))
        });
        self.screen.pad().point(at);
    }

    /// Wakes a program that waits for a key and wants to know of the mouse.
    fn type_mouse(&self, typed: bool) {
        if typed && !self.screen.press(MOUSE_KEY) {
            self.screen.pad().not_typed();
        }
    }

    /// Closes the screen and waits for the program.
    fn wait(&mut self) {
        self.screen.close();
        self.answer(None);
        if let Some(thread) = self.thread.take() {
            self.result = Some(thread.join());
        }
    }
}

impl<T> ApplicationHandler for App<T> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        #[cfg(target_os = "macos")]
        crate::dock::show_icon();
        match View::open(events) {
            Ok(view) => {
                self.view = Some(view);
                let _ = self.opened.0.set(self.screen.clone());
                #[cfg(target_os = "macos")]
                crate::gamepad::listen(self.screen.clone());
                self.answer(Some(self.screen.clone()));
            }
            Err(_) => {
                self.answer(None);
                events.exit();
            }
        }
    }

    /// The screen has something new.
    fn user_event(&mut self, events: &ActiveEventLoop, (): ()) {
        let Some(view) = &self.view else { return };
        if self.screen.closed() {
            view.window.set_visible(false);
            events.exit();
            return;
        }
        let title = self.screen.title();
        if view.window.title() != title {
            view.window.set_title(&title);
        }
        view.window.request_redraw();
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let typed = match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => return self.screen.close(),
            WindowEvent::RedrawRequested => {
                if let Some(view) = &mut self.view {
                    // The next picture may be drawn again.
                    let _ = view.draw(&self.screen);
                }
                return;
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.keyboard.modifiers = modifiers.state();
                return;
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                if !hands::key(&self.screen.pad(), &event.logical_key, event.state) {
                    return;
                }
                self.keyboard
                    .press(&event.logical_key, event.text.as_deref())
            }
            WindowEvent::CursorMoved { position, .. } => return self.point(position),
            WindowEvent::CursorLeft { .. } => return self.screen.pad().point(None),
            WindowEvent::MouseInput { state, button, .. } => {
                let typed = hands::button(&self.screen.pad(), button, state);
                return self.type_mouse(typed);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let height = self
                    .view
                    .as_ref()
                    .map(|view| view.window.inner_size().height);
                let row = f64::from(height.unwrap_or_default()) / 24.0;
                let typed = hands::wheel(&self.screen.pad(), delta, row);
                return self.type_mouse(typed);
            }
            // Nobody tells of what is released from now on.
            WindowEvent::Focused(false) => return self.screen.pad().release(),
            _ => return,
        };
        match typed {
            Press::Keys(keys) => {
                // A key too many is lost, as in a full type-ahead buffer.
                keys.into_iter().all(|key| self.screen.press(key));
            }
            Press::CtrlC => self.screen.ctrl_c(),
            Press::None => {}
        }
    }

    /// The application ends, on macOS perhaps with the process, so the program
    /// has to end first.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::window_icon;

    #[test]
    fn the_window_system_takes_the_icon() {
        assert!(window_icon().is_some());
    }
}
