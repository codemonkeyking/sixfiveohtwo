mod common;

use common::*;
use six_assemble::assemble;
use six_computer::bank::*;
use six_computer::*;
use six_cpu::{Cpu, Stop};
use six_text::{PALETTE_BASE, slot_color};
use six_video::{MODE_BITMAP, MODE_TEXT};

#[test]
fn a_new_machine_has_rom_palette_and_text_mode() {
    let mut m = machine();
    assert_ne!(peek(&m, 0xf000), 0);
    assert_eq!(slot_color(m.cpu.bus.text(), 0), [0, 0, 0, 255]);
    assert_eq!(m.cpu.bus.text()[PALETTE_BASE + 7 * 4 + 3], 0xff);
    assert!(m.cpu.core.memory[0x1300..0x1700].iter().all(|&b| b == 0));
    assert_eq!(m.video.mode, MODE_TEXT);
    m.video.set_mode(MODE_BITMAP);
    assert_eq!((m.video.mode, m.cpu.core.pc), (MODE_BITMAP, 0));
}

#[test]
fn every_new_machine_has_freshly_assembled_rom() {
    let mut want = Cpu::new();
    for source in six_rom::ALL {
        assemble(&mut want, source.as_bytes()).unwrap();
    }
    machine().cpu.core.memory[0xf000] ^= 0xff;
    assert_eq!(
        machine().cpu.core.memory[0xd000..],
        want.core.memory[0xd000..]
    );
}

#[test]
fn ramwrt_sends_window_stores_to_the_bank() {
    let mut m = machine();
    m.store(0x2000, 0xbb);
    assert_eq!((peek(&m, 0x2000), page(&mut m, 1)[0]), (0xbb, 0));
    m.store(RAM_WRT_ON, 1);
    m.store(0x2000, 0xaa);
    assert_eq!((peek(&m, 0x2000), page(&mut m, 1)[0]), (0xbb, 0xaa));
}

#[test]
fn banksel_picks_bank_and_half() {
    let mut m = machine();
    assert_eq!(m.load(BANK_SEL), BANK_SEL_RESET);
    m.store(RAM_WRT_ON, 0);
    for (select, addr, bank, at) in [
        (0x06, 0x2000, 2, 0x8000),
        (0x07, 0x2000, 3, 0x8000),
        (0x01, 0x2400, 1, 0x0400),
        (0x06, 0x9fff, 2, 0xffff),
    ] {
        m.store(BANK_SEL, select);
        m.store(addr, 0x41 + select);
        assert_eq!(m.cpu.bus.bank(bank).unwrap()[at], 0x41 + select);
        assert_eq!((peek(&m, usize::from(addr)), m.load(BANK_SEL)), (0, select));
    }
    m.store(BANK_SEL, 0x00);
    m.store(0x2000, 0x99);
    assert_eq!(peek(&m, 0x2000), 0x99);
    // PAGE2 picks the shown page, not the window.
    m.store(BANK_SEL, 0x02);
    m.store(PAGE_2, 0);
    m.store(0x2001, 0x12);
    let bus = &m.cpu.bus;
    assert_eq!(bus.bank(2).unwrap()[1], 0x12);
    assert_eq!((bus.shown_bank(), bus.bank_select()), (HIRES_2, 0x02));
    assert!(bus.bank(0).is_none() && bus.bank(4).is_none());
}

#[test]
fn shown_and_other_page_swap() {
    let mut m = machine();
    page(&mut m, 1)[0] = 1;
    page(&mut m, 2)[0] = 2;
    assert_eq!((m.cpu.bus.shown()[0], m.cpu.bus.other()[0]), (1, 2));
    m.store(PAGE_2, 0);
    assert_eq!((m.cpu.bus.shown()[0], m.cpu.bus.other()[0]), (2, 1));
    m.store(PAGE_1, 0);
    assert_eq!(m.cpu.bus.shown_bank(), HIRES_1);
}

