/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {describe, test} from "node:test";
import {assemble} from "../assemble.js";
import {createComputer, jsrHosted, runHosted} from "../computer.js";
import {callFromMemory, createCpu} from "../cpu.js";

describe("createComputer", function () {
  test("loads CHROUT and leaves hardware vectors", function () {
    const cpu = createComputer();
    assert.equal(cpu.memory[0xffd2], 0x4c);
    assert.notEqual(cpu.memory[0xf000], 0);
    assert.notEqual(cpu.memory[0xfd0c], 0);
    assert.equal(cpu.memory[0xfffa], 0);
    assert.equal(cpu.memory[0x0c00], 0);
    assert.equal(cpu.memory[0xe000], 0);
    assert.equal(cpu.memory[0xe004], 170);
    assert.equal(cpu.memory[0xe040], 0);
  });

  test("CHROUT writes glyph and color at home", function () {
    const cpu = createComputer();
    assemble(
      cpu,
      "* = $0C00\nLDA #0\nSTA $24\nSTA $25\nLDA #$70\nSTA $26\n" +
      "LDA #$41\nJSR $FFD2\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0400], 0x41);
    assert.equal(cpu.memory[0xd800], 0x70);
    assert.equal(cpu.memory[0x24], 1);
  });

  test("CLS fills the page with spaces and homes the cursor", function () {
    const cpu = createComputer();
    cpu.memory[0x0400] = 0x41;
    cpu.memory[0x0b7f] = 0x42;
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0x24] = 7;
    cpu.memory[0x25] = 3;
    cpu.memory[0x26] = 0x70;
    assemble(cpu, "* = $0C00\nJSR $FFE7\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0400], 0x20);
    assert.equal(cpu.memory[0xd800], 0x70);
    assert.equal(cpu.memory[0x0b7f], 0x20);
    assert.equal(cpu.memory[0x0b80], 0xaa);
    assert.equal(cpu.memory[0x24], 0);
    assert.equal(cpu.memory[0x25], 0);
  });

  test("SCROLL copies row 1 to home and blanks the last row", function () {
    const cpu = createComputer();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0x0450] = 0x41;
    cpu.memory[0xd850] = 0x70;
    cpu.memory[0x0b30] = 0x42;
    cpu.memory[0xdf30] = 0x12;
    cpu.memory[0x26] = 0x07;
    assemble(cpu, "* = $0C00\nJSR $FFEA\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0400], 0x41);
    assert.equal(cpu.memory[0xd800], 0x70);
    assert.equal(cpu.memory[0x0b30], 0x20);
    assert.equal(cpu.memory[0xdf30], 0x07);
    assert.equal(cpu.memory[0x0b80], 0xaa);
  });

  test("RSCROLL copies home to row 1 and blanks the first row", function () {
    const cpu = createComputer();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0x0400] = 0x41;
    cpu.memory[0xd800] = 0x70;
    cpu.memory[0x0ae0] = 0x42;
    cpu.memory[0xdde0] = 0x12;
    cpu.memory[0x26] = 0x07;
    assemble(cpu, "* = $0C00\nJSR $FFD5\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0450], 0x41);
    assert.equal(cpu.memory[0xd850], 0x70);
    assert.equal(cpu.memory[0x0b30], 0x42);
    assert.equal(cpu.memory[0x0400], 0x20);
    assert.equal(cpu.memory[0xd800], 0x07);
    assert.equal(cpu.memory[0x0b80], 0xaa);
  });

  test("PLOT sets column and row", function () {
    const cpu = createComputer();
    assemble(
      cpu,
      "* = $0C00\nLDA #0\nSTA $24\nSTA $25\nLDX #$21\nLDY #$0B\n" +
      "JSR $FFED\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x24], 0x21);
    assert.equal(cpu.memory[0x25], 0x0b);
    assert.equal(cpu.memory[0x0400], 0);
  });

  test("SETCOL stores packed color", function () {
    const cpu = createComputer();
    cpu.memory[0x26] = 0;
    assemble(cpu, "* = $0C00\nLDA #$70\nJSR $FFD8\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x26], 0x70);
    assert.equal(cpu.memory[0x0400], 0);
  });

  test("GETCOL returns packed color", function () {
    const cpu = createComputer();
    cpu.memory[0x26] = 0x12;
    assemble(cpu, "* = $0C00\nJSR $FFDB\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.a, 0x12);
    assert.equal(cpu.memory[0x26], 0x12);
  });

  test("SETPAL writes one RGBA slot", function () {
    const cpu = createComputer();
    cpu.memory[0x0c00] = 0x11;
    cpu.memory[0x0c01] = 0x22;
    cpu.memory[0x0c02] = 0x33;
    cpu.memory[0x0c03] = 0x44;
    assemble(
      cpu,
      "* = $0C10\nLDA #0\nSTA $0A\nLDA #$0C\nSTA $0B\nLDX #1\n" +
      "JSR $FFDE\nRTS\n"
    );
    callFromMemory(cpu, 0x0c10);
    assert.equal(cpu.memory[0xe004], 0x11);
    assert.equal(cpu.memory[0xe005], 0x22);
    assert.equal(cpu.memory[0xe006], 0x33);
    assert.equal(cpu.memory[0xe007], 0x44);
    assert.equal(cpu.memory[0xe040], 0);
  });

  test("SETPAL leaves the table when the slot is 16", function () {
    const cpu = createComputer();
    cpu.memory[0xe000] = 0xaa;
    assemble(cpu, "* = $0C00\nLDX #$10\nJSR $FFDE\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0xe000], 0xaa);
  });

  test("GETPAL copies one RGBA slot", function () {
    const cpu = createComputer();
    cpu.memory[0xe000] = 0x01;
    cpu.memory[0xe001] = 0x02;
    cpu.memory[0xe002] = 0x03;
    cpu.memory[0xe003] = 0x04;
    assemble(
      cpu,
      "* = $0C20\nLDA #$10\nSTA $0A\nLDA #$0C\nSTA $0B\nLDX #0\n" +
      "JSR $FFE1\nRTS\n"
    );
    callFromMemory(cpu, 0x0c20);
    assert.equal(cpu.memory[0x0c10], 0x01);
    assert.equal(cpu.memory[0x0c11], 0x02);
    assert.equal(cpu.memory[0x0c12], 0x03);
    assert.equal(cpu.memory[0x0c13], 0x04);
  });

  test("PLOT leaves the cursor when the column is 80", function () {
    const cpu = createComputer();
    assemble(
      cpu,
      "* = $0C00\nLDA #5\nSTA $24\nLDA #6\nSTA $25\nLDX #$50\nLDY #$0B\n" +
      "JSR $FFED\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x24], 5);
    assert.equal(cpu.memory[0x25], 6);
  });

  test("CHROUT at row 24 scrolls then writes", function () {
    const cpu = createComputer();
    cpu.memory[0x0450] = 0x41;
    assemble(
      cpu,
      "* = $0C00\nLDA #0\nSTA $24\nLDA #24\nSTA $25\nLDA #$70\nSTA $26\n" +
      "LDA #$5A\nJSR $FFD2\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0400], 0x41);
    assert.equal(cpu.memory[0x0b30], 0x5a);
    assert.equal(cpu.memory[0x25], 0x17);
  });

  test("assembles an alternate kernal path", function () {
    const cpu = createComputer(
      new URL("./fixtures/alt-kernal.asm", import.meta.url)
    );
    assert.equal(cpu.memory[0xffd2], 0x60);
    assert.equal(cpu.memory[0xfffa], 0);
  });

  test("RDKEY returns the latched key and clears $27", function () {
    const cpu = createComputer();
    cpu.memory[0x27] = 0xc1;
    cpu.memory[0x0400] = 0x2e;
    assemble(cpu, "* = $0C00\nJSR $FD0C\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.a, 0x41);
    assert.equal(cpu.memory[0x27], 0);
    assert.equal(cpu.memory[0x0400], 0x2e);
  });

  test("RDKEY reads two host keys in order", function () {
    const cpu = createComputer();
    const keys = [0x41, 0x42];
    assemble(
      cpu,
      "* = $0C00\nJSR $FD0C\nSTA $0C10\nJSR $FD0C\nSTA $0C11\nRTS\n"
    );
    jsrHosted(cpu, 0x0c00, {
      readKey: function () {
        return keys.shift();
      }
    });
    assert.equal(cpu.memory[0x0c10], 0x41);
    assert.equal(cpu.memory[0x0c11], 0x42);
  });

  test("leaves preset vectors when kernal loads", function () {
    const cpu = createCpu();
    cpu.memory[0xfffa] = 0xaa;
    assemble(
      cpu,
      readFileSync(new URL("../rom/kernal.asm", import.meta.url), "utf8")
    );
    assert.notEqual(cpu.memory[0xfd0c], 0);
    assert.equal(cpu.memory[0xfffa], 0xaa);
  });

  test("monitor prompt and examine leave the line buffer", function () {
    const cpu = createComputer();
    cpu.memory[0x0010] = 0x42;
    const keys = [0x31, 0x30, 0x0d];
    cpu.pc = 0xf000;
    runHosted(cpu, 0xffff, {
      readKey: function () {
        return keys.shift();
      }
    });
    assert.equal(cpu.memory[0x0400], 0x2a);
    assert.equal(cpu.memory[0x0200], 0x31);
    assert.equal(cpu.memory[0x0201], 0x30);
  });

  test("a second command is read without resetting PC", function () {
    const cpu = createComputer();
    cpu.memory[0x0010] = 0x42;
    cpu.memory[0x0011] = 0x43;
    const keys = [0x31, 0x30, 0x0d, 0x31, 0x31, 0x0d];
    cpu.pc = 0xf000;
    const result = runHosted(cpu, 0xffff, {
      readKey: function () {
        return keys.shift();
      }
    });
    assert.equal(result.stop, "pause");
    assert.equal(cpu.pc, 0xfd0c);
    assert.equal(cpu.memory[0x0200], 0x31);
    assert.equal(cpu.memory[0x0201], 0x31);
  });

  test("empty RDKEY pause resumes without moving PC", function () {
    const cpu = createComputer();
    cpu.pc = 0xf000;
    const first = runHosted(cpu, 0xffff, {});
    assert.equal(first.stop, "pause");
    assert.equal(cpu.pc, 0xfd0c);
    const paused = cpu.pc;
    const keys = [0x31];
    const second = runHosted(cpu, 0xffff, {
      readKey: function () {
        return keys.shift();
      }
    });
    assert.equal(cpu.pc, paused);
    assert.equal(second.stop, "pause");
    assert.equal(cpu.memory[0x0200], 0x31);
  });

  test("monitor image ends before the kernal", function () {
    const cpu = createComputer();
    assert.equal(cpu.memory[0xf7f0], 0x60);
    assert.equal(cpu.memory[0xf800], 0x48);
    let last = 0xf000;
    let addr = 0xf000;
    while (addr < 0xf7f0) {
      if (cpu.memory[addr] !== 0) {
        last = addr;
      }
      addr += 1;
    }
    assert.equal(last <= 0xf7ef, true);
  });
});
