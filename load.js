/*jslint indent2, long, node*/
import {readFileSync} from "node:fs";
import {assemble} from "./assemble.js";
import {callFromMemory} from "./cpu.js";

const PROGRAM_LOAD = 0x0c00;

function loadAssembly(cpu, path) {
  assemble(cpu, readFileSync(path, "utf8"));
}

function runAssembly(cpu, path, addr) {
  loadAssembly(cpu, path);
  const origin = (
    addr === undefined
    ? PROGRAM_LOAD
    : addr
  );
  return callFromMemory(cpu, origin);
}

export {PROGRAM_LOAD, loadAssembly, runAssembly};
