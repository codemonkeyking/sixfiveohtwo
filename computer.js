/*jslint indent2, long, node*/
import {readFileSync} from "node:fs";
import {assemble} from "./assemble.js";
import {createCpu} from "./cpu.js";
import {initPalette} from "./text.js";

const DEFAULT_KERNAL = new URL("./rom/kernal.asm", import.meta.url);

function createComputer(kernalPath) {
  const cpu = createCpu();
  initPalette(cpu);
  assemble(cpu, readFileSync(kernalPath || DEFAULT_KERNAL, "utf8"));
  return cpu;
}

export {createComputer};
