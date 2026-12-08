/*jslint devel, indent2, long, node*/
import {pathToFileURL} from "node:url";
import {createComputer} from "../computer.js";
import {formatTextPage} from "../display.js";
import {runAssembly} from "../load.js";

function writeLorem(cpu) {
  runAssembly(cpu, new URL("./lorem.asm", import.meta.url));
}

function main() {
  const cpu = createComputer();
  writeLorem(cpu);
  console.log(formatTextPage(cpu));
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(entry).href) {
  main();
}

export {writeLorem};
