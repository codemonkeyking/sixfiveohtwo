//! Compiling, the cache, and what a source may include.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use six_cc::Compiler;
use six_testroot::{Root, install_compiler, install_shell, repository};

/// A root with the compiler, its library, the shell and some files.
fn root(files: &[(&str, &str)]) -> Root {
    let root = Root::new(files);
    install_shell(&root);
    install_compiler(&root);
    root
}

fn compiler(root: &Root, cache: Option<&Root>) -> Compiler {
    Compiler {
        root: root.path().to_owned(),
        include: None,
        cache: cache.map(|cache| cache.path().to_owned()),
    }
}

fn compile(root: &Root, name: &str) -> Result<Vec<u8>, String> {
    compiler(root, None).compile(&root.join(name))
}

const MAIN: &str = "int main(void) { return 0; }\n";

/// Reports whether this is an image that loads at $0A00.
fn is_image(image: &Result<Vec<u8>, String>) -> bool {
    matches!(image.as_deref(), Ok([0x00, 0x0a, _, ..]))
}

#[test]
fn a_source_with_includes_compiles_and_leaves_no_files() {
    let root = root(&[
        (
            "a dir/it's.c",
            "#include \"../inc/val.h\"\n#include <stdio.h>\nint main(void) { return VAL; }\n",
        ),
        ("inc/val.h", "#include \"more.h\"\n#define VAL MORE\n"),
        ("inc/more.h", "#define MORE 7\n"),
    ]);
    let image = compile(&root, "a dir/it's.c");
    assert!(is_image(&image), "{image:?}");
    for (dir, files) in [("a dir", 1), ("inc", 2), ("", 4)] {
        assert_eq!(
            fs::read_dir(root.join(dir)).unwrap().count(),
            files,
            "{dir}"
        );
    }
}

#[test]
fn errors_name_the_source_as_its_user_does() {
    let root = root(&[
        ("dir/bad.c", "int main(void) {\n  return +;\n}\n"),
        (
            "none.c",
            "#include \"nope.h\"\nint main(void) { return 0; }\n",
        ),
        (
            "up.c",
            "#include \"../../up.h\"\nint main(void) { return 0; }\n",
        ),
        ("long.c", &"x".repeat(300)),
    ]);
    for (name, want) in [
        ("dir/bad.c", "bad.c:2: "),
        ("none.c", "none.c:1: "),
        ("up.c", "up.c:1: "),
        ("missing.c", "missing.c"),
        ("long.c", "long.c:1: "),
    ] {
        let err = compile(&root, name).unwrap_err();
        assert!(err.contains(want), "{name}: {err}");
    }
    let err = compiler(&root, None).compile(&repository().join("examples/hello.c"));
    assert!(err.unwrap_err().ends_with("is outside the mounted root"));
}

#[test]
fn no_include_leaves_the_root() {
    let outside = Root::new(&[("secret.h", "#define VAL 7\n")]);
    let root = root(&[(
        "main.c",
        "#include \"link.h\"\nint main(void) { return VAL; }\n",
    )]);
    symlink(outside.join("secret.h"), root.join("link.h")).unwrap();
    let err = compile(&root, "main.c").unwrap_err();
    assert_eq!(err, "link.h is outside the mounted root");
}

#[test]
fn a_root_needs_the_tools_and_a_shell() {
    let root = root(&[("main.c", MAIN)]);
    fs::remove_file(root.join("bin/sh.asm")).unwrap();
    let err = compile(&root, "main.c").unwrap_err();
    assert!(err.starts_with("no /bin/sh: "), "{err}");
    for half in ["mcg65", "mcc"] {
        fs::remove_file(root.join(&format!("bin/{half}"))).unwrap();
        let err = compile(&root, "main.c").unwrap_err();
        assert_eq!(err, format!("no C compiler: /bin/{half} is missing"));
    }
}

/// The one file of a cache.
fn entry(cache: &Root) -> PathBuf {
    let mut files = fs::read_dir(cache.path()).unwrap();
    let file = files.next().unwrap().unwrap().path();
    assert!(files.next().is_none());
    file
}

#[test]
fn an_image_is_kept_until_what_made_it_changes() {
    let root = root(&[
        (
            "main.c",
            "#include \"val.h\"\nint main(void) { return VAL; }\n",
        ),
        ("val.h", "#define VAL 7\n"),
    ]);
    let cache = Root::empty();
    let compile = || compiler(&root, Some(&cache)).compile(&root.join("main.c"));
    let first = compile();
    assert!(is_image(&first), "{first:?}");
    // The sum of the inputs, then the image.
    let kept = fs::read(entry(&cache)).unwrap();
    assert_eq!(&kept[32..], first.as_deref().unwrap());
    let mark = |sum: &[u8]| fs::write(entry(&cache), [sum, b"cached"].concat()).unwrap();
    mark(&kept[..32]);
    assert_eq!(compile().unwrap(), b"cached");
    // A header, whatever its time says.
    root.write("val.h", "#define VAL 8\n");
    let second = compile();
    assert!(is_image(&second) && second != first);
    mark(&kept[..32]);
    assert_eq!(compile(), second);
    // The library, and an entry that is cut short.
    root.write("lib/mcc/new.h", "");
    mark(&fs::read(entry(&cache)).unwrap()[..32]);
    assert_eq!(compile(), second);
    fs::write(entry(&cache), b"x").unwrap();
    assert_eq!(compile(), second);
    // An error is not kept, and does not run what is.
    root.write("main.c", "int main( {\n");
    assert!(compile().is_err());
    assert_eq!(fs::read(entry(&cache)).unwrap()[32..], second.unwrap()[..]);
}

#[test]
fn a_cache_that_cannot_be_written_does_not_matter() {
    let root = root(&[("main.c", MAIN), ("file", "")]);
    let compiler = Compiler {
        cache: Some(root.join("file")),
        ..compiler(&root, None)
    };
    assert!(is_image(&compiler.compile(&root.join("main.c"))));
}

/// A tool that goes wrong is an error too, and takes no key of the next line.
#[test]
fn a_tool_that_crashes_or_waits_is_an_error() {
    let root = root(&[("main.c", MAIN)]);
    for (tool, want) in [
        (&b"\x00\x0a\x02"[..], "mcc: stopped at $0A00 (unknown)"),
        (b"\x00\x0a\x00\x4c\x00\x0a", "the program did not return"),
    ] {
        root.write("bin/mcc", tool);
        assert_eq!(compile(&root, "main.c").unwrap_err(), want);
    }
}

#[test]
fn a_warning_does_not_stop_a_build() {
    let root = root(&[("p.c", "int main(void) { int unused; return 0; }\n")]);
    let image = compile(&root, "p.c");
    assert!(is_image(&image), "{image:?}");
}

#[test]
fn a_program_s_own_assembly_comes_along() {
    let source = "#include \"fast/f.asm\"\nint f(void);\nint main(void) { return f(); }\n";
    let root = root(&[
        ("src/p.c", source),
        ("src/fast/f.asm", ".include \"g.asm\"\nF_f:\n  JMP g\n"),
        ("src/fast/g.asm", "g:\n  RTS\n"),
    ]);
    let image = compile(&root, "src/p.c");
    assert!(is_image(&image), "{image:?}");
}
