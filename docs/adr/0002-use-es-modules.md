# 2. Use ES modules

Date: 2026-12-06

## Status

Superseded by ADR 0042

## Context

`index.js` began as CommonJS. The editor reported that the file could be converted to an ES module, and the package is small enough to use one module system throughout.

## Decision

Set `"type": "module"` in `package.json`. Load dependencies with `import`, including Node built-ins (`import readline from "node:readline"`). Relative imports include the `.js` extension.

## Consequences

- `require` and `module.exports` are out of place in this repo.
- ESM is strict, so files do not need `"use strict"`.
- Test and tool runners must support native ES modules. `node:test` does. Cucumber is added on that basis (ADR 0004).
