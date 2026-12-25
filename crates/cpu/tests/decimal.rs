//! NMOS decimal mode (ADR 0057).

use go65_cpu::Cpu;

const ADC: u8 = 0x69;
const SBC: u8 = 0xe9;

fn run(op: u8, a: u8, m: u8, carry: bool, decimal: bool) -> Cpu {
    let mut c = Cpu::new();
    (c.core.a, c.core.c, c.core.d) = (a, carry, decimal);
    c.execute_bytes(&[op, m]).unwrap();
    c
}

fn check(op: u8, a: u8, m: u8, carry: bool, want: u8, flags: &str) {
    let c = run(op, a, m, carry, true);
    let mut got = String::new();
    for (set, name) in [
        (c.core.c, 'c'),
        (c.core.z, 'z'),
        (c.core.n, 'n'),
        (c.core.v, 'v'),
    ] {
        if set {
            got.push(name);
        }
    }
    assert_eq!(
        (c.core.a, got.as_str()),
        (want, flags),
        "{op:02X} {a:02X},{m:02X} C={carry}"
    );
}

#[test]
fn adc_vectors() {
    check(ADC, 0x09, 0x01, false, 0x10, "");
    check(ADC, 0x12, 0x34, false, 0x46, "");
    check(ADC, 0x58, 0x46, true, 0x05, "cnv"); // intermediate $A5
    check(ADC, 0x99, 0x01, false, 0x00, "cn"); // Z from binary $9A; N from intermediate $A0
    check(ADC, 0x50, 0x50, false, 0x00, "cnv"); // intermediate $A0
    check(ADC, 0x79, 0x00, true, 0x80, "nv");
    check(ADC, 0x80, 0x80, false, 0x60, "czv"); // binary sum $00 sets Z
    check(ADC, 0x0f, 0x0f, false, 0x14, ""); // invalid BCD digits
}

#[test]
fn sbc_vectors() {
    check(SBC, 0x46, 0x12, true, 0x34, "c");
    check(SBC, 0x40, 0x13, true, 0x27, "c");
    check(SBC, 0x32, 0x02, false, 0x29, "c");
    check(SBC, 0x12, 0x21, true, 0x91, "n");
    check(SBC, 0x00, 0x01, true, 0x99, "n");
    check(SBC, 0x21, 0x21, true, 0x00, "cz");
    check(SBC, 0x80, 0x01, true, 0x79, "cv");
}

fn bcd(v: i32) -> u8 {
    (((v / 10 % 10) << 4) | (v % 10)) as u8
}

/// Every pair of valid operands against plain integer arithmetic. Nothing
/// here depends on how the processor gets there.
#[test]
fn valid_bcd_is_decimal_arithmetic() {
    for carry in [false, true] {
        for a in 0..100 {
            for m in 0..100 {
                let sum = a + m + i32::from(carry);
                let c = run(ADC, bcd(a), bcd(m), carry, true);
                assert_eq!(
                    (c.core.a, c.core.c),
                    (bcd(sum), sum >= 100),
                    "{a}+{m} C={carry}"
                );
                let diff = a - m - i32::from(!carry);
                let c = run(SBC, bcd(a), bcd(m), carry, true);
                assert_eq!(
                    (c.core.a, c.core.c),
                    (bcd(diff + 100), diff >= 0),
                    "{a}-{m} C={carry}"
                );
            }
        }
    }
}

/// The NMOS rule for every input, valid BCD or not: SBC leaves N, V, Z and C
/// as the binary subtraction would, and ADC's Z is that of the binary sum.
#[test]
fn flags_follow_the_binary_result() {
    for carry in [false, true] {
        for a in 0..=255 {
            for m in 0..=255 {
                let sum = u16::from(a) + u16::from(m) + u16::from(carry);
                assert_eq!(run(ADC, a, m, carry, true).core.z, sum & 0xff == 0);
                let (dec, bin) = (
                    run(SBC, a, m, carry, true).core,
                    run(SBC, a, m, carry, false).core,
                );
                assert_eq!(
                    (dec.n, dec.v, dec.z, dec.c),
                    (bin.n, bin.v, bin.z, bin.c),
                    "{a:02X},{m:02X}"
                );
            }
        }
    }
}

#[test]
fn cld_goes_back_to_binary() {
    let mut c = Cpu::new();
    c.execute_bytes(&[0xf8, 0xd8, 0xa9, 0x09, 0x18, 0x69, 0x01])
        .unwrap();
    assert_eq!((c.core.a, c.core.d), (0x0a, false));
}

#[test]
fn memory_mode_and_cycles() {
    let mut c = Cpu::new();
    c.core.memory[0x2000] = 0x27;
    // SED; CLC; LDA #$15; ADC $2000
    c.execute_bytes(&[0xf8, 0x18, 0xa9, 0x15, 0x6d, 0x00, 0x20])
        .unwrap();
    assert_eq!((c.core.a, c.core.cycles), (0x42, 2 + 2 + 2 + 4));
}
