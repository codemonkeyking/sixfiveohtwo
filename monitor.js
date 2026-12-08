/*jslint bitwise, indent2, long, node*/
import {readFileSync, writeFileSync} from "node:fs";
import {loadFirmware, runHosted} from "./computer.js";
import {callFromMemory, formatState} from "./cpu.js";
import {initPalette} from "./text.js";

const MON = 0xf000;
const YIELD = 0xf7f0;
const COUT = 0xfded;
const CHROUT = 0xffd2;
const HOST_LIMIT = 16777216;

function hexByte(value) {
  return value.toString(16).toUpperCase().padStart(2, "0");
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

function rangeLength(start, end) {
  if (end >= start) {
    return end - start + 1;
  }
  return (0x10000 - start) + end + 1;
}

function copyRange(cpu, start, end) {
  const length = rangeLength(start, end);
  const bytes = new Uint8Array(length);
  let addr = start;
  let i = 0;
  while (i < length) {
    bytes[i] = cpu.memory[addr];
    addr = (addr + 1) & 0xffff;
    i += 1;
  }
  return bytes;
}

function pokeBytes(cpu, addr, bytes) {
  let at = addr;
  bytes.forEach(function (byte) {
    cpu.memory[at] = byte;
    at = (at + 1) & 0xffff;
  });
}

function restAfterCommand(trimmed) {
  const space = trimmed.search(/\s/);
  if (space < 0) {
    return "";
  }
  return trimmed.slice(space + 1).trim();
}

function splitToken(text) {
  const space = text.search(/\s/);
  if (space < 0) {
    return {
      rest: "",
      token: text
    };
  }
  return {
    rest: text.slice(space + 1).trim(),
    token: text.slice(0, space)
  };
}

function ioError(error) {
  return {
    error,
    lines: [],
    quit: false
  };
}

function snapshot(cpu) {
  return {
    a: cpu.a,
    c: cpu.c,
    cycles: cpu.cycles,
    d: cpu.d,
    i: cpu.i,
    n: cpu.n,
    pc: cpu.pc,
    s: cpu.s,
    v: cpu.v,
    x: cpu.x,
    y: cpu.y,
    z: cpu.z
  };
}

function restore(cpu, shadow) {
  cpu.a = shadow.a;
  cpu.c = shadow.c;
  cpu.cycles = shadow.cycles;
  cpu.d = shadow.d;
  cpu.i = shadow.i;
  cpu.n = shadow.n;
  cpu.pc = shadow.pc;
  cpu.s = shadow.s;
  cpu.v = shadow.v;
  cpu.x = shadow.x;
  cpu.y = shadow.y;
  cpu.z = shadow.z;
}

function writeShadow(cpu, shadow) {
  cpu.memory[0x2f] = shadow.a & 0xff;
  cpu.memory[0x30] = (
    shadow.n
    ? 1
    : 0
  );
  cpu.memory[0x31] = (
    shadow.z
    ? 1
    : 0
  );
  cpu.memory[0x32] = shadow.pc & 0xff;
  cpu.memory[0x33] = (shadow.pc >> 8) & 0xff;
  cpu.memory[0x34] = shadow.cycles & 0xff;
  cpu.memory[0x35] = (shadow.cycles >> 8) & 0xff;
  cpu.memory[0x36] = (shadow.cycles >> 16) & 0xff;
}

function ensureFirmware(cpu) {
  if (cpu.memory[0xfd0c] !== 0) {
    return;
  }
  initPalette(cpu);
  loadFirmware(cpu);
}

function queueKeys(line) {
  const keys = [];
  const text = String(line);
  let i = 0;
  while (i < text.length) {
    keys.push(text.charCodeAt(i) & 0x7f);
    i += 1;
  }
  keys.push(0x0d);
  return keys;
}

function splitOutput(chars) {
  const lines = [];
  let current = "";
  chars.forEach(function (code) {
    if (code === 0x0d || code === 0x0a) {
      lines.push(current);
      current = "";
      return;
    }
    current += String.fromCharCode(code);
  });
  if (current !== "") {
    lines.push(current);
  }
  return lines;
}

function classifyOutput(raw, command) {
  const kept = [];
  let skippedEcho = command === "";
  raw.forEach(function (line) {
    if (line === "*") {
      return;
    }
    if (!skippedEcho && line === command) {
      skippedEcho = true;
      return;
    }
    if (!skippedEcho && line === "") {
      return;
    }
    kept.push(line);
  });
  let error;
  const lines = [];
  kept.forEach(function (line) {
    if (line.startsWith("invalid command:")) {
      error = new Error(line);
      return;
    }
    if (line === "BRK stopped execution") {
      error = new Error(line);
      return;
    }
    if (line.startsWith("unimplemented opcode $")) {
      error = new Error(line);
      return;
    }
    if (line !== "") {
      lines.push(line);
    }
  });
  return {error, lines};
}

function wordAt(cpu, addr) {
  return cpu.memory[addr] | (cpu.memory[addr + 1] << 8);
}

function pullWord(cpu) {
  cpu.s = (cpu.s + 1) & 0xff;
  const low = cpu.memory[0x0100 + cpu.s];
  cpu.s = (cpu.s + 1) & 0xff;
  const high = cpu.memory[0x0100 + cpu.s];
  return ((high << 8) | low) & 0xffff;
}

function serviceGo(cpu, shadow) {
  const addr = wordAt(cpu, 0x29);
  const monS = cpu.s;
  restore(cpu, shadow);
  const result = callFromMemory(cpu, addr);
  shadow.a = cpu.a;
  shadow.c = cpu.c;
  shadow.cycles = cpu.cycles;
  shadow.d = cpu.d;
  shadow.i = cpu.i;
  shadow.n = cpu.n;
  shadow.pc = cpu.pc;
  shadow.s = cpu.s;
  shadow.v = cpu.v;
  shadow.x = cpu.x;
  shadow.y = cpu.y;
  shadow.z = cpu.z;
  cpu.s = monS;
  cpu.pc = (pullWord(cpu) + 1) & 0xffff;
  cpu.memory[0x28] = 0;
  let goStop = 0;
  if (result.stop === "brk") {
    goStop = 1;
  }
  if (result.stop === "unknown") {
    goStop = 2;
  }
  cpu.memory[0x2d] = goStop;
  cpu.memory[0x2e] = (
    result.opcode === undefined
    ? 0
    : result.opcode
  );
  writeShadow(cpu, shadow);
  return result;
}

function serviceSave(cpu, line) {
  const parts = splitToken(restAfterCommand(line));
  const dot = parts.token.indexOf(".");
  const start = parseAddress(parts.token.slice(0, dot));
  const end = parseAddress(parts.token.slice(dot + 1));
  writeFileSync(parts.rest, copyRange(cpu, start, end));
}

function serviceLoad(cpu, line) {
  const parts = splitToken(restAfterCommand(line));
  const address = parseAddress(parts.token);
  const bytes = readFileSync(parts.rest);
  if (bytes.length === 0) {
    throw new Error(`invalid command: ${line}`);
  }
  pokeBytes(cpu, address, bytes);
}

function handleLine(cpu, line) {
  const trimmed = String(line).trim();
  const shadow = snapshot(cpu);
  ensureFirmware(cpu);
  writeShadow(cpu, shadow);
  const keys = queueKeys(trimmed);
  let ki = 0;
  const chars = [];
  const options = {
    limit: HOST_LIMIT,
    readKey: function () {
      if (ki >= keys.length) {
        return undefined;
      }
      const key = keys[ki];
      ki += 1;
      return key;
    },
    trace: function (state) {
      if (state.pc === COUT || state.pc === CHROUT) {
        chars.push(state.a & 0xff);
      }
    }
  };
  cpu.pc = MON;
  cpu.memory[0x27] = 0;
  cpu.memory[0x28] = 0;
  let quit = false;
  let goResult;
  let more = true;
  try {
    while (more) {
      const result = runHosted(cpu, 0xffff, options);
      more = false;
      if (result.stop !== "pause" || cpu.pc !== YIELD || cpu.memory[0x28] === 0) {
        more = false;
      } else {
        const req = cpu.memory[0x28];
        if (req === 4) {
          cpu.memory[0x28] = 0;
          quit = true;
        }
        if (req === 1) {
          goResult = serviceGo(cpu, shadow);
        }
        if (req === 2) {
          serviceSave(cpu, trimmed);
          cpu.memory[0x28] = 0;
          more = true;
        }
        if (req === 3) {
          serviceLoad(cpu, trimmed);
          cpu.memory[0x28] = 0;
          more = true;
        }
        if (req !== 1 && req !== 2 && req !== 3 && req !== 4) {
          cpu.memory[0x28] = 0;
          more = true;
        }
      }
    }
  } catch (error) {
    restore(cpu, shadow);
    if (error.message.startsWith("invalid command:")) {
      return {
        error,
        lines: [],
        quit: false
      };
    }
    return ioError(error);
  }
  restore(cpu, shadow);
  if (goResult) {
    let error;
    if (goResult.stop === "brk") {
      error = new Error("BRK stopped execution");
    } else if (goResult.stop === "unknown") {
      error = new Error(`unimplemented opcode $${hexByte(goResult.opcode)}`);
    }
    return {
      error,
      lines: [formatState(cpu)],
      quit: false
    };
  }
  const classified = classifyOutput(splitOutput(chars), trimmed);
  return {
    error: classified.error,
    lines: classified.lines,
    quit
  };
}

export {handleLine};
