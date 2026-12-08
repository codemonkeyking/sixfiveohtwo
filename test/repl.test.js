/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {once} from "node:events";
import {PassThrough, Readable, Writable} from "node:stream";
import {setTimeout as delay} from "node:timers/promises";
import {describe, test} from "node:test";
import {main} from "../index.js";

function capturingOutput() {
  const chunks = [];
  const output = new Writable({
    write(chunk, encoding, callback) {
      chunks.push(String(chunk));
      callback();
      return Boolean(chunk || encoding);
    }
  });
  output.text = function () {
    return chunks.join("");
  };
  return output;
}

async function runSession(lines, isTTY) {
  const logs = [];
  const input = Readable.from(lines);
  input.isTTY = isTTY;
  const output = capturingOutput();
  const log = console.log;
  console.log = function (message) {
    logs.push(String(message));
  };
  try {
    const session = main({
      input,
      output
    });
    await once(session, "close");
    return {logs, output: output.text()};
  } finally {
    console.log = log;
  }
}

describe("monitor session", function () {
  test("prints the monitor prompt on a terminal", async function () {
    const result = await runSession(["X\n"], true);

    assert.equal(result.logs[0], "6502 monitor");
    assert.equal(result.output.includes("*"), true);
  });

  test("rejects A9 42 without changing processor state", async function () {
    const result = await runSession(["A9 42\n", "R\n", "X\n"], false);

    assert.equal(result.output.includes("invalid command: A9 42"), true);
    assert.equal(result.output.includes("A=$00 N=0 Z=0 PC=$0000 CYC=0"), true);
    assert.equal(result.output.includes("A=$42"), false);
  });

  test("GO CLS then CHROUT returns to the prompt", async function () {
    const result = await runSession([
      "C00: 20 E7 FF A9 4A 20 D2 FF 60\n",
      "G C00\n",
      "X\n"
    ], false);

    assert.equal(result.output.includes("A=$01 N=1 Z=0 PC=$0000 CYC=109804"), true);
    assert.equal(result.output.includes("unimplemented"), false);
  });

  test("SIGINT during GO returns to the monitor", async function () {
    const input = new PassThrough();
    const output = capturingOutput();
    const session = main({
      input,
      output
    });
    const closed = once(session, "close");
    input.write("C00: 4C 00 0C\n");
    input.write("G C00\n");
    await delay(20);
    session.interrupt();
    await delay(20);
    assert.equal(output.text().includes("break"), true);
    input.write("X\n");
    await closed;
  });

  test("prints registers for R and stops on X", async function () {
    const result = await runSession(["R\n", "X\n"], false);

    assert.equal(result.output.includes("A=$00 N=0 Z=0 PC=$0000 CYC=0"), true);
    assert.equal(result.output.includes("invalid command"), false);
  });

  test("X ends the session without closing stdin", async function () {
    const input = new PassThrough();
    const output = capturingOutput();
    const session = main({
      input,
      output
    });
    const closed = once(session, "close");
    input.write("X\n");
    await closed;
    assert.equal(output.text().includes("*"), true);
  });
});
