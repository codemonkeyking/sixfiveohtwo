/*jslint devel, indent2, long, node*/
import process from "node:process";
import {pathToFileURL} from "node:url";
import {createComputer} from "../computer.js";
import {loadAssembly} from "../load.js";
import {play} from "./scroll.js";

async function main() {
  const cpu = createComputer();
  loadAssembly(cpu, new URL("./rscroll.asm", import.meta.url));
  await play(cpu, process.stdout);
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(entry).href) {
  main();
}
