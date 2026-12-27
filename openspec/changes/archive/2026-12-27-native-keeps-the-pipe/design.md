# Design

ADR 0165 has the decision. A first version left the typed line at `$FB00` for `run` to fetch. The line `run -l` itself goes through the same code and replaced it, so the text now travels in the queue, right behind that line.
