/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {once} from "node:events";
import {Readable, Writable} from "node:stream";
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
  const errors = [];
  const input = Readable.from(lines);
  input.isTTY = isTTY;
  const output = capturingOutput();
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
      output
    });
    await once(rl, "close");
    return {errors, logs, output: output.text()};
  } finally {
    console.log = log;
    console.error = error;
  }
}

describe("monitor session", function () {
  test("prints the monitor prompt on a terminal", async function () {
    const result = await runSession(["X\n"], true);

    assert.equal(result.logs[0], "6502 monitor");
    assert.equal(result.output.includes("* "), true);
  });

  test("rejects A9 42 without changing processor state", async function () {
    const result = await runSession(["A9 42\n", "R\n", "X\n"], false);

    assert.deepEqual(result.errors, ["invalid command: A9 42"]);
    assert.deepEqual(result.logs, ["A=$00 N=0 Z=0 PC=$0000 CYC=0"]);
  });

  test("prints registers for R and stops on X", async function () {
    const result = await runSession(["R\n", "X\n"], false);

    assert.deepEqual(result.logs, ["A=$00 N=0 Z=0 PC=$0000 CYC=0"]);
    assert.deepEqual(result.errors, []);
  });
});