#[test]
fn status_registers_and_ramrd() {
    let mut m = machine();
    let status = |m: &mut Computer| [RAM_RD_STAT, RAM_WRT_STAT, PAGE_2_STAT].map(|a| m.load(a));
    assert_eq!(status(&mut m), [0; 3]);
    for on in [RAM_RD_ON, RAM_WRT_ON, PAGE_2] {
        m.load(on); // a load throws no switch
        assert_eq!(m.load(PAGE_2_STAT), 0);
        m.store(on, 0);
    }
    assert_eq!(status(&mut m), [0x80; 3]);
    m.store(BANK_SEL, 0x06);
    page(&mut m, 1)[0x8000] = 0x44;
    page(&mut m, 1)[0xffff] = 0x55;
    assert_eq!((m.load(0x2000), m.load(0x9fff)), (0x44, 0x55));
    m.store(BANK_SEL, 0x02);
    page(&mut m, 1)[0] = 0x33;
    assert_eq!(m.load(0x2000), 0x33);
    for off in [RAM_RD_OFF, RAM_WRT_OFF, PAGE_1] {
        m.store(off, 0);
    }
    assert_eq!(status(&mut m), [0; 3]);
    assert_eq!(m.load(0x2000), 0);
}

#[test]
fn unused_io_reads_zero_and_c000_is_ram() {
    let mut m = machine();
    for addr in [0x08f0, 0x0950, 0x0867, 0x08d0] {
        m.store(addr, 0x77);
        assert_eq!((m.load(addr), peek(&m, usize::from(addr))), (0, 0));
    }
    for addr in [0xc005, 0x0a00, 0x07ff] {
        m.store(addr, 0x5a);
        assert_eq!(peek(&m, usize::from(addr)), 0x5a);
    }
    assert_eq!(m.load(RAM_WRT_STAT), 0);
}

#[test]
fn rom_ignores_stores() {
    let mut m = machine();
    for addr in [0xd000, 0xe400, 0xf000, 0xffff_u16] {
        let was = peek(&m, usize::from(addr));
        m.store(addr, !was);
        assert_eq!(peek(&m, usize::from(addr)), was);
    }
    // LDA #0, STA $F000, STA $CFFF, RTS
    let program = [0xa9, 0x00, 0x8d, 0x00, 0xf0, 0x8d, 0xff, 0xcf, 0x60];
    poke(&mut m, 0xa000, &program);
    poke(&mut m, 0xcfff, &[0x99]);
    let was = peek(&m, 0xf000);
    assert_eq!(go(&mut m, 0xa000).stop, Stop::Rts);
    assert_eq!((peek(&m, 0xf000), peek(&m, 0xcfff)), (was, 0));
}

#[test]
fn protected_addresses() {
    for (addr, want) in [
        (0x07ff, false),
        (0x0800, true),
        (0x09ff, true),
        (0x0a00, false),
        (0xcfff, false),
        (0xd000, true),
        (0xffff, true),
    ] {
        assert_eq!(protected(addr), want, "${addr:04X}");
    }
    assert_eq!(first_firmware(0xa000, 0x3000), None);
    assert_eq!(first_firmware(0x0a00, 0x100), None);
    assert_eq!(first_firmware(0xcfff, 2), Some(0xd000));
    assert_eq!(first_firmware(0x07ff, 2), Some(0x0800));
    assert_eq!(first_firmware(0xffff, 2), Some(0xffff));
    let (a, mut b) = (Box::new([0; 0x10000]), Box::new([0; 0x10000]));
    (b[0xcfff], b[0xe000]) = (1, 1);
    assert_eq!(first_firmware_change(&a, &b), Some(0xe000));
    b[0x0950] = 1;
    assert_eq!(first_firmware_change(&a, &b), Some(0x0950));
    assert_eq!(first_firmware_change(&b, &b), None);
}

#[test]
fn switches_and_devices() {
    let switches = [
        0x0802, 0x0803, 0x0804, 0x0805, 0x0808, 0x0809, 0x080a, 0x080b, 0x0854, 0x0855, 0x0870,
    ];
    for addr in 0x0800..0x0a00 {
        assert_eq!(is_switch(addr), switches.contains(&addr), "${addr:04X}");
    }
    let edges = [
        (0x085f, 0x0860, 0x0866, 0x0867),
        (0x087f, 0x0880, 0x088b, 0x088c),
        (0x088f, 0x0890, 0x08a1, 0x08a2),
        (0x08af, 0x08b0, 0x08b7, 0x08b8),
        (0x08bf, 0x08c0, 0x08cf, 0x08d0),
        (0x08df, 0x08e0, 0x08ef, 0x08f0),
        (0x08ff, 0x0900, 0x094f, 0x0950),
    ];
    for (before, first, last, after) in edges {
        let got = [before, first, last, after].map(is_device);
        assert_eq!(got, [false, true, true, false], "${first:04X}");
    }
}

