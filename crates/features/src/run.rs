//! Plays scenarios, each on a machine of its own.

use std::any::Any;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use go65_testroot::repository;

use crate::gherkin::{Scenario, parse};
use crate::steps::take;
use crate::world::World;

/// Every scenario with the name of its file, in order.
pub fn scenarios() -> Result<Vec<(String, Scenario)>, String> {
    let dir = repository().join("features");
    let entries = fs::read_dir(&dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    let mut names: Vec<_> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".feature"))
        .collect();
    names.sort();
    let mut all = Vec::new();
    for name in names {
        let fail = |err: &dyn std::fmt::Display| format!("{name}: {err}");
        let source = fs::read_to_string(dir.join(&name)).map_err(|err| fail(&err))?;
        let scenarios = parse(&source).map_err(|err| fail(&err))?;
        all.extend(scenarios.into_iter().map(|s| (name.clone(), s)));
    }
    Ok(all)
}

/// Does the work for each item, with a thread for each core. The results have
/// the order of the items.
pub fn on_all_cores<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = thread::available_parallelism().map_or(1, |n| n.get());
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some((at, item)) = {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    items.get(at).map(|item| (at, item))
                } {
                    let result = work(item);
                    results.lock().unwrap().push((at, result));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(at, _)| *at);
    results.into_iter().map(|(_, result)| result).collect()
}

fn message(panic: &(dyn Any + Send)) -> &str {
    let text = panic.downcast_ref::<String>().map(String::as_str);
    text.or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or("it panicked")
}

/// Plays a scenario, and says which step failed and why.
pub fn play(file: &str, scenario: &Scenario) -> Option<String> {
    let mut world = World::default();
    scenario.steps.iter().find_map(|step| {
        let taken = catch_unwind(AssertUnwindSafe(|| take(&mut world, step)));
        let why = taken.err()?;
        let (line, name) = (step.line, &scenario.name);
        let (text, why) = (&step.text, message(&*why));
        Some(format!("{file}:{line}: {name}: {text}\n    {why}"))
    })
}
