# Spec Delta

## MODIFIED Requirements

### Requirement: Arrays
mcc MUST accept `T name[N]` with a constant `N`, `T name[]` when an initializer gives the length, and arrays of arrays. An array name in an expression MUST become a pointer to its first element, except as the operand of `sizeof` or `&`. `a[i]` MUST index it. An array parameter MUST be a pointer. The parameters and the small locals of a function MAY take 250 bytes, and its arrays and structs of more than 64 bytes 1,024 in all; more MUST be an error that names the limit.

#### Scenario: Fill and sum
- **GIVEN** `int a[5]; int s = 0; for (int i = 0; i < 5; i++) a[i] = i * i; for (int i = 0; i < 5; i++) s += a[i];`
- **WHEN** `main` prints `s` with `%d`
- **THEN** the screen shows `30`

#### Scenario: Two dimensions
- **GIVEN** `int m[2][3];` filled so `m[i][j]` is `10 * i + j`
- **WHEN** `main` prints `m[1][2]` and `sizeof m` with `%d`
- **THEN** the screen shows `12` and `12`

#### Scenario: Array length from the initializer
- **GIVEN** `char s[] = "hey"; int n[] = {4, 5, 6, 7};`
- **WHEN** `main` prints `sizeof s`, `sizeof n` and `n[3]` with `%d`
- **THEN** the screen shows `4`, `8` and `7`

#### Scenario: An array passes as a pointer
- **GIVEN** `int total(int* p, int n)` summing `p[0..n-1]` and `int a[3] = {1, 2, 3};`
- **WHEN** `main` prints `total(a, 3)` with `%d`
- **THEN** the screen shows `6`

#### Scenario: A large local
- **GIVEN** a recursive function with `int a[200];` and `char c[300];`
- **WHEN** it is compiled and run
- **THEN** each call has arrays of its own

#### Scenario: A frame that is too large
- **GIVEN** a function with `int big[600];`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: too many variables for one function`

### Requirement: struct and union
mcc MUST accept `struct` and `union` with a tag, members of any type including other aggregates and arrays, and instances at file or function scope. `s.m` and `p->m` MUST reach a member as an lvalue. A struct MUST lay its members out in order with no padding, and a union MUST overlay them. A struct MAY be assigned to another of the same type, and be initialized with a brace list. A struct or union of up to 240 bytes MUST go to a function and come back by value.

#### Scenario: Members and sizes
- **GIVEN** `struct pt { int x; char c; int y; };` and `struct pt p;` with `p.x = 3; p.c = 'k'; p.y = 5;`
- **WHEN** `main` prints `p.x + p.y`, `p.c` and `sizeof p` with `%d`, `%c` and `%d`
- **THEN** the screen shows `8`, `k` and `5`

#### Scenario: Through a pointer
- **GIVEN** `void bump(struct pt* q) { q->x += 10; }` and `p.x` 3
- **WHEN** `main` calls `bump(&p)` and prints `p.x` with `%d`
- **THEN** the screen shows `13`

#### Scenario: Union overlays
- **GIVEN** `union u { int w; char b[2]; } v;` with `v.w = 0x0102;`
- **WHEN** `main` prints `v.b[0]`, `v.b[1]` and `sizeof v` with `%d`
- **THEN** the screen shows `2`, `1` and `2`

#### Scenario: Assignment and initializers
- **GIVEN** `struct pt a = {1, 'z', 2}; struct pt b; b = a;`
- **WHEN** `main` prints `b.x`, `b.c` and `b.y` with `%d`, `%c` and `%d`
- **THEN** the screen shows `1`, `z` and `2`

#### Scenario: A list node
- **GIVEN** `struct node { int v; struct node* next; };` with two linked nodes
- **WHEN** `main` walks the list from the head summing `v`
- **THEN** the sum is correct

#### Scenario: By value
- **GIVEN** `struct pt turned(struct pt p)`, which changes `p` and returns it
- **WHEN** `main` runs `b = turned(a);` and prints `turned(b).x`
- **THEN** `a` is as it was, and `b` and the member are right

#### Scenario: By value is rejected
- **GIVEN** a function taking a `struct pt` parameter
- **WHEN** it is called with an `int` or a struct of another type
- **THEN** `mcc` prints `file.c:line: incompatible types`

### Requirement: Static locals with long names
A static local MUST work for any function name and variable name of up to 31 characters each, and two that differ MUST stay apart.

#### Scenario: Names that share their first 20 characters
- **GIVEN** a function `draw_mountains` with static locals `height_one` and `height_two` set to 1 and 2
- **WHEN** the program prints both
- **THEN** the screen shows `1` and `2`

## ADDED Requirements

### Requirement: Names of 31 characters
Every name MAY have up to 31 characters, all of which count. A longer one MUST stop with `name too long`.

#### Scenario: Two that differ at the end
- **GIVEN** two functions whose names of 31 characters differ in the last one
- **WHEN** a program calls both
- **THEN** each call reaches its own

### Requirement: extern in a function
`extern` with a declaration inside a function MUST name the global, for the rest of the block.

#### Scenario: Defined below
- **GIVEN** `main` with `extern int g;`, and `int g = 4;` below it
- **WHEN** `main` prints `g`
- **THEN** the screen shows `4`

### Requirement: Warnings about likely mistakes
`mcc` MUST print a warning with the file and line, and go on, for a constant that `=` or an initializer cuts, for a function that has a value and can end without `return`, and for a local that no expression names. `main` MAY end without `return`. What follows `exit()`, a loop without an end, or an `if` or `switch` whose every way leaves MUST NOT count as an end.

#### Scenario: No return
- **WHEN** `int f(int n) { if (n) { return 1; } }` is compiled
- **THEN** `file.c:1: warning: no return at the end of f` appears

#### Scenario: Every way returns
- **WHEN** `int f(int n) { if (n) return 1; else return 2; }` is compiled
- **THEN** there is no warning

#### Scenario: An unused variable
- **WHEN** a block has `int c;` and does not name `c` again
- **THEN** `warning: unused variable: c` appears
