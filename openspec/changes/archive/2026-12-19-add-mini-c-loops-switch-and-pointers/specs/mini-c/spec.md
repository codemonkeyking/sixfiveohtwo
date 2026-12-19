## MODIFIED Requirements

### Requirement: The mini-C subset
mcc MUST accept function definitions and prototypes with parameters, `int` (16-bit signed), `char` (8-bit unsigned) and pointers to them, `void` returns, local variables, the expressions, operators and statements defined in the requirements below, calls, `return`, and decimal, character and string literals with `\n`, `\t`, `\\`, `\'`, `\"` and `\0`. Parameters and locals MUST be private to each call, so a function can call itself.

#### Scenario: Locals and arithmetic
- **GIVEN** a function `int add(int a, int b) { int s; s = a + b; return s; }`
- **WHEN** `main` prints `add(40, 2) - 1` with `%d`
- **THEN** the screen shows `41`

#### Scenario: Nested calls keep their arguments
- **GIVEN** the function `add` above
- **WHEN** `main` prints `add(add(1, 2), add(3, 4))` with `%d`
- **THEN** the screen shows `10`

### Requirement: Errors name the line and write nothing
Source that is not in the subset, an undeclared name, or a call to an undeclared function MUST make mcc print `path:line: message` for the first error and stop. It MUST NOT write or change the `.asm` file, and MUST NOT leave its temporary file `path.asm.tmp` behind.

#### Scenario: Unsupported statement
- **GIVEN** `loop.c` whose line 3 is `goto done;`
- **AND** an older `loop.asm` beside it
- **WHEN** the operator enters `mcc loop.c`
- **THEN** a line starting `loop.c:3:` appears
- **AND** `loop.asm` is unchanged
- **AND** there is no `loop.asm.tmp`

## REMOVED Requirements

### Requirement: if and else
**Reason**: Its last scenario said loops are unsupported, which this change makes false; the same behavior moves to the requirement "The if statement".
**Migration**: None. The three if/else scenarios carry over unchanged.

## ADDED Requirements

### Requirement: The if statement
mcc MUST accept `if (e) s` and `if (e) s else s`, where each `s` is a statement or a block, and `else if` chains. An `else` MUST belong to the nearest `if` that has none. A function with an `if` MUST be able to `return` from inside it.

#### Scenario: Choosing a branch
- **GIVEN** `int max(int a, int b) { if (a > b) return a; else return b; }`
- **WHEN** `main` prints `max(3, 9)` and `max(7, -2)` with `%d`
- **THEN** the screen shows `9` and `7`

#### Scenario: else if chain
- **GIVEN** a function that returns `-1` for a negative argument, `0` for zero and `1` otherwise, with `if`, `else if` and `else`
- **WHEN** `main` prints its results for `-5`, `0` and `8`
- **THEN** the screen shows `-1`, `0` and `1`

#### Scenario: Nearest if gets the else
- **GIVEN** `if (a) if (b) puts("x"); else puts("y");` with `a` true and `b` false
- **WHEN** it runs
- **THEN** the screen shows `y`

### Requirement: Assignment operators and increment
mcc MUST accept `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=` and `>>=`, which group right to left and yield the stored value, and prefix and postfix `++` and `--`. A prefix form yields the new value and a postfix form the old one. The target MUST be a variable, `*e` or `e[i]`; any other target is an error. A `char` target keeps its low byte.

#### Scenario: Compound assignment
- **GIVEN** `int x; x = 10; x += 5; x -= 3; x *= 4; x /= 3; x %= 7; x <<= 3; x >>= 1; x |= 1; x &= 13; x ^= 6;`
- **WHEN** `main` prints `x` with `%d`
- **THEN** the screen shows `15`

#### Scenario: Chained assignment
- **WHEN** `main` runs `a = b = 3` and prints `a + b` with `%d`
- **THEN** the screen shows `6`

