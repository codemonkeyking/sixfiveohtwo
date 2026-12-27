//! The images of the tools in examples/bin are what they build from their own
//! sources (ADR 0159), and so is the ROM (ADR 0161).

use six_examples::{build_all, build_rom, committed, repository};

#[test]
fn the_tools_build_themselves() {
    let tools = committed();
    for (name, image) in build_all(&tools) {
        assert!(
            image == tools[name],
            "{name} is not its source: run make tools"
        );
    }
}

#[test]
fn asm_builds_the_rom() {
    let committed = std::fs::read(repository().join("rom/rom.bin")).unwrap();
    assert!(build_rom() == committed, "run make tools");
}
