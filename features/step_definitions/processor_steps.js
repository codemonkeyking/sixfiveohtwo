/*jslint indent2, long, node, this*/
import assert from "node:assert/strict";
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {After, Given, Then, When} from "@cucumber/cucumber";
import {createCpu, executeBytes, parseHexBytes} from "../../cpu.js";
import {handleLine} from "../../monitor.js";

const after = After;
const given = Given;
const then = Then;
const when = When;

given("a reset processor", function () {
  this.cpu = createCpu();
});

given(/^I poke \$([0-9A-Fa-f]{2}) into memory \$([0-9A-Fa-f]{4})$/, function (value, address) {
  this.cpu.memory[Number.parseInt(address, 16)] = Number.parseInt(
    value,
    16
  );
});

when("I execute the hex bytes {string}", function (hex) {
  executeBytes(this.cpu, parseHexBytes(hex));
});

then(/^the accumulator is \$([0-9A-Fa-f]{2})$/, function (hex) {
  assert.equal(this.cpu.a, Number.parseInt(hex, 16));
});

then(/^X is \$([0-9A-Fa-f]{2})$/, function (hex) {
  assert.equal(this.cpu.x, Number.parseInt(hex, 16));
});

then(/^Y is \$([0-9A-Fa-f]{2})$/, function (hex) {
  assert.equal(this.cpu.y, Number.parseInt(hex, 16));
});

then(/^memory \$([0-9A-Fa-f]{4}) is \$([0-9A-Fa-f]{2})$/, function (address, value) {
  const memory = this.cpu.memory;
  assert.equal(
    memory[Number.parseInt(address, 16)],
    Number.parseInt(value, 16)
  );
});

then("the cycle total is {int}", function (total) {
  assert.equal(this.cpu.cycles, total);
});

when("I enter the monitor command {string}", function (line) {
  this.monitor = handleLine(this.cpu, line);
});

given("the operator entered {string}", function (line) {
  this.monitor = handleLine(this.cpu, line);
});

when("the operator enters an empty line", function () {
  this.monitor = handleLine(this.cpu, "");
});

then("the monitor is at the * prompt", function () {
  assert.equal(this.cpu.memory[0x1f], 0);
});

then("the monitor output is {string}", function (text) {
  assert.equal(this.monitor.lines.join("\n"), text.split("\\n").join("\n"));
});

then(/^the program counter is \$([0-9A-Fa-f]{4})$/, function (hex) {
  assert.equal(this.cpu.pc, Number.parseInt(hex, 16));
});

then("the monitor reports {string}", function (text) {
  assert.equal(this.monitor.error.message, text);
});

then("the monitor reports an error", function () {
  assert.notEqual(this.monitor.error, undefined);
});

function workspaceFile(world, name) {
  return join(world.fileDir, name);
}

given("a file workspace", function () {
  this.fileDir = mkdtempSync(join(tmpdir(), "sixtyfiveohtwo-"));
});

given("I write hex {string} to {string}", function (hex, name) {
  writeFileSync(
    workspaceFile(this, name),
    Buffer.from(parseHexBytes(hex))
  );
});

when("I save {string} to {string}", function (range, name) {
  this.monitor = handleLine(
    this.cpu,
    `S ${range} ${workspaceFile(this, name)}`
  );
});

when("I load {string} from {string}", function (addr, name) {
  this.monitor = handleLine(
    this.cpu,
    `L ${addr} ${workspaceFile(this, name)}`
  );
});

then("the file {string} holds hex {string}", function (name, hex) {
  assert.deepEqual(
    Array.from(readFileSync(workspaceFile(this, name))),
    parseHexBytes(hex)
  );
});

after(function () {
  if (this.fileDir) {
    rmSync(this.fileDir, {force: true, recursive: true});
  }
});
