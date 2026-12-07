import assert from "node:assert/strict";
import { Given, Then, When } from "@cucumber/cucumber";
import { createCpu, executeBytes, parseHexBytes } from "../../cpu.js";

Given("a reset processor", function () {
  this.cpu = createCpu();
});

When("I execute the hex bytes {string}", function (hex) {
  executeBytes(this.cpu, parseHexBytes(hex));
});

Then(/^the accumulator is \$([0-9A-Fa-f]{2})$/, function (hex) {
  assert.equal(this.cpu.a, Number.parseInt(hex, 16));
});

Then(/^memory \$([0-9A-Fa-f]{4}) is \$([0-9A-Fa-f]{2})$/, function (address, value) {
  assert.equal(this.cpu.memory[Number.parseInt(address, 16)], Number.parseInt(value, 16));
});

Then("the cycle total is {int}", function (total) {
  assert.equal(this.cpu.cycles, total);
});
