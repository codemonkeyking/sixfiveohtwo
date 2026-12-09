/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {describe, test} from "node:test";
import {createComputer, jsrHosted, runHosted} from "../computer.js";
import {play as playHost} from "../examples/ttt.js";
import {loadAssembly} from "../load.js";

const CELL = [
  0,
  0x06f3,
  0x06f7,
  0x06fb,
  0x0793,
  0x0797,
  0x079b,
  0x0833,
  0x0837,
  0x083b
];
const BAR = 0x06f5;

function loadTtt(cpu) {
  loadAssembly(cpu, new URL("../examples/ttt.asm", import.meta.url));
}

function play(cpu, keys) {
  const queue = keys.slice();
  return jsrHosted(cpu, 0x0c00, {
    readKey: function () {
      return queue.shift();
    }
  });
}

function sendKeys(cpu, keys) {
  const queue = keys.slice();
  return runHosted(cpu, 0, {
    readKey: function () {
      return queue.shift();
    }
  });
}

function cellGlyph(cpu, n) {
  return cpu.memory[CELL[n]];
}

function oCells(cpu) {
  const found = [];
  let n = 1;
  while (n <= 9) {
    if (cellGlyph(cpu, n) === 0x4f) {
      found.push(n);
    }
    n += 1;
  }
  return found;
}

function pageHas(cpu, text) {
  const bytes = [];
  let i = 0;
  while (i < text.length) {
    bytes.push(text.charCodeAt(i));
    i += 1;
  }
  i = 0x0400;
  while (i < 0x0b80 - bytes.length) {
    let ok = true;
    let j = 0;
    while (j < bytes.length) {
      if (cpu.memory[i + j] !== bytes[j]) {
        ok = false;
        break;
      }
      j += 1;
    }
    if (ok) {
      return true;
    }
    i += 1;
  }
  return false;
}

describe("RND", function () {
  test("two JSRs from the same seed match and leave glyphs", function () {
    const cpu = createComputer();
    cpu.memory[0x0c] = 1;
    cpu.memory[0x0d] = 0;
    cpu.memory[0x0400] = 0;
    const first = jsrHosted(cpu, 0xffe4);
    const a1 = cpu.a;
    const after = cpu.memory[0x0c] + cpu.memory[0x0d] * 256;
    cpu.memory[0x0c] = 1;
    cpu.memory[0x0d] = 0;
    const second = jsrHosted(cpu, 0xffe4);
    assert.equal(first.stop, "rts");
    assert.equal(second.stop, "rts");
    assert.equal(cpu.a, a1);
    assert.notEqual(after, 1);
    assert.equal(cpu.memory[0x0400], 0);
  });
});

