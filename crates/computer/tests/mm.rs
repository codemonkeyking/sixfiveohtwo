mod common;

use common::*;
use six_computer::Computer;
use six_computer::bank::*;
use six_computer::mm::*;
use six_text::{Bank, PALETTE_BASE, PALETTE_BYTES, TEXT_BASE};

#[test]
fn registers_read_back() {
    let mut m = machine();
    let regs = (MM_BASE..=MM_LAST).filter(|&a| a != MM_CMD);
    for addr in regs.chain(MM_ROWS..=MM_PAL) {
        m.store(addr, addr as u8 + 1);
        assert_eq!(m.load(addr), addr as u8 + 1, "${addr:04X}");
    }
}

#[test]
fn stash_and_fetch() {
    let mut m = machine();
    poke(&mut m, 0x26, &[0x70]);
    let stash = Transfer {
        main: 0x26,
        off: 0x0b80,
        n: 1,
        ..TRANSFER
    };
    assert_eq!(stash.run(&mut m, MM_STASH), MM_OK);
    assert_eq!((m.cpu.bus.text()[0x0b80], m.cpu.core.cycles), (0x70, 0));
    m.cpu.bus.text_mut()[0x0400..0x0402].copy_from_slice(&[0x11, 0x22]);
    let rom = peek(&m, 0xd000);
    let fetch = Transfer {
        main: 0xcfff,
        off: 0x0400,
        n: 2,
        ..TRANSFER
    };
    fetch.run(&mut m, MM_FETCH);
    assert_eq!((peek(&m, 0xcfff), peek(&m, 0xd000)), (0x11, rom));
    assert_eq!(m.load(MM_LEN), 2); // registers are kept
}

#[test]
fn fill_and_move() {
    let mut m = machine();
    m.cpu.bus.text_mut()[0x0b80] = 0x55;
    let fill = Transfer {
        off: 0x0400,
        n: 1920,
        fill: 0x20,
        ..TRANSFER
    };
    fill.run(&mut m, MM_FILL_BANK);
    let text = m.cpu.bus.text_mut();
    assert_eq!(
        [text[0x03ff], text[0x0400], text[0x0b7f], text[0x0b80]],
        [0, 0x20, 0x20, 0x55]
    );
    // Up and down, over each other.
    for (cmd, from, to) in [
        (MM_MOVE, 0x0450, 0x0400),
        (MM_MOVE, 0x0400, 0x0450),
        (MM_COPY, 0x0450, 0x0400),
        (MM_COPY, 0x0400, 0x0450),
    ] {
        let text = m.cpu.bus.text_mut();
        for (i, b) in text[usize::from(from)..].iter_mut().take(1840).enumerate() {
            *b = (i * 7) as u8;
        }
        let want = text[usize::from(from)..][..1840].to_vec();
        m.store(MM_DBANK, 1);
        let shift = Transfer {
            off: from,
            n: 1840,
            dst: to,
            ..TRANSFER
        };
        assert_eq!(shift.run(&mut m, cmd), MM_OK);
        assert_eq!(m.cpu.bus.text()[usize::from(to)..][..1840], want);
    }
    let wraps = Transfer {
        bank: 3,
        off: 0xffff,
        n: 2,
        fill: 0x7e,
        ..TRANSFER
    };
    wraps.run(&mut m, MM_FILL_BANK);
    assert_eq!((page(&mut m, 2)[0xffff], page(&mut m, 2)[0]), (0x7e, 0x7e));
    let before = banks(&m);
    let nothing = Transfer {
        off: 0x0400,
        fill: 0x99,
        ..TRANSFER
    };
    nothing.run(&mut m, MM_FILL_BANK);
    assert!(banks(&m) == before);
}

#[test]
fn bad_banks_and_commands_are_refused() {
    let mut m = machine();
    m.store(MM_DBANK, 2);
    page(&mut m, 2)[0] = 0x11;
    let before = banks(&m);
    let four = |bank| Transfer {
        bank,
        n: 4,
        fill: 0x99,
        ..TRANSFER
    };
    for (bank, cmd) in [
        (0, MM_FILL_BANK),
        (4, MM_FILL_BANK),
        (0, MM_COPY),
        (2, 10),
        (2, 0xff),
    ] {
        assert_eq!(four(bank).run(&mut m, cmd), MM_REFUSED, "{bank} {cmd}");
    }
    for to in [0, 4] {
        m.store(MM_DBANK, to);
        assert_eq!(four(3).run(&mut m, MM_COPY), MM_REFUSED);
    }
    assert!(banks(&m) == before);
}

