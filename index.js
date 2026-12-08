/*jslint devel, indent2, long, node*/
import {pathToFileURL} from "node:url";
import {createComputer} from "./computer.js";
import {startSession} from "./monitor.js";

function main(options) {
  const settings = options || {};
  const input = settings.input || process.stdin;
  const output = settings.output || process.stdout;
  const cpu = createComputer();
  if (input.isTTY) {
    console.log("6502 monitor");
  }
  const session = startSession(cpu, {
    input,
    output
  });
  if (input === process.stdin) {
    session.on("close", function () {
      setImmediate(function () {
        process.exit(0);
      });
    });
  }
  return session;
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(entry).href) {
  main();
}

export {main};
