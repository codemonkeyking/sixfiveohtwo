/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {once} from "node:events";
import {Readable, Writable} from "node:stream";
import {describe, test} from "node:test";
import {main} from "../index.js";

function silentOutput() {
  return new Writable({
    write(chunk, encoding, callback) {
      callback();
      return Boolean(chunk || encoding);
    }
  });
}

async function runRepl(lines, isTTY) {
  const logs = [];
  const errors = [];
  const input = Readable.from(lines);
  input.isTTY = isTTY;
  const log = console.log;
  const error = console.error;
  console.log = function (message) {
    logs.push(String(message));
  };
  console.error = function (message) {
    errors.push(String(message));
  };
  try {
    const rl = main({
      input,
      output: silentOutput()
    });
    await once(rl, "close");
    return {errors, logs};
  } finally {
    console.log = log;
    console.error = error;
  }
}

describe("REPL", function () {
  test("prints the banner on a terminal and runs a hex line", async function () {
    const result = await runRepl(["A9 42\n"], true);

    assert.equal(
      result.logs[0],
      "6502 — enter hex bytes. LDA #oper is A9 <byte>."
    );
    assert.equal(result.logs[1], "A=$42 N=0 Z=0 PC=$0002 CYC=2");
  });

  test("prints state for an empty line and reports a bad byte", async function () {
    const result = await runRepl(["\n", "gg\n", "q\n"], false);

    assert.equal(result.logs[0], "A=$00 N=0 Z=0 PC=$0000 CYC=0");
    assert.deepEqual(result.errors, ["invalid byte: gg"]);
  });

  test("stops on q, quit, and exit", async function () {
    const q = await runRepl(["q\n"], false);
    const quit = await runRepl(["quit\n"], false);
    const exit = await runRepl(["exit\n"], false);

    assert.deepEqual(q.logs, []);
    assert.deepEqual(quit.logs, []);
    assert.deepEqual(exit.logs, []);
  });
});
