/*jslint devel, indent2, long, node*/
import readline from "node:readline";
import {pathToFileURL} from "node:url";
import {createCpu} from "./cpu.js";
import {handleLine} from "./monitor.js";

function main(options) {
  const settings = options || {};
  const input = settings.input || process.stdin;
  const output = settings.output || process.stdout;
  const cpu = createCpu();
  const rl = readline.createInterface({
    input,
    output,
    prompt: "* "
  });

  if (input.isTTY) {
    console.log("6502 monitor");
  }

  rl.prompt();
  rl.on("line", function (line) {
    try {
      const result = handleLine(cpu, line);
      if (result.quit) {
        rl.close();
        return;
      }
      if (result.error) {
        console.error(result.error.message);
      } else {
        result.lines.forEach(function (text) {
          console.log(text);
        });
      }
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
