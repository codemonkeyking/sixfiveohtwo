//! Programs that open no window.
use std::panic::catch_unwind;
use std::rc::Rc;

use go65_window::run;

/// More than a thread has unless told otherwise. A build that is not optimized
/// has a few copies of it on the stack.
const ROOM: usize = 9 << 18;

#[test]
fn a_program_without_a_window_gives_its_result() {
    let result = run(|_opener| {
        // What it makes stays on its thread, which has room for it.
        let memory = Rc::new([1_u8; ROOM]);
        memory.iter().map(|&b| usize::from(b)).sum::<usize>()
    });
    assert_eq!(result, ROOM);
    assert_eq!(run(drop), ());
}

#[test]
fn a_panic_is_passed_on() {
    let panic = catch_unwind(|| run(|_| -> u8 { panic!("lost") })).unwrap_err();
    assert_eq!(panic.downcast_ref(), Some(&"lost"));
}
