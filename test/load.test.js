/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu} from "../cpu.js";
import {loadAssembly, runAssembly} from "../load.js";

describe("loadAssembly", function () {
  test("assembles a host file into memory", function () {
    const cpu = createCpu();
    loadAssembly(cpu, new URL("./fixtures/load-lda.asm", import.meta.url));
    assert.equal(cpu.memory[0x0c00], 0xa9);
    assert.equal(cpu.memory[0x0c01], 0x42);
    assert.equal(cpu.a, 0);
  });
});

describe("runAssembly", function () {
  test("loads then GO from $0C00", function () {
    const cpu = createCpu();
    const result = runAssembly(
      cpu,
      new URL("./fixtures/load-lda.asm", import.meta.url)
    );
    assert.equal(result.stop, "rts");
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0);
  });
});