#### Scenario: Prefix and postfix
- **GIVEN** `int i; i = 5;`
- **WHEN** `main` prints `i++`, `++i`, `i--` and `--i`, then `i`, with `%d`
- **THEN** the screen shows `5`, `7`, `7`, `5`, then `5`

#### Scenario: A char wraps
- **GIVEN** `char c; c = 255;`
- **WHEN** `main` runs `c++` and prints `c`
- **THEN** the screen shows `0`

#### Scenario: Bad target
- **GIVEN** a source containing `3 = x;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: invalid assignment`

### Requirement: The comma operator
mcc MUST accept `a, b`, which evaluates `a`, then `b`, and yields `b`. A comma MUST separate call arguments, not form one, so `f(a, b)` has two arguments and `f((a, b))` has one.

#### Scenario: Comma yields the last value
- **WHEN** `main` prints `(a = 1, b = 2, a + b)` with `%d`
- **THEN** the screen shows `3`

### Requirement: Pointer operators
mcc MUST accept unary `*` (dereference), unary `&` (the address of a local, a parameter, `*e` or `e[i]`) and indexing `p[i]`, which means `*(p + i)`. Dereferencing and indexing MUST load and store one byte through a `char*` and two through any other pointer. `*e`, `e[i]` and `&` of one of them MUST be accepted as assignment targets and operands where C allows it. `void*` MAY be passed, assigned and compared, but MUST NOT be dereferenced or scaled.

#### Scenario: Swap through pointers
- **GIVEN** `void swap(int* a, int* b) { int t; t = *a; *a = *b; *b = t; }`
- **WHEN** `main` calls `swap(&x, &y)` with `x` 1 and `y` 2 and prints both with `%d`
- **THEN** the screen shows `2` and `1`

#### Scenario: Indexing a string
- **WHEN** `main` prints `"hello"[1]` and `s[4]` with `%c`, where `s` is `char* s = "hello"`
- **THEN** the screen shows `e` and `o`

#### Scenario: Walk a string
- **GIVEN** `char* s = "abc"; int n; n = 0; while (*s++) n++;`
- **WHEN** `main` prints `n`
- **THEN** the screen shows `3`

