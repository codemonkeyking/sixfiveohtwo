# Design

ADR 0169 has each decision. The host checks the order of the writes after the second pass, before anything reaches memory. The ROM sources, the only ones in the tree whose sections go back, are sorted by `six_rom::sorted`, which was private to the native ROM build.
