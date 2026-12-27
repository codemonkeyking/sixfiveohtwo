# Design

A warning and not an error, because C allows the conversion and programs from elsewhere use it. Only lost bits count: from -128 to 255 fits a byte and from -32768 to 65535 a word, whatever the sign of the type, so `-1` and `0x8000` stay quiet. A cast cuts before, and so is quiet too.

The place is written as `GV_a+4`. The assemblers wrap the sum at 16 bits, so a place before the global needs nothing of its own. A place in parentheses or behind a cast is still refused, as is one in the list of a local array.