#[test]
fn copies_between_banks() {
    let mut m = machine();
    let two = page(&mut m, 2);
    (two[0], two[63999]) = (0x11, 0x22);
    let one = page(&mut m, 1);
    (one[0], one[64000]) = (0xff, 0x77);
    m.store(MM_DBANK, 2);
    let copy = Transfer {
        bank: 3,
        n: 64000,
        ..TRANSFER
    };
    assert_eq!(copy.run(&mut m, MM_COPY), MM_OK);
    let one = page(&mut m, 1);
    assert_eq!([one[0], one[63999], one[64000]], [0x11, 0x22, 0x77]);
    assert_eq!((page(&mut m, 2)[63999], m.cpu.core.cycles), (0x22, 0));
    // The offsets wrap.
    let two = page(&mut m, 2);
    (two[0xfffe], two[0xffff], two[0]) = (1, 2, 3);
    m.store(MM_DBANK, 1);
    let wraps = Transfer {
        bank: 3,
        off: 0xfffe,
        dst: 0x0100,
        n: 3,
        ..TRANSFER
    };
    wraps.run(&mut m, MM_COPY);
    assert_eq!(m.cpu.bus.text()[0x0100..0x0103], [1, 2, 3]);
}

/// How often a command changed the picture.
fn changes(m: &mut Computer, transfer: &Transfer, cmd: u8) -> u64 {
    let before = m.cpu.bus.picture();
    transfer.run(m, cmd);
    m.cpu.bus.picture() - before
}

#[test]
fn commands_that_reach_the_picture_are_counted() {
    let mut m = machine();
    let end = (PALETTE_BASE + PALETTE_BYTES) as u16;
    let text = TEXT_BASE as u16;
    for (bank, off, n, cmd, want) in [
        (1, text - 1, 1, MM_STASH, 0),
        (1, text, 1, MM_STASH, 1),
        (1, end - 1, 1, MM_STASH, 1),
        (1, end, 1, MM_STASH, 0),
        (1, 0x2000, 1, MM_STASH, 0), // sprites
        (1, 0xffff, 2, MM_STASH, 1), // wraps into the page
        (2, 0, 1, MM_STASH, 1),
        (3, 0, 1, MM_STASH, 1), // the hidden page shows through by alpha
        (2, 0, 0, MM_STASH, 0),
        (1, text, 1, MM_FETCH, 0), // reads only
        (2, 0, 16, MM_MOVE, 1),
    ] {
        let transfer = Transfer {
            bank,
            main: 0x26,
            off,
            n,
            ..TRANSFER
        };
        let got = changes(&mut m, &transfer, cmd);
        assert_eq!(got, want, "bank {bank} ${off:04X} command {cmd}");
    }
    for (from, to) in [(3, 2), (2, 3)] {
        m.store(MM_DBANK, to);
        let copy = Transfer {
            bank: from,
            n: 16,
            ..TRANSFER
        };
        assert_eq!(changes(&mut m, &copy, MM_COPY), 1);
    }
    // A fetch or a fill of main memory may reach the display mode.
    let mode = Transfer {
        main: 0x20,
        off: 0x1000,
        n: 16,
        ..TRANSFER
    };
    assert_eq!(changes(&mut m, &mode, MM_FETCH), 1);
    assert_eq!(changes(&mut m, &mode, MM_MAIN_FILL), 1);
}

#[test]
fn main_moves_keep_an_overlap() {
    for dst in [0x3001, 0x2fff] {
        let mut m = machine();
        poke(&mut m, 0x3000, &[1, 2, 3, 4]);
        let shift = Transfer {
            bank: 0,
            main: 0x3000,
            n: 4,
            dst,
            ..TRANSFER
        };
        assert_eq!(shift.run(&mut m, MM_MAIN_MOVE), MM_OK);
        assert_eq!(m.cpu.core.memory[usize::from(dst)..][..4], [1, 2, 3, 4]);
        assert_eq!(m.cpu.core.cycles, 0);
    }
}

