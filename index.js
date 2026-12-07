/*jslint devel, indent2, long, node*/
import readline from "node:readline";
import {pathToFileURL} from "node:url";
import {createCpu, executeBytes, formatState, parseHexBytes} from "./cpu.js";

function main(options) {
  const settings = options || {};
  const input = settings.input || process.stdin;
  const output = settings.output || process.stdout;
  const cpu = createCpu();
  const rl = readline.createInterface({
    input,
    output,
    prompt: "> "
  });

  if (input.isTTY) {
    console.log("6502 — enter hex bytes. LDA #oper is A9 <byte>.");
  }

  rl.prompt();
  rl.on("line", function (line) {
    const trimmed = line.trim();
    if (trimmed === "q" || trimmed === "quit" || trimmed === "exit") {
      rl.close();
      return;
    }
    try {
      if (trimmed.length > 0) {
        executeBytes(cpu, parseHexBytes(trimmed));
      }
      console.log(formatState(cpu));
    } catch (error) {
      console.error(error.message);
    }
    rl.prompt();
  });
  return rl;
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(entry).href) {
  main();
}

export {main};
