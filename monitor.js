/*jslint bitwise, indent2, long, node*/
import {EventEmitter} from "node:events";
import {readFileSync, writeFileSync} from "node:fs";
import {assemble} from "./assemble.js";
import {jsrHosted, loadFirmware, runHosted} from "./computer.js";
import {callFromMemory, disassemble, formatState, parseHexBytes, runFromMemory} from "./cpu.js";
import {initPalette} from "./text.js";

const MON = 0xf000;
const YIELD = 0xf7f0;
const RDKEY = 0xfd0c;
const COUT = 0xfded;
const CHROUT = 0xffd2;
const HOST_LIMIT = 16777216;
const GO_LIMIT = 1048576;
const GO_SLICE = 8192;

function hexByte(value) {
  return value.toString(16).toUpperCase().padStart(2, "0");
}

function hexWord(value) {
  return (value & 0xffff).toString(16).toUpperCase().padStart(4, "0");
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

function commandFromBuffer(cpu) {
  const length = cpu.memory[0x3b];
  let text = "";
  let i = 0;
  while (i < length) {
    text += String.fromCharCode(cpu.memory[0x0200 + i]);
    i += 1;
  }
  return text;
}

function writeCout(output, value) {
  const code = value & 0xff;
  if (code === 0x0d) {
    output.write("\n");
    return;
  }
  output.write(String.fromCharCode(code));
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
    if (line.startsWith("*")) {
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

function captureGo(cpu, shadow) {
  const addr = wordAt(cpu, 0x29);
  const monS = cpu.s;
  const retLow = cpu.memory[0x0100 + ((monS + 1) & 0xff)];
  const retHigh = cpu.memory[0x0100 + ((monS + 2) & 0xff)];
  const afterYield = ((retLow | (retHigh << 8)) + 1) & 0xffff;
  const stackSave = cpu.memory.slice(0x0100, 0x0200);
  restore(cpu, shadow);
  return {
    addr,
    afterYield,
    monS,
    resume: cpu.pc,
    shadow,
    stackSave
  };
}

function applyGoStop(cpu, ctx, result) {
  const shadow = ctx.shadow;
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
  cpu.memory.set(ctx.stackSave, 0x0100);
  cpu.s = (ctx.monS + 2) & 0xff;
  cpu.pc = ctx.afterYield;
  cpu.memory[0x28] = 0;
  let goStop = 0;
  if (result.stop === "brk") {
    goStop = 1;
  }
  if (result.stop === "unknown") {
    goStop = 2;
  }
  if (result.stop === "break") {
    goStop = 3;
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

function serviceGo(cpu, shadow) {
  const ctx = captureGo(cpu, shadow);
  const result = callFromMemory(cpu, ctx.addr);
  return applyGoStop(cpu, ctx, result);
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

function printChars(cpu, text, options) {
  let i = 0;
  while (i < text.length) {
    cpu.a = text.charCodeAt(i) & 0x7f;
    jsrHosted(cpu, COUT, options);
    i += 1;
  }
}

function serviceDisassemble(cpu, options) {
  const start = wordAt(cpu, 0x29);
  const end = wordAt(cpu, 0x2b);
  const lines = disassemble(cpu, start, end);
  lines.forEach(function (line) {
    printChars(cpu, line, options);
    cpu.a = 0x0d;
    jsrHosted(cpu, COUT, options);
  });
}

function hexifyAsmOperand(operand) {
  const hexDigit = /[0-9A-Fa-f]/;
  const hexRun = /[0-9A-Fa-f$]/;
  let out = "";
  let i = 0;
  while (i < operand.length) {
    const ch = operand.charAt(i);
    if (ch === "$") {
      out += ch;
      i += 1;
      while (i < operand.length && hexDigit.test(operand.charAt(i))) {
        out += operand.charAt(i);
        i += 1;
      }
    } else if (
      hexDigit.test(ch)
      && (i === 0 || !hexRun.test(operand.charAt(i - 1)))
    ) {
      out += "$";
      while (i < operand.length && hexDigit.test(operand.charAt(i))) {
        out += operand.charAt(i);
        i += 1;
      }
    } else {
      out += ch;
      i += 1;
    }
  }
  return out;
}

function printInvalid(cpu, line, options) {
  printChars(cpu, "invalid command: " + line, options);
  cpu.a = 0x0d;
  jsrHosted(cpu, COUT, options);
}

function payloadFromLine(line) {
  const colon = line.indexOf(":");
  if (colon === -1) {
    return line.trim();
  }
  return line.slice(colon + 1).trim();
}

function pokeBytesAt(cpu, start, bytes) {
  let i = 0;
  while (i < bytes.length) {
    cpu.memory[(start + i) & 0xffff] = bytes[i] & 0xff;
    i += 1;
  }
}

function encodeAssemblePayload(cpu, start, payload) {
  const inst = payload.match(/^([A-Za-z]{3})(?:\s+(.*))?$/);
  if (inst) {
    const operand = (
      inst[2]
      ? hexifyAsmOperand(inst[2])
      : ""
    );
    const origin = start.toString(16).toUpperCase().padStart(4, "0");
    const source = "* = $" + origin + "\n" + inst[1].toUpperCase() + (
      operand === ""
      ? ""
      : " " + operand
    );
    assemble(cpu, source);
    const listing = disassemble(cpu, start, start)[0];
    const hexPart = listing.slice(7, 17).trim();
    return hexPart.split(/\s+/).map(function (token) {
      return Number.parseInt(token, 16);
    });
  }
  const bytes = parseHexBytes(payload);
  if (bytes.length === 0) {
    throw new Error("invalid command: " + payload);
  }
  pokeBytesAt(cpu, start, bytes);
  return bytes;
}

function printAssembleEcho(cpu, start, bytes, options) {
  const next = (start + bytes.length) & 0xffff;
  printChars(
    cpu,
    "$" + hexWord(start) + ": " + bytes.map(hexByte).join(" "),
    options
  );
  cpu.a = 0x0d;
  jsrHosted(cpu, COUT, options);
  printChars(cpu, "$" + hexWord(next) + ": ", options);
  cpu.memory[0x20] = next & 0xff;
  cpu.memory[0x21] = (next >> 8) & 0xff;
  cpu.memory[0x1f] = 1;
}

function serviceAssemble(cpu, line, options) {
  const start = wordAt(cpu, 0x29);
  const payload = payloadFromLine(line);
  let bytes;
  try {
    bytes = encodeAssemblePayload(cpu, start, payload);
  } catch (ignore) {
    cpu.memory[0x1f] = 0;
    printInvalid(cpu, line, options);
    return;
  }
  printAssembleEcho(cpu, start, bytes, options);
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
        if (req === 5) {
          serviceDisassemble(cpu, options);
          cpu.memory[0x28] = 0;
          more = true;
        }
        if (req === 6) {
          serviceAssemble(cpu, trimmed, options);
          cpu.memory[0x28] = 0;
          more = true;
        }
        if (req !== 1 && req !== 2 && req !== 3 && req !== 4 && req !== 5 && req !== 6) {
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
    } else if (goResult.stop === "break") {
      error = new Error("break");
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

function startSession(cpu, options) {
  const settings = options || {};
  const input = settings.input;
  const output = settings.output;
  const session = new EventEmitter();
  const keys = [];
  const shadow = snapshot(cpu);
  let ended = false;
  let closed = false;
  let interrupted = false;
  let scheduled = false;
  let goCtx;
  ensureFirmware(cpu);
  writeShadow(cpu, shadow);
  cpu.pc = MON;

  function requestBreak() {
    interrupted = true;
    scheduleTick();
  }

  function scheduleTick() {
    if (closed || scheduled) {
      return;
    }
    scheduled = true;
    setImmediate(function () {
      scheduled = false;
      tick();
    });
  }

  function goOptions() {
    return {
      break: function () {
        return interrupted;
      },
      limit: GO_LIMIT,
      slice: GO_SLICE
    };
  }

  function finish() {
    if (closed) {
      return;
    }
    closed = true;
    process.removeListener("SIGINT", requestBreak);
    if (input.isTTY && typeof input.setRawMode === "function") {
      input.setRawMode(false);
    }
    if (typeof input.pause === "function") {
      input.pause();
    }
    session.emit("close");
  }

  function tick() {
    if (closed) {
      return;
    }
    const hosted = {
      limit: HOST_LIMIT,
      readKey: function () {
        if (keys.length === 0) {
          return undefined;
        }
        return keys.shift();
      },
      trace: function (state) {
        if (state.pc === COUT || state.pc === CHROUT) {
          writeCout(output, state.a);
        }
      }
    };
    let spinning = true;
    while (spinning) {
      spinning = false;
      if (goCtx) {
        const goResult = runFromMemory(cpu, goCtx.resume, goOptions());
        if (goResult.stop === "slice") {
          scheduleTick();
          return;
        }
        applyGoStop(cpu, goCtx, goResult);
        goCtx = undefined;
        interrupted = false;
        spinning = true;
      } else {
        const result = runHosted(cpu, 0xffff, hosted);
        if (result.stop === "pause" && cpu.pc === RDKEY) {
          if (interrupted) {
            interrupted = false;
            finish();
            return;
          }
          if (ended) {
            finish();
          }
          return;
        }
        if (result.stop !== "pause" || cpu.pc !== YIELD || cpu.memory[0x28] === 0) {
          finish();
          return;
        }
        const req = cpu.memory[0x28];
        const line = commandFromBuffer(cpu);
        if (req === 4) {
          cpu.memory[0x28] = 0;
          finish();
          return;
        }
        if (req === 1) {
          goCtx = captureGo(cpu, shadow);
          const goResult = callFromMemory(cpu, goCtx.addr, goOptions());
          if (goResult.stop === "slice") {
            scheduleTick();
            return;
          }
          applyGoStop(cpu, goCtx, goResult);
          goCtx = undefined;
          interrupted = false;
          spinning = true;
        }
        if (req === 2) {
          serviceSave(cpu, line);
          cpu.memory[0x28] = 0;
          spinning = true;
        }
        if (req === 3) {
          serviceLoad(cpu, line);
          cpu.memory[0x28] = 0;
          spinning = true;
        }
        if (req === 5) {
          serviceDisassemble(cpu, hosted);
          cpu.memory[0x28] = 0;
          spinning = true;
        }
        if (req === 6) {
          serviceAssemble(cpu, line, hosted);
          cpu.memory[0x28] = 0;
          spinning = true;
        }
        if (req !== 1 && req !== 2 && req !== 3 && req !== 4 && req !== 5 && req !== 6) {
          cpu.memory[0x28] = 0;
          spinning = true;
        }
      }
    }
  }

  if (input === process.stdin) {
    process.on("SIGINT", requestBreak);
  }
  session.interrupt = requestBreak;
  input.on("data", function (chunk) {
    const text = String(chunk);
    let i = 0;
    while (i < text.length) {
      let code = text.charCodeAt(i) & 0x7f;
      if (code === 0x03) {
        requestBreak();
        i += 1;
      } else {
        if (code === 0x0a) {
          code = 0x0d;
        }
        keys.push(code);
        i += 1;
      }
    }
    tick();
  });
  input.on("end", function () {
    ended = true;
    tick();
  });
  if (input.isTTY && typeof input.setRawMode === "function") {
    input.setRawMode(true);
  }
  if (typeof input.resume === "function") {
    input.resume();
  }
  tick();
  return session;
}

export {handleLine, startSession};
