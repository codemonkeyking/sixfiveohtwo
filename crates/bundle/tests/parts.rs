//! The licenses, the icon, Info.plist and the script around them.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

use six_bundle::{Crate, ICONS, crates, iconset, plist, repository, texts};
use six_testroot::Root;

fn krate(name: &str) -> Crate {
    Crate {
        name: name.into(),
        version: "1.0.0".into(),
        license: "MIT".into(),
    }
}

#[test]
fn a_license_is_there_once_with_its_crates() {
    let registry = Root::new(&[
        ("a-1.0.0/LICENSE-MIT", "the text\n"),
        ("a-1.0.0/README.md", "no license"),
        ("b-1.0.0/license.txt", "the text"),
        ("b-1.0.0/COPYING", "another text"),
        ("objc2-1.0.0/README.md", ""),
    ]);
    let recorded = Root::new(&[("objc2.txt", "recorded text")]);
    let found = texts(
        &[krate("a"), krate("b"), krate("objc2")],
        &[PathBuf::from("/no/registry"), registry.path().into()],
        recorded.path(),
    );
    let found = found.unwrap();
    assert_eq!(found.matches("the text").count(), 1, "{found}");
    assert!(found.contains("a 1.0.0 (MIT)\nb 1.0.0 (MIT)\n"), "{found}");
    for text in ["another text", "recorded text", "objc2 1.0.0"] {
        assert!(found.contains(text), "{text}");
    }
    assert!(!found.contains("no license"));
}

#[test]
fn a_crate_without_a_license_is_named() {
    let registry = Root::new(&[("x-1.0.0/README.md", "")]);
    let none = Root::empty();
    let find = |name| texts(&[krate(name)], &[registry.path().into()], none.path());
    assert_eq!(find("x").unwrap_err(), "no license text for x 1.0.0 (MIT)");
    let err = find("y").unwrap_err();
    assert!(err.contains("y-1.0.0 is not in cargo's registry"), "{err}");
}

#[test]
fn the_program_s_crates_are_known() {
    let crates = crates(&repository()).unwrap();
    let has = |name: &str| crates.iter().any(|krate| krate.name == name);
    assert!(has("winit") && has("objc2-app-kit") && has("cpal"));
    // Not our own, and not those of Linux.
    assert!(!has("six-window") && !has("alsa"), "{crates:?}");
    assert!(crates.iter().all(|krate| !krate.license.is_empty()));
}

#[test]
fn the_iconset_has_the_sizes_of_macos() {
    let dir = Root::empty();
    iconset(dir.path()).unwrap();
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), ICONS.len());
    for (name, size) in ICONS {
        let file = fs::read(dir.join(name)).unwrap();
        assert_eq!(file[..8], *b"\x89PNG\r\n\x1a\n", "{name}");
        // The width and the height are the first of its header.
        let size = (size as u32).to_be_bytes();
        assert_eq!((&file[16..20], &file[20..24]), (&size[..], &size[..]));
    }
}

#[test]
fn info_plist_names_the_version_and_the_folder() {
    let text = plist("1.2.3");
    for (key, value) in [
        ("CFBundleShortVersionString", "1.2.3"),
        ("CFBundleExecutable", "six"),
        ("LSMinimumSystemVersion", "11.0"),
    ] {
        let entry = format!("<key>{key}</key>\n\t<string>{value}</string>");
        assert!(text.contains(&entry), "{key}");
    }
    assert!(text.contains("NSDocumentsFolderUsageDescription"));
}

/// Runs scripts/dmg.sh on a system that calls itself this.
fn script(system: &str, vars: &[(&str, &str)]) -> Output {
    let fake = Root::new(&[("uname", format!("#!/bin/sh\necho {system}\n"))]);
    let mode = fs::Permissions::from_mode(0o755);
    fs::set_permissions(fake.join("uname"), mode).unwrap();
    let path = std::env::var("PATH").unwrap();
    let mut command = Command::new("bash");
    command.arg(repository().join("scripts/dmg.sh"));
    command.env("PATH", format!("{}:{path}", fake.path().display()));
    command
        .env_remove("SIX_SIGN_ID")
        .env_remove("SIX_NOTARY_PROFILE");
    command.envs(vars.iter().copied()).output().unwrap()
}

#[test]
fn the_script_refuses_what_cannot_work() {
    for (system, vars, want) in [
        ("Linux x86_64", &[][..], "needs macOS on Apple silicon"),
        ("Darwin x86_64", &[], "needs macOS on Apple silicon"),
        (
            "Darwin arm64",
            &[("SIX_NOTARY_PROFILE", "p")],
            "needs a Developer ID in SIX_SIGN_ID",
        ),
        (
            "Darwin arm64",
            &[("SIX_NOTARY_PROFILE", "p"), ("SIX_SIGN_ID", "-")],
            "needs a Developer ID in SIX_SIGN_ID",
        ),
    ] {
        let out = script(system, vars);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success() && err.contains(want),
            "{system}: {err}"
        );
        assert!(out.stdout.is_empty(), "it had begun");
    }
}
