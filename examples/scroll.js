/*jslint devel, indent2, long, node*/
import process from "node:process";
import {setTimeout as delay} from "node:timers/promises";
import {pathToFileURL} from "node:url";
import {createComputer} from "../computer.js";
import {callFromMemory, runFromMemory} from "../cpu.js";
import {clearTerminal, formatTextPage} from "../display.js";
import {loadAssembly} from "../load.js";

function show(cpu, output) {
  clearTerminal(output);
  output.write(formatTextPage(cpu) + "\n");
}

async function play(cpu, output) {
  let result = callFromMemory(cpu, 0x0c00);
  while (true) {
    show(cpu, output);
    if (result.stop === "rts") {
      return;
    }
    if (result.stop !== "brk") {
      throw new Error(`scroll demo stopped: ${result.stop}`);
    }
    await delay(50);
    result = runFromMemory(cpu, 0);
  }
}

async function main() {
  const cpu = createComputer();
  loadAssembly(cpu, new URL("./scroll.asm", import.meta.url));
  await play(cpu, process.stdout);
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(entry).href) {
  main();
}

export {play};
