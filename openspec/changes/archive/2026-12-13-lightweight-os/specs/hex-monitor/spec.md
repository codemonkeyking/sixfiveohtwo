## REMOVED Requirements

### Requirement: E opens a file in the editor
**Reason**: The resident editor leaves ROM to make room for the OS shell. The editor is now the `/bin` program `vi`.
**Migration**: Boot with `go65 -root dir` and run `vi path` at the shell.

### Requirement: Incomplete E is rejected
**Reason**: The monitor has no `E` command. `E` alone is now an address and dumps `$000E`.
**Migration**: None.

### Requirement: The terminal is full screen while the editor is open
**Reason**: Full-screen terminal mode now belongs to `/bin` programs. See `os-shell` "A program can take the terminal full screen".
**Migration**: None.
