/*jslint bitwise, devel, indent2, long, node*/
import process from "node:process";
import {pathToFileURL} from "node:url";
import {createComputer, jsrHosted, runHosted} from "../computer.js";
import {clearTerminal, formatTextPage} from "../display.js";
import {loadAssembly} from "../load.js";

function show(cpu, output) {
  clearTerminal(output);
  output.write(formatTextPage(cpu) + "\n");
}

function keyByte(chunk) {
  if (typeof chunk === "string") {
    return chunk.charCodeAt(0) & 0xff;
  }
  return chunk[0];
}

async function play(cpu, output, nextKey) {
  const resume = cpu.pc;
  let result = jsrHosted(cpu, 0x0c00, {});
  while (result.stop === "pause") {
    show(cpu, output);
    const key = await nextKey();
    if (key === undefined || key === 3) {
      return result;
    }
    let pending = key;
    result = runHosted(cpu, resume, {
      readKey: function () {
        const given = pending;
        pending = undefined;
        return given;
      }
    });
  }
  show(cpu, output);
  return result;
}

function waitStdinKey(input) {
  return new Promise(function (resolve) {
    input.once("data", function (chunk) {
      resolve(keyByte(chunk));
    });
  });
}

async function main() {
  const cpu = createComputer();
  loadAssembly(cpu, new URL("./ttt.asm", import.meta.url));
  const input = process.stdin;
  if (input.isTTY && typeof input.setRawMode === "function") {
    input.setRawMode(true);
  }
  if (typeof input.resume === "function") {
    input.resume();
  }
  await play(cpu, process.stdout, function () {
    return waitStdinKey(input);
  });
  if (input.isTTY && typeof input.setRawMode === "function") {
    input.setRawMode(false);
  }
  if (typeof input.pause === "function") {
    input.pause();
  }
  process.exit(0);
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(entry).href) {
  main();
}

export {play};