#### Scenario: Bad dereference
- **GIVEN** a source containing `*3` or `*v` where `v` is an `int`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: not a pointer`

### Requirement: Pointer arithmetic and comparison
mcc MUST accept `p + n`, `n + p`, `p - n` and `p - q`. Adding to or subtracting from a pointer MUST scale by the size of what it points to (`char` 1, `int` and pointers 2), and `p - q` MUST give the distance in those units. Comparing pointers MUST be unsigned.

#### Scenario: Pointer arithmetic scales
- **GIVEN** `int v; int* a; int* b; a = &v; b = a + 3;`
- **WHEN** `main` prints `b - a` with `%d`
- **THEN** the screen shows `3`

#### Scenario: A char pointer steps by one byte
- **GIVEN** `char* s = "abc"; char* t; t = s + 2;`
- **WHEN** `main` prints `t - s` and `*t` with `%d` and `%c`
- **THEN** the screen shows `2` and `c`

#### Scenario: Pointers to locals compare unsigned
- **GIVEN** two locals `a` and `b` and `char* p = &a;`
- **WHEN** `main` prints `p == &a` and `p != &b` with `%d`
- **THEN** the screen shows `1` and `1`

### Requirement: sizeof
mcc MUST accept `sizeof(type)` and `sizeof e` as an integer constant: `char` is 1, `int` and every pointer 2. The operand expression MUST NOT be evaluated.

#### Scenario: Sizes
- **WHEN** `main` prints `sizeof(int)`, `sizeof(char)`, `sizeof(char*)` and `sizeof x` for `int x` with `%d`
- **THEN** the screen shows `2`, `1`, `2` and `2`

#### Scenario: The operand has no effect
- **GIVEN** `int n; n = 4;`
- **WHEN** `main` evaluates `sizeof(n++)` and prints `n`
- **THEN** the screen shows `4`

### Requirement: Declarations and scope
mcc MUST accept a local declaration wherever a statement may begin: in any block and in a `for` header. A declaration MAY declare several names, each with its own `*`s, and MAY give each an initializer, as in `int a = 1, *b = &a;`. A name MUST be visible from its declaration to the end of its block, MAY hide an outer name, and MUST NOT be declared twice in one block. Using a name after its block ends MUST be an error.

#### Scenario: Shadowing
- **GIVEN** `int x = 1; { int x = 2; printf("%d", x); } printf("%d", x);`
- **WHEN** it runs
- **THEN** the screen shows `2` then `1`

#### Scenario: Declaration after a statement
- **GIVEN** a function that prints a parameter and then declares `int t = 5;` and prints `t`
- **WHEN** it runs
- **THEN** both values print correctly

#### Scenario: Name out of scope
- **GIVEN** `{ int y; } y = 1;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: undeclared: y`

### Requirement: Loops
mcc MUST accept `while (e) s`, `do s while (e);` and `for (init; test; step) s`, where each clause of the `for` MAY be empty (an empty test is true) and `init` MAY be a declaration whose names end with the loop. `break` MUST leave the nearest loop or `switch`, and `continue` MUST go to the next test of the nearest loop (the step of a `for`). Either outside what it needs MUST be an error.

#### Scenario: while
- **GIVEN** `int i = 0; int s = 0; while (i < 5) { s += i; i++; }`
- **WHEN** `main` prints `s`
- **THEN** the screen shows `10`

#### Scenario: do while runs once
- **GIVEN** `int n = 9; do { n++; } while (n < 3);`
- **WHEN** `main` prints `n`
- **THEN** the screen shows `10`

#### Scenario: for with a declaration
- **GIVEN** `int s = 0; for (int i = 1; i <= 4; i++) s += i * i;`
- **WHEN** `main` prints `s`
- **THEN** the screen shows `30`

#### Scenario: break and continue
- **GIVEN** a `for` over `0..9` that skips the odd values with `continue` and stops at 6 with `break`, printing each value it keeps
- **WHEN** it runs
- **THEN** the screen shows `0`, `2` and `4`

#### Scenario: Stray break
- **GIVEN** a `break;` outside any loop or `switch`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: break outside a loop or switch`

### Requirement: switch
mcc MUST accept `switch (e) { ... }` with `case c:` labels, where `c` is an integer or character literal with an optional leading `-`, and one optional `default:`. Control MUST go to the matching `case`, else to `default`, else past the `switch`, and MUST fall through into the next label unless a `break` or `return` stops it. A repeated case value, a second `default`, and a `case` or `default` outside a `switch` MUST be errors. A `continue` inside a `switch` MUST act on the enclosing loop.

#### Scenario: Matching and default
- **GIVEN** a function that switches on its argument: `case 1:` returns 10, `case 2:` returns 20, `default:` returns 0
- **WHEN** `main` prints its results for `1`, `2` and `9`
- **THEN** the screen shows `10`, `20` and `0`

#### Scenario: Fall through and break
- **GIVEN** `switch (n) { case 1: s += 1; case 2: s += 2; break; case 3: s += 4; }` with `s` reset to 0 before each run
- **WHEN** it runs for `n` 1, 2 and 3 in turn
- **THEN** `s` is 3, 2 and 4 after the three runs

#### Scenario: Negative and character cases
- **GIVEN** `switch (c) { case 'a': ...; case -1: ...; }`
- **WHEN** it runs for `'a'` and `-1`
- **THEN** each reaches its own case

#### Scenario: continue inside a switch
- **GIVEN** a `for` loop whose body is a `switch` with `case 2: continue;`
- **WHEN** it runs
- **THEN** the loop goes on with its next step and the program does not lose or change its stack

#### Scenario: Duplicate case
- **GIVEN** a `switch` with two `case 1:` labels
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: duplicate case`
