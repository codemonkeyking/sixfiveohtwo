# Design

The timer keeps one tick that came early, so a pass that is late once is made up for. A tick is lost only when two come within a pass. `TMRSTAT` says whether one has come already, and then the pass is kept short. Rejected: working a note out in the pass before, as the player now takes 1,500 cycles for one.
