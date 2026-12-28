//! The license texts of the crates in the program.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::read;

/// A package from the registry, as cargo names it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Crate {
    pub name: String,
    pub version: String,
    pub license: String,
}

/// The crates whose packages have no text. Theirs are in `licenses/`, from
/// their repositories (NOTICE).
const RECORDED: [(&str, &[&str]); 4] = [
    ("dasp_sample.txt", &["dasp_sample"]),
    ("dispatch.txt", &["dispatch"]),
    ("gilrs.txt", &["gilrs", "gilrs-core"]),
    (
        "objc2.txt",
        &[
            "block2",
            "dispatch2",
            "objc-sys",
            "objc2",
            "objc2-app-kit",
            "objc2-audio-toolbox",
            "objc2-core-audio",
            "objc2-core-audio-types",
            "objc2-core-foundation",
            "objc2-core-graphics",
            "objc2-encode",
            "objc2-foundation",
            "objc2-io-kit",
            "objc2-quartz-core",
        ],
    ),
];

/// What cargo tree prints for each package: `name v1.2.3|MIT`. Our own have a
/// path after the version.
fn parse(tree: &str) -> Vec<Crate> {
    let package = |line: &str| {
        let (package, license) = line.split_once('|')?;
        let license = license.trim_end_matches(" (*)");
        let package = package.trim_end_matches(" (proc-macro)");
        let (name, version) = package.split_once(" v")?;
        (!version.contains(' ')).then(|| Crate {
            name: name.into(),
            version: version.into(),
            license: license.into(),
        })
    };
    let mut crates: Vec<_> = tree.lines().filter_map(package).collect();
    crates.sort();
    crates.dedup();
    crates
}

/// The crates that are in `six` for macOS.
pub fn crates(repository: &Path) -> Result<Vec<Crate>, String> {
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()));
    cargo.current_dir(repository);
    cargo.args(["tree", "--locked", "--package", "six", "--edges", "normal"]);
    cargo.args(["--target", "aarch64-apple-darwin", "--prefix", "none"]);
    let out = cargo.args(["--format", "{p}|{l}"]).output();
    let out = out.map_err(|err| format!("cargo: {err}"))?;
    if !out.status.success() {
        return Err(format!("cargo: {}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(parse(&String::from_utf8_lossy(&out.stdout)))
}

/// Reports whether a file of a package is a license or belongs to one.
fn is_license(name: &str) -> bool {
    let name = name.to_lowercase();
    let starts = [
        "license",
        "licence",
        "copying",
        "unlicense",
        "notice",
        "copyright",
    ];
    starts.iter().any(|start| name.starts_with(start))
}

/// The license files in the package's directory, below one of the registries.
fn packaged(krate: &Crate, registries: &[PathBuf]) -> Result<Vec<String>, String> {
    let package = format!("{}-{}", krate.name, krate.version);
    let mut dirs = registries.iter().map(|registry| registry.join(&package));
    let Some(dir) = dirs.find(|dir| dir.is_dir()) else {
        return Err(format!("{package} is not in cargo's registry"));
    };
    let files = fs::read_dir(&dir).map_err(|err| format!("{package}: {err}"))?;
    let mut paths: Vec<_> = files.flatten().map(|file| file.path()).collect();
    paths.retain(|path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        path.is_file() && is_license(&name)
    });
    paths.sort();
    let text = |path: &PathBuf| Ok(String::from_utf8_lossy(&read(path)?).into_owned());
    paths.iter().map(text).collect()
}

/// One text of all licenses, each once with the crates it is for. A crate
/// without one in its package or in `recorded` is an error.
pub fn texts(crates: &[Crate], registries: &[PathBuf], recorded: &Path) -> Result<String, String> {
    let mut users: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for krate in crates {
        let mut found = packaged(krate, registries)?;
        if found.is_empty() {
            let known = RECORDED
                .iter()
                .find(|(_, names)| names.contains(&&*krate.name));
            let (file, _) = known.ok_or_else(|| {
                let Crate {
                    name,
                    version,
                    license,
                } = krate;
                format!("no license text for {name} {version} ({license})")
            })?;
            found = vec![String::from_utf8_lossy(&read(&recorded.join(file))?).into_owned()];
        }
        for text in found {
            let name = format!("{} {} ({})", krate.name, krate.version, krate.license);
            users.entry(text.trim().to_owned()).or_default().push(name);
        }
    }
    let line = "=".repeat(72);
    let section = |(text, names): (&String, &Vec<String>)| {
        format!("{line}\n{}\n{line}\n\n{text}\n\n", names.join("\n"))
    };
    Ok(users.iter().map(section).collect())
}
