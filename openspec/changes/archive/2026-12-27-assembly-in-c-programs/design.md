# Design

ADR 0177 has the decisions. `cpp` cuts the directory of the source from the path, since `asm` takes a relative name from the file that includes it. `mcc` keeps up to four names and writes them in `finish`.
