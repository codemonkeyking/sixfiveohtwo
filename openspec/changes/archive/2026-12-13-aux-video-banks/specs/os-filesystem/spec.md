## MODIFIED Requirements

### Requirement: Open files are read and written in 256-byte blocks
`open` MUST return a handle for reading, writing (create or truncate), or appending. `read` MUST copy up to 256 bytes into the I/O buffer at `$0400` and report the count, with 0 at end of file. `write` MUST write the given count from `$0400`. `close` MUST release the handle. At least four handles MUST be open at once. All handles MUST close when the shell starts a new command line.

#### Scenario: Read reports end of file
- **GIVEN** an open handle on a 300-byte file
- **WHEN** a program calls `read` three times
- **THEN** the counts are 256, 44, and 0
