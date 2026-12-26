//! `six-bundle DIR` writes `DIR/six.app`, but for its executable and its icon,
//! and `DIR/six.iconset`, from which `scripts/dmg.sh` makes the icon.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

use six_bundle::{Contents, crates, iconset, plist, repository, texts, tracked, write};

/// The directories where cargo keeps the sources of packages.
fn registries() -> Result<Vec<PathBuf>, String> {
    let home = env::var_os("CARGO_HOME").map(PathBuf::from);
    let home = home.or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".cargo")));
    let dir = home.ok_or("HOME is not set")?.join("registry/src");
    let found = fs::read_dir(&dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    Ok(found.flatten().map(|entry| entry.path()).collect())
}

/// The notices of Rust's library, which come with the toolchain.
fn rust_notices() -> Result<PathBuf, String> {
    let out = Command::new("rustc").args(["--print", "sysroot"]).output();
    let out = out.map_err(|err| format!("rustc: {err}"))?;
    let root = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    Ok(Path::new(&root).join("share/doc/rust/COPYRIGHT-library.html"))
}

fn licenses(top: &Path, out: &Path) -> Result<(), String> {
    let recorded = top.join("crates/bundle/licenses");
    let found = texts(&crates(top)?, &registries()?, &recorded)?;
    write(&out.join("crates.txt"), found)?;
    for (from, to) in [
        (top.join("LICENSE"), "LICENSE.txt"),
        (top.join("NOTICE"), "NOTICE.txt"),
        (recorded.join("cc65.txt"), "cc65.txt"),
        (top.join("crates/window/fonts/OFL.txt"), "JetBrainsMono.txt"),
        (rust_notices()?, "rust-library.html"),
    ] {
        let body = fs::read(&from).map_err(|err| format!("{}: {err}", from.display()))?;
        write(&out.join(to), body)?;
    }
    Ok(())
}

fn bundle(dir: &Path) -> Result<(), String> {
    let top = repository();
    let contents = dir.join("six.app/Contents");
    let resources = contents.join("Resources");
    licenses(&top, &resources.join("licenses"))?;
    iconset(&dir.join("six.iconset"))?;
    write(
        &contents.join("Info.plist"),
        plist(env!("CARGO_PKG_VERSION")),
    )?;
    let cc65 = env::var_os("SIX_CC65").map(PathBuf::from);
    let parts = Contents {
        examples: (&top.join("examples"), &tracked(&top, "examples")?),
        include: (&top.join("include"), &tracked(&top, "include")?),
        cc65: &cc65.unwrap_or_else(|| top.join("tools/cc65")),
        out: &resources,
    };
    parts.prepare()
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [dir] = &args[..] else {
        eprintln!("usage: six-bundle DIR");
        return ExitCode::FAILURE;
    };
    match bundle(Path::new(dir)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
