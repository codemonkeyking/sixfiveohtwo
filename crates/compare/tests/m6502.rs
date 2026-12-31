//! The benchmarks on the 6502 and the 65C02.

use six_compare::programs::{BY_HAND, PROGRAMS, by_hand, compile, compiled, native_image, right};

/// Cycles of a run in the machine, as crates/examples/tests/all/speed.rs has
/// them, without and with `register`.
const IN_THE_MACHINE: [(&str, [u64; 2]); 8] = [
    ("calls", [146_327, 144_327]),
    ("crc", [317_119, 199_580]),
    ("matrix", [1_057_324, 1_017_637]),
    ("queens", [251_835, 229_286]),
    ("records", [64_420, 34_221]),
    ("sieve", [1_798_846, 279_799]),
    ("sort", [867_705, 459_111]),
    ("strings", [122_407, 15_515]),
];

#[test]
fn the_host_builds_the_image_of_the_machine() {
    for (name, _) in PROGRAMS {
        let image = native_image(name, "register ");
        let host = compiled(&compile(name, "register ", false), false).unwrap();
        // An image begins with its address.
        let (ours, theirs) = (host.bytes(), image.strip_prefix(&[0x00, 0x0a]).unwrap());
        let differs = ours.iter().zip(theirs).position(|(a, b)| a != b);
        assert_eq!((ours.len(), None), (theirs.len(), differs), "{name}");
    }
}

#[test]
fn compiled_programs_cost_what_they_do_in_the_machine() {
    for (name, machine) in IN_THE_MACHINE {
        for (class, machine) in ["", "register "].into_iter().zip(machine) {
            let got = compiled(&compile(name, class, false), false);
            let got = got.unwrap().measure();
            let cost = right(name, "6502", got).unwrap();
            println!("{name:8} {class:9} {cost:?}, {machine} in the machine");
            // There main counts the runs and keeps the result, and the code
            // is at other places in its pages.
            let off = machine.abs_diff(cost.cycles);
            assert!(off <= machine / 100 || off <= 300, "{name}: {off}");
        }
    }
}

#[test]
fn programs_for_the_65c02_are_right_and_no_slower_or_larger() {
    for (name, _) in PROGRAMS {
        for class in ["", "register "] {
            let [old, new] = [false, true].map(|cmos| {
                let assembly = compile(name, class, cmos);
                let got = compiled(&assembly, cmos).and_then(|image| image.measure());
                right(name, if cmos { "65C02" } else { "6502" }, got).unwrap()
            });
            println!("{name:8} {class:9} {old:?} {new:?}");
            assert!(new.cycles < old.cycles && new.bytes < old.bytes, "{name}");
        }
    }
}

#[test]
fn programs_by_hand_are_right() {
    for name in BY_HAND {
        for (cmos, processor) in [(false, "6502"), (true, "65C02")] {
            let got = by_hand(name, cmos).and_then(|image| image.measure());
            let cost = right(name, processor, got).unwrap();
            println!("{name:8} {processor:6} {cost:?}");
        }
    }
}

#[test]
fn a_wrong_result_is_refused() {
    let got = by_hand("crc", false).unwrap().measure().unwrap();
    let wrong = right("crc", "68000", Ok((1, got.1)));
    assert_eq!(wrong, Err("crc on the 68000 gives 1, not 533".into()));
    let stuck = right("crc", "68000", Err("limit".into()));
    assert_eq!(stuck, Err("crc on the 68000: limit".into()));
}
