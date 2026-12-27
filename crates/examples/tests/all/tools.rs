//! The images of the tools in examples/bin are what they build from their own
//! sources (ADR 0159).

use six_examples::{build_all, committed};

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
