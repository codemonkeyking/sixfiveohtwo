# dcc-port Specification

## Purpose

A port of the machine to a model railroad: it reads and builds packets of Digital Command Control (DCC) or messages of LocoNet, tells programs what is new, and carries out their commands.

## Requirements

### Requirement: Packets are read by the standard
The port MUST accept a packet of 3 to 6 bytes whose exclusive or is zero, and MUST read a basic accessory packet as a turnout from 1 to 2040, closed when its last data bit is 1. It MUST read a broadcast stop as a stop of all engines.

#### Scenario: A turnout
- **WHEN** the line brings `83 FE 7D`
- **THEN** turnout 12 is thrown

### Requirement: Packets are lines of text
On the line a packet MUST be a line of hex bytes with blanks between them, ending with a line feed. What follows `#` and empty lines MUST be ignored. A line that is no good packet MUST be counted in `DCCERRS`, up to 255.

#### Scenario: A wrong check byte
- **WHEN** the line brings `83 FE 7C`
- **THEN** `DCCERRS` is 1, and there is no event

### Requirement: Only what is new is an event
A turnout MUST be an event when its output goes on in a state that the port does not know it to have. Repeats, idle packets and packets for others MUST NOT be events, but `DCCCOUNT` MUST count them. An event MUST stay until a store to `DCCSTAT`.

#### Scenario: A command station repeats itself
- **WHEN** `83 FE 7D` comes three times
- **THEN** there is one event, and `DCCCOUNT` has gone up by 3

### Requirement: Commands become packets
`DCCTURN` MUST send the packet for the turnout, state and output in `DCCNUM` and `DCCVAL`, and `DCCSTOP` a stop of all engines. `DCCCMD` MUST then read `$00`, or `$FF` when nothing was sent because of a wrong number, a missing line, nobody connected or no room.

#### Scenario: Close turnout 12
- **WHEN** a program stores 12, `DCCCLOSE` and `DCCON`, and then `DCCTURN`
- **THEN** the line gets `83 FF 7C`

### Requirement: A program begins anew
`DCCNEW` MUST forget the states of the turnouts, the event, the counts and what the line has brought so far.

#### Scenario: The next program
- **GIVEN** a program heard that turnout 12 is thrown
- **WHEN** the next one stores `DCCNEW`, and `83 FE 7D` comes again
- **THEN** it is an event

### Requirement: The line comes with -dcc
`six -dcc` MUST attach the port to a TCP address with packets, or with `:port` wait for callers on this computer. An address with a `/` MUST be opened as a serial device with a LocoNet, at 57,600 baud. When it cannot, the run MUST fail with a reason that begins with `-dcc: `. Without the option `DCCSTAT` MUST read `$60`.

#### Scenario: Nobody answers
- **WHEN** `six -dcc 127.0.0.1:1 file.asm` runs and nobody listens there
- **THEN** it ends with an error that begins with `-dcc: 127.0.0.1:1: `

#### Scenario: Not a device
- **WHEN** `six -dcc ./file.asm file.asm` runs
- **THEN** it ends with an error that says `not a serial device`

### Requirement: Messages of LocoNet
On a LocoNet the port MUST take messages whose exclusive or is `$FF`, and count others in `DCCERRS`. Requests, reports and answers about turnouts MUST be events as those of packets are. `$82`, `$83` and the data of engines MUST tell of the track power, as the event `DCCPOWER` when it is new. `DCCTELLS` MUST be set in `DCCSTAT`.

#### Scenario: A turnout and the power
- **WHEN** the line brings `83 7C B0 0B 30 74`
- **THEN** there are two events: the power is on, and turnout 12 is closed

#### Scenario: Questions at power-on
- **WHEN** the line brings `B0 78 27 10`, a request with the output off
- **THEN** there is no event

### Requirement: One message at a time
To a LocoNet the port MUST send a message only after the one before came back, or after half a second. Up to 64 MUST wait, and `DCCROOM` MUST be clear meanwhile. A stop of all engines MUST go out at once. A message that comes back MUST NOT be an event. `DCCNEW` and the end of the line MUST send what waits.

#### Scenario: Two turnouts
- **WHEN** a program closes turnout 12 and throws turnout 13
- **THEN** `B0 0C 10 53` goes out after `B0 0B 30 74` came back, and there is no event
