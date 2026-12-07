/*jslint indent2, long, node, this*/
import assert from "node:assert/strict";
import {Given, Then, When} from "@cucumber/cucumber";
import {createCpu, executeBytes, parseHexBytes} from "../../cpu.js";

const given = Given;
const then = Then;
const when = When;

given("a reset processor", function () {
  this.cpu = createCpu();
});

when("I execute the hex bytes {string}", function (hex) {
  executeBytes(this.cpu, parseHexBytes(hex));
});

then(/^the accumulator is \$([0-9A-Fa-f]{2})$/, function (hex) {
  assert.equal(this.cpu.a, Number.parseInt(hex, 16));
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
