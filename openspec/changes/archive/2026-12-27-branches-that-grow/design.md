# Design

ADR 0172 has the decisions. All branches start short, and one becomes long only when it cannot reach whatever the others do, so there is one smallest answer, and both assemblers find it: the host in rounds over the whole source, `asm` in its first pass.

`asm` keeps the branches whose target is still to come, and the labels since the first of them. A branch that is more than 129 bytes back without its label, or whose label is now too far, grows: what is behind it in these two lists moves by three. When nothing waits for a label the lists are empty again. A bit for each branch tells the second pass what was decided.

Where an address must be final, a branch without its label becomes long at once: at an origin, at `.overlay`, and at a constant with a name in its value.
