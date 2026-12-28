# Design

`g_byte` keeps the count of the open line, and `g_endbytes` ends it: after 32 values, before an address, and at the end of an object or string. 32 values take 137 characters of the 199 that `asm` reads.

The short way in `asm` takes only `$` and two digits before a comma or the end. Anything else goes the old way, with its errors.
