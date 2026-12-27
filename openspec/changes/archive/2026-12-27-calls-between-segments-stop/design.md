# Design

`MCFSP` goes up by 3 from 0, so it is `$FF` exactly when 85 calls wait. One compare in the path that loads a segment finds that, 5 cycles beside the thousands of a load. The code that prints a message and ends the program was in `ovfile.asm` for a segment that cannot be read. It is now `MCDIE` in `crt.asm`, for both.
