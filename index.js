import readline from "node:readline";
import { createCpu, executeBytes, formatState, parseHexBytes } from "./cpu.js";

function main() {
  const cpu = createCpu();
  const rl = readline.createInterface({
    input: process.stdin,
    output: process.stdout,
    prompt: "> ",
  });

  if (process.stdin.isTTY) {
    console.log("6502 — enter hex bytes. LDA #oper is A9 <byte>.");
  }

  rl.prompt();
  rl.on("line", (line) => {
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
}

main();
