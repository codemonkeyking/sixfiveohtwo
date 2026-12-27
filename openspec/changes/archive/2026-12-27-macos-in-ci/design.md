# Design

- `macos-15` is on Apple silicon, which `make dmg` needs. The minutes are free for a public repository.
- No tests of the window or the speaker: a runner has no sound output, and a test that waits for a window would hang. Compiling them finds what breaks most, a changed system interface.
- The check goes by the gate `lint`, because both read only Rust. A gate of its own would change the table for one job.
