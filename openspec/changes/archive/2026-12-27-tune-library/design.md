# Design

ADR 0178 has the decisions. The player counts units, not ticks, for each voice, so a length needs no multiplication, and most ticks only look at each voice for a breath or a sway. Periods come from one octave of 12 words, shifted. `carols.h` keeps what is about songs: the file, the order and the organ's stops. `lunar` keeps its drums and its plucked part, and asks the player for the note of the tune.