#[test]
fn main_moves_and_fills_wrap_and_spare_protected_bytes() {
    let mut m = machine();
    poke(&mut m, 0x3000, &[1, 2, 3]);
    let was = m.cpu.core.memory.clone();
    let past = Transfer {
        bank: 0,
        main: 0x3000,
        n: 3,
        dst: 0xffff,
        ..TRANSFER
    };
    past.run(&mut m, MM_MAIN_MOVE);
    assert_eq!([0xffff, 0, 1].map(|a| peek(&m, a)), [was[0xffff], 2, 3]);
    let fill = |main, n| Transfer {
        bank: 9,
        main,
        n,
        fill: 0x55,
        ..TRANSFER
    };
    fill(0x07ff, 0x0202).run(&mut m, MM_MAIN_FILL);
    assert_eq!(
        [0x07ff, 0x0a00, 0x0a01].map(|a| peek(&m, a)),
        [0x55, 0x55, 0]
    );
    assert_eq!(m.load(BANK_SEL), 2);
    assert_eq!(m.cpu.core.memory[0x0800..0x0a00], was[0x0800..0x0a00]);
    fill(0xcfff, 2).run(&mut m, MM_MAIN_FILL);
    assert_eq!([0xcfff, 0xd000].map(|a| peek(&m, a)), [0x55, was[0xd000]]);
    fill(0x4000, 0).run(&mut m, MM_MAIN_FILL);
    assert_eq!(peek(&m, 0x4000), 0);
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    bank: u8,
    off: u16,
    dbank: u8,
    dst: u16,
    width: u16,
    rows: u8,
    from_step: u16,
    to_step: u16,
    key: u8,
}

const fn rect(bank: u8, off: u16, dbank: u8, dst: u16, width: u16, rows: u8) -> Rect {
    Rect {
        bank,
        off,
        dbank,
        dst,
        width,
        rows,
        from_step: 320,
        to_step: 320,
        key: 0,
    }
}

impl Rect {
    fn steps(mut self, from: u16, to: u16) -> Self {
        (self.from_step, self.to_step) = (from, to);
        self
    }

    fn run(&self, m: &mut Computer, cmd: u8) -> u8 {
        m.store(MM_DBANK, self.dbank);
        m.store(MM_ROWS, self.rows);
        store_word(m, MM_SSTR, self.from_step.into());
        store_word(m, MM_DSTR, self.to_step.into());
        m.store(MM_KEY, self.key);
        let transfer = Transfer {
            bank: self.bank,
            off: self.off,
            n: self.width,
            dst: self.dst,
            ..TRANSFER
        };
        transfer.run(m, cmd)
    }
}

#[test]
fn a_rectangle_between_pages() {
    let mut m = machine();
    let mut want = Box::new(*page(&mut m, 1));
    for y in 0..16 {
        for x in 0..16 {
            let v = (y * 16 + x) as u8;
            page(&mut m, 2)[y * 320 + x] = v;
            want[(y + 10) * 320 + x + 20] = v;
        }
    }
    assert_eq!(
        rect(3, 0, 2, 10 * 320 + 20, 16, 16).run(&mut m, MM_RECT),
        MM_OK
    );
    assert!(*page(&mut m, 1) == *want);
    assert_eq!(m.cpu.core.cycles, 0);
}

#[test]
fn a_rectangle_from_main_memory_with_a_key() {
    let mut m = machine();
    page(&mut m, 1).fill(0x11);
    poke(&mut m, 0x3000, &[5, 0, 5, 0, 6, 0]);
    let r = rect(0, 0x3000, 2, 0, 3, 2).steps(3, 320);
    r.run(&mut m, MM_RECT_KEY);
    let one = page(&mut m, 1);
    assert_eq!(
        (&one[..3], &one[320..323]),
        (&[5, 0x11, 5][..], &[0x11, 6, 0x11][..])
    );
    r.run(&mut m, MM_RECT);
    let one = page(&mut m, 1);
    assert_eq!(
        (&one[..3], &one[320..323]),
        (&[5, 0, 5][..], &[0, 6, 0][..])
    );
}