#[test]
fn ram_lies_under_the_rom() {
    let mut m = machine();
    let status = |m: &mut Computer| [HIGH_RD_STAT, HIGH_WRT_STAT].map(|a| m.load(a));
    assert_eq!(status(&mut m), [0, 0]);
    let ends = [0xd000, 0xf000, 0xffff_u16];
    let rom = ends.map(|a| m.load(a));
    m.store(HIGH_WRT_ON, 0);
    assert_eq!(status(&mut m), [0, 0x80]);
    let lost = m.cpu.bus.lost_stores();
    for (i, addr) in ends.into_iter().enumerate() {
        m.store(addr, i as u8 + 1);
    }
    assert_eq!(m.cpu.bus.lost_stores(), lost);
    assert_eq!(ends.map(|a| m.load(a)), rom);
    m.store(HIGH_RD_ON, 0);
    assert_eq!(status(&mut m), [0x80; 2]);
    assert_eq!(ends.map(|a| m.load(a)), [1, 2, 3]);
    m.store(HIGH_WRT_OFF, 0);
    m.store(0xd000, 9);
    assert_eq!((m.load(0xd000), m.cpu.bus.lost_stores()), (1, lost + 1));
    m.store(HIGH_RD_OFF, 0);
    assert_eq!((status(&mut m), ends.map(|a| m.load(a))), ([0; 2], rom));
}

/// Fills the RAM under the ROM while the kernal prints, runs code and an IRQ
/// handler there, and comes back.
#[test]
fn programs_use_the_ram_under_the_rom() {
    let m = run_timed(
        "
  STA LCWRO
  LDA #$41
  JSR KCHROUT
  LDX #$05
copy:
  LDA far,X
  STA $D000,X
  DEX
  BPL copy
  LDA #<tick
  STA $FFFE
  LDA #>tick
  STA $FFFF
  LDA #100
  STA TMRPER
  LDA #$03
  STA TMRCTL
  STA LCRDO
  JSR $D000
  CLI
wait:
  LDA $41
  BEQ wait
  SEI
  LDA LCRDST
  STA $42
  STA LCRDF
  BRK
far:
  LDA #$5A
  STA $40
  NOP
  RTS
tick:
  INC $41
  STA TMRSTAT
  RTI
",
    );
    assert_eq!(cell_at(&m, 0), b'A');
    assert_eq!([0x40, 0x41, 0x42].map(|a| peek(&m, a)), [0x5a, 1, 0x80]);
}

fn cell_at(m: &Computer, at: usize) -> u8 {
    m.cpu.bus.text()[0x0400 + at]
}

/// An address of the ROM where the host would pause is a plain one in the RAM.
#[test]
fn code_under_the_rom_does_not_pause() {
    let mut m = machine();
    m.store(HIGH_WRT_ON, 0);
    m.store(KEY_WAIT, 0x60);
    m.store(HIGH_RD_ON, 0);
    m.cpu.core.pc = 0x0700;
    let got = m.call(KEY_WAIT, &mut HostedOptions::limit(10));
    assert_eq!(got.stop, Stop::Rts);
    m.store(HIGH_RD_OFF, 0);
    assert_eq!(
        m.call(KEY_WAIT, &mut HostedOptions::limit(10)).stop,
        Stop::Pause
    );
}

#[test]
fn the_picture_counts_its_changes() {
    let mut m = machine();
    let mut changed = |addr: u16| {
        let before = m.cpu.bus.picture();
        m.store(addr, 1);
        m.cpu.bus.picture() - before
    };
    assert_eq!(
        [0x28, PAGE_2, PAGE_1, 0x0400, 0x2000].map(&mut changed),
        [1, 1, 1, 0, 0]
    );
    changed(RAM_WRT_ON);
    for (select, addr, want) in [
        (2, 0x2000, 1),
        (3, 0x2000, 1), // the hidden page can show through by alpha
        (1, 0x2400, 1),
        (1, 0x2000, 0),
        (1, 0x3700, 0), // past the palette
        (1, 0xa000, 0),
        (0, 0x2400, 0),
    ] {
        m.store(BANK_SEL, select);
        let before = m.cpu.bus.picture();
        m.store(addr, 1);
        assert_eq!(
            m.cpu.bus.picture() - before,
            want,
            "bank {select} ${addr:04X}"
        );
    }
}

