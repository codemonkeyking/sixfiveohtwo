/*jslint bitwise, indent2, long, node*/
import {readFileSync} from "node:fs";
import {assemble} from "./assemble.js";
import {callFromMemory, createCpu, runFromMemory} from "./cpu.js";
import {initPalette} from "./text.js";

const DEFAULT_KERNAL = new URL("./rom/kernal.asm", import.meta.url);
const DEFAULT_MONITOR = new URL("./rom/monitor.asm", import.meta.url);
const RDKEY = 0xfd0c;
const YIELD = 0xf7f0;
const HOST_LIMIT = 16777216;

function loadFirmware(cpu, kernalPath) {
  assemble(cpu, readFileSync(kernalPath || DEFAULT_KERNAL, "utf8"));
  assemble(cpu, readFileSync(DEFAULT_MONITOR, "utf8"));
}

function createComputer(kernalPath) {
  const cpu = createCpu();
  initPalette(cpu);
  loadFirmware(cpu, kernalPath);
  return cpu;
}

function hostPause(cpu) {
  if (cpu.pc === RDKEY && cpu.memory[0x27] === 0) {
    return true;
  }
  if (cpu.pc === YIELD && cpu.memory[0x28] !== 0) {
    return true;
  }
  return false;
}

function hostedOptions(options) {
  const settings = options || {};
  return {
    limit: (
      settings.limit === undefined
      ? HOST_LIMIT
      : settings.limit
    ),
    pause: function (cpu) {
      if (settings.trace) {
        settings.trace(cpu);
      }
      return hostPause(cpu);
    },
    readKey: settings.readKey
  };
}

function fillKey(cpu, readKey) {
  if (!readKey) {
    return false;
  }
  const key = readKey();
  if (key === undefined) {
    return false;
  }
  cpu.memory[0x27] = (key | 0x80) & 0xff;
  return true;
}

function runHosted(cpu, resume, options) {
  const settings = hostedOptions(options);
  let result = runFromMemory(cpu, resume, settings);
  while (
    result.stop === "pause"
    && cpu.pc === RDKEY
    && cpu.memory[0x27] === 0
    && fillKey(cpu, settings.readKey)
  ) {
    result = runFromMemory(cpu, resume, settings);
  }
  return result;
}

function jsrHosted(cpu, addr, options) {
  const resume = cpu.pc;
  const settings = hostedOptions(options);
  const result = callFromMemory(cpu, addr, settings);
  if (result.stop !== "pause") {
    return result;
  }
  if (cpu.pc === RDKEY && cpu.memory[0x27] === 0 && fillKey(cpu, settings.readKey)) {
    return runHosted(cpu, resume, options);
  }
  return result;
}

export {createComputer, jsrHosted, loadFirmware, runHosted};