#[test]
fn an_overlapping_rectangle_keeps_its_source() {
    let mut m = machine();
    for y in 0..4 {
        for x in 0..4 {
            page(&mut m, 1)[y * 320 + x] = (y * 4 + x + 1) as u8;
        }
    }
    rect(2, 0, 2, 321, 4, 4).run(&mut m, MM_RECT);
    for y in 0..4 {
        let row = &page(&mut m, 1)[321 + y * 320..][..4];
        assert_eq!(row, [1, 2, 3, 4].map(|x| (y * 4) as u8 + x));
    }
}

#[test]
fn empty_and_refused_rectangles() {
    let mut m = machine();
    page(&mut m, 2)[0] = 0x99;
    let before = (banks(&m), m.cpu.bus.picture());
    for r in [rect(3, 0, 2, 0, 0, 4), rect(3, 0, 2, 0, 4, 0)] {
        assert_eq!(r.run(&mut m, MM_RECT), MM_OK);
    }
    for r in [
        rect(3, 0, 0, 0, 4, 4),
        rect(3, 0, 4, 0, 4, 4),
        rect(4, 0, 2, 0, 4, 4),
    ] {
        for cmd in [MM_RECT, MM_RECT_KEY, MM_RECT_PACK] {
            assert_eq!(r.run(&mut m, cmd), MM_REFUSED, "{r:?}");
        }
    }
    assert!((banks(&m), m.cpu.bus.picture()) == before);
    for (r, cmd, want) in [
        (rect(3, 0, 2, 0, 1, 1), MM_RECT, 1),
        (rect(3, 0, 2, 0, 2, 1), MM_RECT_PACK, 1),
        (rect(3, 0, 1, 0x2000, 1, 1), MM_RECT, 0),
        (rect(3, 0, 1, 0x0300, 1, 2).steps(0, 0x0100), MM_RECT, 1), // its second row
    ] {
        let was = m.cpu.bus.picture();
        r.run(&mut m, cmd);
        assert_eq!(m.cpu.bus.picture() - was, want, "{r:?}");
    }
}

/// Draws a rectangle as command 9 should, one pixel at a time.
fn packed_reference(from: &Bank, to: &mut Bank, r: &Rect, pal: u8) {
    for y in 0..i64::from(r.rows) {
        for x in 0..i64::from(r.width) {
            let first = 2 * (i64::from(r.off) + y * i64::from(r.from_step)) + i64::from(pal & 1);
            let at = if pal & 2 != 0 { first - x } else { first + x };
            let b = from[(at >> 1 & 0xffff) as usize];
            let pixel = if at & 1 == 0 { b >> 4 } else { b & 15 };
            if pixel != 0 {
                let at = i64::from(r.dst) + y * i64::from(r.to_step) + x;
                to[(at & 0xffff) as usize] = pal & 0xf0 | pixel;
            }
        }
    }
}

#[test]
fn packed_rectangles_match_the_reference() {
    let mut m = machine();
    for i in 0..0x10000 {
        m.cpu.bus.text_mut()[i] = ((i * 7) ^ (i >> 8)) as u8;
    }
    page(&mut m, 1).fill(0x11);
    for i in 0x3000..0x3100 {
        m.cpu.core.memory[i] = (i * 13) as u8;
    }
    for r in [
        rect(1, 0x2000, 2, 10 * 320 + 20, 16, 16).steps(8, 320),
        rect(1, 0x2078, 2, 10 * 320 + 20, 16, 16).steps(0xfff8, 320), // bottom row first
        rect(1, 0x2003, 3, 5, 9, 3).steps(8, 320),
        rect(1, 0x2003, 2, 5, 1, 1).steps(0, 0),
        rect(0, 0x3010, 2, 640, 7, 5).steps(4, 320),
        rect(1, 0xfffe, 2, 0xfffa, 12, 2).steps(8, 320), // both offsets wrap
        rect(1, 0x0001, 2, 100, 12, 2).steps(0xfffe, 320),
        rect(1, 0x0000, 2, 100, 12, 1).steps(0, 0),
        rect(1, 0x2000, 2, 0, 0, 16).steps(8, 320),
        rect(1, 0x2000, 2, 0, 16, 0).steps(8, 320),
    ] {
        for pal in [0, 1, 2, 3, 0x30, 0xf3, 0x5c] {
            let mut want = banks(&m);
            let from = match r.bank {
                0 => m.cpu.core.memory.clone(),
                n => want[usize::from(n) - 1].clone(),
            };
            packed_reference(&from, &mut want[usize::from(r.dbank) - 1], &r, pal);
            m.store(MM_PAL, pal);
            assert_eq!(r.run(&mut m, MM_RECT_PACK), MM_OK);
            assert!(banks(&m) == want, "{r:?}, MM_PAL {pal:02X}");
        }
    }
    assert_eq!(m.cpu.core.cycles, 0);
}

