## MODIFIED Requirements

### Requirement: OS buffers and programs move down
The OS I/O buffer MUST be at `$0400`, the current directory text at `$0500`, and the command line copy at `$0600`; `$0700`–`$07FF` MUST be reserved for the OS and vi's path; `$0800`–`$09FF` MUST be the I/O page. The default program origin MUST be `$0A00`, and every example and `/bin` program MUST load at `$0A00`. Programs MAY load anywhere from `$0A00` to `$CFFF`.

#### Scenario: Examples load at $0800
- **WHEN** a reader opens any `.asm` file in `examples/` or `examples/bin/`
- **THEN** its origin is `$0A00`
