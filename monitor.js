/*jslint bitwise, indent2, long, node*/
import {formatState, parseHexBytes} from "./cpu.js";

const ROW_BYTES = 8;

function hexByte(value) {
  return value.toString(16).toUpperCase().padStart(2, "0");
}

function hexWord(value) {
  return value.toString(16).toUpperCase().padStart(4, "0");
}

function parseAddress(text) {
  let body = text.trim();
  if (body.startsWith("$")) {
    body = body.slice(1);
  }
  if (!(/^[0-9a-fA-F]{1,4}$/).test(body)) {
    return undefined;
  }
  return Number.parseInt(body, 16) & 0xffff;
}

function dumpRange(cpu, start, end) {
  const lines = [];
  let remaining;
  let addr = start;
  if (end >= start) {
    remaining = end - start + 1;
  } else {
    remaining = (0x10000 - start) + end + 1;
  }
  while (remaining > 0) {
    const count = (
      remaining < ROW_BYTES
      ? remaining
      : ROW_BYTES
    );
    const parts = [];
    const rowStart = addr;
    let i = 0;
    while (i < count) {
      parts.push(hexByte(cpu.memory[addr]));
      addr = (addr + 1) & 0xffff;
      i += 1;
    }
    lines.push(`$${hexWord(rowStart)}: ${parts.join(" ")}`);
    remaining -= count;
  }
  return lines;
}

function invalid(line) {
  return {
    error: new Error(`invalid command: ${line}`),
    lines: [],
    quit: false
  };
}

function ok(lines, quit) {
  return {
    error: undefined,
    lines,
    quit
  };
}

function handleLine(cpu, line) {
  const trimmed = String(line).trim();
  const lower = trimmed.toLowerCase();
  if (trimmed === "") {
    return ok([], false);
  }
  if (lower === "x" || lower === "q" || lower === "quit" || lower === "exit") {
    return ok([], true);
  }
  if (lower === "r") {
    return ok([formatState(cpu)], false);
  }
  const colon = trimmed.indexOf(":");
  if (colon >= 0) {
    const address = parseAddress(trimmed.slice(0, colon));
    const payload = trimmed.slice(colon + 1);
    if (address === undefined) {
      return invalid(trimmed);
    }
    const bytes = parseHexBytes(payload);
    if (bytes.length === 0) {
      return invalid(trimmed);
    }
    let addr = address;
    bytes.forEach(function (byte) {
      cpu.memory[addr] = byte;
      addr = (addr + 1) & 0xffff;
    });
    return ok([], false);
  }
  const dot = trimmed.indexOf(".");
  if (dot >= 0) {
    const start = parseAddress(trimmed.slice(0, dot));
    const end = parseAddress(trimmed.slice(dot + 1));
    if (start === undefined || end === undefined) {
      return invalid(trimmed);
    }
    return ok(dumpRange(cpu, start, end), false);
  }
  const address = parseAddress(trimmed);
  if (address === undefined) {
    return invalid(trimmed);
  }
  return ok(dumpRange(cpu, address, address), false);
}

export {handleLine};