describe("tic-tac-toe", function () {
  test("source uses RDKEY and RND", function () {
    const source = readFileSync(
      new URL("../examples/ttt.asm", import.meta.url),
      "utf8"
    );
    assert.match(source, /RDKEY = \$FD0C/);
    assert.match(source, /RANDOM = \$FFE4/);
    assert.match(source, /JSR RDKEY/);
    assert.match(source, /JSR RANDOM/);
    assert.match(source, /X/);
    assert.match(source, /O/);
  });

  test("host play feeds one stdin key per RDKEY pause", async function () {
    const cpu = createComputer();
    loadTtt(cpu);
    const sink = {
      write: function () {
        return true;
      }
    };
    let picked = 0;
    await playHost(cpu, sink, function () {
      if (picked !== 0) {
        return undefined;
      }
      let n = 1;
      while (n <= 9) {
        if (cellGlyph(cpu, n) !== 0x4f && cellGlyph(cpu, n) !== 0x58) {
          picked = n;
          return 0x30 + n;
        }
        n += 1;
      }
      return undefined;
    });
    assert.notEqual(picked, 0);
    assert.equal(cellGlyph(cpu, picked), 0x58);
  });

  test("opens with a pause, title, score, and at most one O", function () {
    const cpu = createComputer();
    loadTtt(cpu);
    const result = play(cpu, []);
    const os = oCells(cpu);
    assert.equal(result.stop, "pause");
    assert.equal(cpu.pc, 0xfd0c);
    assert.ok(os.length <= 1);
    assert.equal(cpu.memory[BAR], 0x7c);
    assert.equal(cpu.memory[0x046f], 0x45);
    assert.equal(true, pageHas(cpu, "X:"));
    assert.equal(true, pageHas(cpu, "O:"));
    if (os.length === 0) {
      assert.equal(true, pageHas(cpu, "X STARTS"));
    }
    if (os.length === 1) {
      assert.equal(cpu.memory[CELL[os[0]] - 0x0400 + 0xd800], 0xb0);
    }
  });

  test("a digit on an empty cell writes X", function () {
    const cpu = createComputer();
    loadTtt(cpu);
    play(cpu, []);
    let n = 1;
    while (n <= 9 && cellGlyph(cpu, n) === 0x4f) {
      n += 1;
    }
    sendKeys(cpu, [0x30 + n]);
    assert.equal(cellGlyph(cpu, n), 0x58);
    assert.equal(cpu.memory[CELL[n] - 0x0400 + 0xd800], 0x10);
  });

  test("occupied cell is ignored", function () {
    const cpu = createComputer();
    loadTtt(cpu);
    play(cpu, []);
    if (oCells(cpu).length === 0) {
      sendKeys(cpu, [0x31]);
    }
    const taken = oCells(cpu)[0];
    const before = cellGlyph(cpu, taken);
    const result = sendKeys(cpu, [0x30 + taken]);
    assert.equal(cellGlyph(cpu, taken), before);
    assert.equal(result.stop, "pause");
    assert.equal(cpu.pc, 0xfd0c);
  });

  test("computer blocks two X in a row", function () {
    const cpu = createComputer();
    loadTtt(cpu);
    cpu.memory[0x10] = 1;
    cpu.memory[0x11] = 1;
    cpu.memory[0x12] = 0;
    cpu.memory[0x13] = 0;
    cpu.memory[0x14] = 2;
    cpu.memory[0x15] = 0;
    cpu.memory[0x16] = 0;
    cpu.memory[0x17] = 0;
    cpu.memory[0x18] = 0;
    const result = jsrHosted(cpu, 0x0c03);
    assert.equal(result.stop, "rts");
    assert.equal(cpu.memory[0x12], 2);
  });

  test("a filled board with no line names a draw and RTS", function () {
    const cpu = createComputer();
    loadTtt(cpu);
    cpu.memory[0x10] = 1;
    cpu.memory[0x11] = 2;
    cpu.memory[0x12] = 1;
    cpu.memory[0x13] = 1;
    cpu.memory[0x14] = 2;
    cpu.memory[0x15] = 2;
    cpu.memory[0x16] = 2;
    cpu.memory[0x17] = 1;
    cpu.memory[0x18] = 1;
    const result = jsrHosted(cpu, 0x0c06, {
      readKey: function () {
        return 0x4e;
      }
    });
    assert.equal(result.stop, "rts");
    assert.equal(cpu.memory[CELL[1]], 0x58);
    let i = 0x0400;
    let found = false;
    while (i < 0x0b80) {
      if (
        cpu.memory[i] === 0x44
        && cpu.memory[i + 1] === 0x52
        && cpu.memory[i + 2] === 0x41
        && cpu.memory[i + 3] === 0x57
      ) {
        found = true;
        break;
      }
      i += 1;
    }
    assert.equal(found, true);
  });

  test("n after a draw returns", function () {
    const cpu = createComputer();
    loadTtt(cpu);
    cpu.memory[0x10] = 1;
    cpu.memory[0x11] = 2;
    cpu.memory[0x12] = 1;
    cpu.memory[0x13] = 1;
    cpu.memory[0x14] = 2;
    cpu.memory[0x15] = 2;
    cpu.memory[0x16] = 2;
    cpu.memory[0x17] = 1;
    cpu.memory[0x18] = 1;
    const result = jsrHosted(cpu, 0x0c06, {
      readKey: function () {
        return 0x6e;
      }
    });
    assert.equal(result.stop, "rts");
  });

  test("Y after a draw starts a new game", function () {
    const cpu = createComputer();
    loadTtt(cpu);
    cpu.memory[0x10] = 1;
    cpu.memory[0x11] = 2;
    cpu.memory[0x12] = 1;
    cpu.memory[0x13] = 1;
    cpu.memory[0x14] = 2;
    cpu.memory[0x15] = 2;
    cpu.memory[0x16] = 2;
    cpu.memory[0x17] = 1;
    cpu.memory[0x18] = 1;
    let pending = 0x79;
    const result = jsrHosted(cpu, 0x0c06, {
      readKey: function () {
        const key = pending;
        pending = undefined;
        return key;
      }
    });
    assert.equal(result.stop, "pause");
    assert.equal(cpu.pc, 0xfd0c);
    assert.ok(oCells(cpu).length <= 1);
  });

  test("an X win adds to the X total", function () {
    const cpu = createComputer();
    loadTtt(cpu);
    cpu.memory[0x10] = 1;
    cpu.memory[0x11] = 1;
    cpu.memory[0x12] = 1;
    cpu.memory[0x13] = 2;
    cpu.memory[0x14] = 2;
    jsrHosted(cpu, 0x0c06, {
      readKey: function () {
        return 0x4e;
      }
    });
    assert.equal(cpu.memory[0x0e], 1);
    assert.equal(cpu.memory[0x0f], 0);
  });
});
