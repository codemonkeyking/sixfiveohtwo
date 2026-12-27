# Design

ADR 0170 has the decision. `examples/src/cc/list.c` writes the list, for both tools. It opens and closes the file for each name, because the machine has four file handles and `cpp` can need all of them. `edited` in `stages.c` and `included_files` in `crates/osfs` read it.