#[test]
fn packed_rectangles_by_example() {
    let mut m = machine();
    m.cpu.bus.text_mut()[0x2000..0x2002].copy_from_slice(&[0x12, 0x34]);
    for (off, pal, want) in [
        (0x2000, 0x30, &[0x31, 0x32][..]),
        (0x2000, 1, &[2, 3, 4]),
        (0x2001, 3, &[4, 3, 2, 1]),
    ] {
        m.store(MM_PAL, pal);
        rect(1, off, 2, 0, want.len() as u16, 1).run(&mut m, MM_RECT_PACK);
        assert_eq!(&page(&mut m, 1)[..want.len()], want, "MM_PAL {pal:02X}");
    }
}

#[test]
fn the_include_file_names_the_commands() {
    let mut m = run_timed(
        "
  LDA #1
  STA MMROWS
  LDA #3
  STA MMSSTR
  LDA #0
  STA MMSSTRH
  STA MMDSTR
  STA MMDSTRH
  LDA #$77
  STA MMKEY
  STA MMPAL
  LDA #MMMAINM
  STA $3000
  LDA #MMMAINF
  STA $3001
  LDA #MMRECT
  STA $3002
  LDA #MMRECTK
  STA $3003
  LDA #MMRECTP
  STA $3004
  BRK
",
    );
    assert_eq!(m.cpu.core.memory[0x3000..0x3005], [5, 6, 7, 8, 9]);
    assert_eq!(
        [MM_ROWS, MM_SSTR, MM_KEY, MM_PAL].map(|a| m.load(a)),
        [1, 3, 0x77, 0x77]
    );
}

#[test]
fn main_memory_is_the_ram_under_the_rom_when_it_is_mapped_in() {
    let mut m = machine();
    let rom = [0xd000_u16, 0xd001].map(|a| m.load(a));
    poke(&mut m, 0x3000, &[0x12, 0x34]);
    store_word(&mut m, MM_MAIN, 0x3000);
    store_word(&mut m, MM_DST, 0xd000);
    store_word(&mut m, MM_LEN, 2);
    m.store(MM_CMD, MM_MAIN_MOVE); // dropped
    m.store(HIGH_WRT_ON, 0);
    m.store(HIGH_RD_ON, 0);
    assert_eq!((m.load(0xd000), m.load(0xd001)), (0, 0));
    m.store(MM_CMD, MM_MAIN_MOVE);
    assert_eq!((m.load(0xd000), m.load(0xd001)), (0x12, 0x34));
    // Back into main memory, into a bank, and as a rectangle.
    store_word(&mut m, MM_MAIN, 0xd000);
    store_word(&mut m, MM_DST, 0x3100);
    m.store(MM_CMD, MM_MAIN_MOVE);
    assert_eq!(m.cpu.core.memory[0x3100..0x3102], [0x12, 0x34]);
    m.store(MM_BANK, 2);
    store_word(&mut m, MM_OFF, 0x0010);
    m.store(MM_CMD, MM_STASH);
    m.store(MM_BANK, 0);
    m.store(MM_DBANK, 2);
    store_word(&mut m, MM_OFF, 0xd000);
    store_word(&mut m, MM_DST, 0x0020);
    m.store(MM_ROWS, 1);
    m.store(MM_CMD, MM_RECT);
    let bank = m.cpu.bus.bank(2).unwrap();
    assert_eq!(
        (&bank[0x10..0x12], &bank[0x20..0x22]),
        (&[0x12, 0x34][..], &[0x12, 0x34][..])
    );
    m.store(HIGH_RD_OFF, 0);
    assert_eq!([0xd000_u16, 0xd001].map(|a| m.load(a)), rom);
    m.store(MM_CMD, MM_RECT);
    assert_eq!(m.cpu.bus.bank(2).unwrap()[0x20..0x22], rom);
}