#[test]
fn a_program_pauses_for_a_key_or_a_request() {
    let mut m = machine();
    for (pc, latch, request, want) in [
        (KEY_WAIT, 0, 0, true),
        (KEY_WAIT, 0x80, 0, false),
        (YIELD, 0, 0, false),
        (YIELD, 0, 1, true),
        (0x1000, 0, 1, false),
    ] {
        let core = &mut m.cpu.core;
        core.pc = pc;
        (core.memory[KEY_LATCH], core.memory[REQ_BYTE]) = (latch, request);
        core.memory[0x28] = 1; // VIDMOD is no request
        assert_eq!(host_pause(core), want, "${pc:04X}");
    }
}

#[test]
fn a_hosted_run_takes_keys_until_there_are_none() {
    let mut m = machine();
    m.cpu.core.pc = 0xf000;
    let mut traced = 0;
    let mut trace = |_: &mut Cpu<Devices>| traced += 1;
    let mut options = HostedOptions {
        trace: Some(&mut trace),
        ..HostedOptions::default()
    };
    let got = m.run_hosted(0xffff, &mut options);
    assert_eq!((got.stop, m.cpu.core.pc), (Stop::Pause, KEY_WAIT));
    assert!(traced > 100);
    let mut keys = vec![b'B', b'A'];
    let mut read_key = || keys.pop();
    let mut options = HostedOptions {
        read_key: Some(&mut read_key),
        ..HostedOptions::default()
    };
    let got = m.run_hosted(0xffff, &mut options);
    assert_eq!((got.stop, m.cpu.core.pc), (Stop::Pause, KEY_WAIT));
    assert!(keys.is_empty());
    // The monitor echoes what it reads after its prompt.
    let page = &m.cpu.bus.text()[0x0400..0x0b80];
    assert!(page.windows(2).any(|w| w == b"AB"));
    assert!(!fill_key(&mut m.cpu.core, None));
}

#[test]
fn a_slice_and_a_halt_give_control_back() {
    let mut m = machine();
    poke(&mut m, 0x0300, &[0xea, 0x8d, 0x96, 0x08, 0x60]); // NOP, STA TMRHALT, RTS
    let mut options = HostedOptions {
        slice: 1,
        ..HostedOptions::default()
    };
    assert_eq!(m.call(0x0300, &mut options).stop, Stop::Slice);
    let mut options = HostedOptions {
        halts: true,
        ..HostedOptions::default()
    };
    assert_eq!(m.run_hosted(0, &mut options).stop, Stop::Halt);
    assert_eq!(m.run_hosted(0, &mut options).stop, Stop::Rts);
}

#[test]
fn code_in_the_window_range_calls_chrout() {
    let mut m = machine();
    // LDA #'A', JSR CHROUT, RTS at $3000
    poke(&mut m, 0x3000, &[0xa9, 0x41, 0x20, 0xd2, 0xff, 0x60]);
    m.store(BANK_SEL, 3);
    m.store(RAM_WRT_ON, 0);
    assert_eq!(go(&mut m, 0x3000).stop, Stop::Rts);
    assert_eq!(glyph_at(&m, 0, 0), b'A');
    assert_eq!((m.load(BANK_SEL), m.load(RAM_WRT_STAT)), (3, 0x80));
}

#[test]
fn text_routines_leave_the_switches() {
    for entry in [
        0xffd2, 0xfded, 0xffe7, 0xffea, 0xffd5, 0xffde, 0xffe1, 0xffcf, 0xffed,
    ] {
        let mut m = machine();
        poke(&mut m, 0x0300, b"hi\0");
        poke_word(&mut m, 0x0a, 0x0310); // PALPTR
        poke_word(&mut m, 0x0e, 0x0300); // TXTPTR
        m.store(BANK_SEL, 7);
        for on in [RAM_RD_ON, RAM_WRT_ON, PAGE_2] {
            m.store(on, 0);
        }
        call(&mut m, entry, 0x41, 1, 1);
        let status = [BANK_SEL, RAM_RD_STAT, RAM_WRT_STAT, PAGE_2_STAT].map(|a| m.load(a));
        assert_eq!(status, [7, 0x80, 0x80, 0x80], "${entry:04X}");
    }
}
