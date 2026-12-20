## MODIFIED Requirements

### Requirement: The mini-C subset
mcc MUST accept function definitions and prototypes with parameters, `void` returns, locals, calls, `return`, the types, expressions and statements defined in the requirements below, and decimal, hexadecimal, character and string literals with `\n`, `\t`, `\\`, `\'`, `\"` and `\0`. Parameters and locals MUST be private to each call. Anything outside the subset MUST stop with `unsupported: name`.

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
- **GIVEN** `loop.c` whose line 3 is `double d;`
- **AND** an older `loop.asm` beside it
- **WHEN** the operator enters `mcc loop.c`
- **THEN** a line starting `loop.c:3:` appears
- **AND** `loop.asm` is unchanged
- **AND** there is no `loop.asm.tmp`

### Requirement: sizeof
mcc MUST accept `sizeof(type)` and `sizeof e` as an integer constant of the size in bytes: `char` and `signed char` 1, `int`, `short`, `unsigned` and every pointer 2, `long` 4, an array its elements' total, and a struct or union its members' total. The operand expression MUST NOT be evaluated.

#### Scenario: Sizes
- **WHEN** `main` prints `sizeof(int)`, `sizeof(char)`, `sizeof(char*)`, `sizeof x` for `int x`, `sizeof(long)` and `sizeof a` for `int a[5]` with `%d`
- **THEN** the screen shows `2`, `1`, `2`, `2`, `4` and `10`

#### Scenario: The operand has no effect
- **GIVEN** `int n; n = 4;`
- **WHEN** `main` evaluates `sizeof(n++)` and prints `n`
- **THEN** the screen shows `4`

### Requirement: Pointer arithmetic and comparison
mcc MUST accept `p + n`, `n + p`, `p - n` and `p - q`. Adding to or subtracting from a pointer MUST scale by the size of what it points to, and `p - q` MUST give the distance in those units. Comparing pointers MUST be unsigned.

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

### Requirement: switch
mcc MUST accept `switch (e) { ... }` with `case c:` labels, where `c` is a constant expression, and one optional `default:`. Control MUST go to the matching `case`, else to `default`, else past the `switch`, and MUST fall through into the next label unless a `break` or `return` stops it. A repeated case value, a second `default`, and a `case` or `default` outside a `switch` MUST be errors. A `continue` inside a `switch` MUST act on the enclosing loop.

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

#### Scenario: Computed cases
- **GIVEN** `enum { TWO = 2 }` and `switch (c) { case TWO * 3: ...; }`
- **WHEN** it runs for `6`
- **THEN** it reaches that case

#### Scenario: continue inside a switch
- **GIVEN** a `for` loop whose body is a `switch` with `case 2: continue;`
- **WHEN** it runs
- **THEN** the loop goes on with its next step and the program does not lose or change its stack

#### Scenario: Duplicate case
- **GIVEN** a `switch` with two `case 1:` labels
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: duplicate case`

## ADDED Requirements

### Requirement: Integer types
mcc MUST accept `char` (8-bit unsigned), `signed char`, `short` and `int` (16-bit signed), `unsigned` (16-bit), `long` (32-bit signed) and `unsigned long`, with `signed` alone meaning `int`. A `char` or `signed char` MUST widen to `int`, and a mixed operation MUST convert both sides to the higher of `int`, `unsigned`, `long`, `unsigned long`. Division, remainder, right shift and the ordering comparisons MUST be unsigned when the converted type is unsigned. `long long` MUST be an error.

#### Scenario: Unsigned arithmetic
- **GIVEN** `unsigned u = 65535;`
- **WHEN** `main` prints `u / 2`, `u > 1`, `u >> 15` and `(int)u` with `%u`, `%d`, `%u` and `%d`
- **THEN** the screen shows `32767`, `1`, `1` and `-1`

#### Scenario: Signed char sign-extends
- **GIVEN** `signed char c = 200; char d = 200;`
- **WHEN** `main` prints `c` and `d` with `%d`
- **THEN** the screen shows `-56` and `200`

#### Scenario: long reaches past 16 bits
- **GIVEN** `long a = 100000; long b = 3;`
- **WHEN** `main` prints `a * b`, `a / b`, `a % b`, `a - 200000` and `a > 99999` with `%ld`, `%ld`, `%ld`, `%ld` and `%d`
- **THEN** the screen shows `300000`, `33333`, `1`, `-100000` and `1`

#### Scenario: Mixed types convert
- **GIVEN** `long a = 70000; int i = -1; unsigned u = 1;`
- **WHEN** `main` prints `a + i` with `%ld` and `u + i` with `%u`
- **THEN** the screen shows `69999` and `0`

#### Scenario: printf prints the wider types
- **GIVEN** `unsigned u = 65535; long a = 100000;`
- **WHEN** `main` prints `u` with `%u` and `%x`, and `a` with `%ld` and `%lx`
- **THEN** the screen shows `65535`, `ffff`, `100000` and `186a0`

#### Scenario: long long is rejected
- **GIVEN** a source containing `long long x;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: unsupported: long long`

### Requirement: printf prints the wider types
`printf` MUST accept `%u`, `%x`, `%ld`, `%lu` and `%lx` beside `%d`, `%s`, `%c` and `%%`, taking two bytes for the first three conversions and four for the long ones.

#### Scenario: Hexadecimal and long
- **WHEN** `main` prints `255` with `%x` and `70000` as a `long` with `%lu`
- **THEN** the screen shows `ff` and `70000`

### Requirement: Arrays
mcc MUST accept `T name[N]` with a constant `N`, `T name[]` when an initializer gives the length, and arrays of arrays. An array name in an expression MUST become a pointer to its first element, except as the operand of `sizeof` or `&`. `a[i]` MUST index it. An array parameter MUST be a pointer. A local array MUST fit the 250-byte frame; a larger one is an error that names the limit.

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

#### Scenario: A frame that is too large
- **GIVEN** a function with `char big[300];`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: too many variables for one function`

### Requirement: Globals and initializers
mcc MUST accept variables and arrays at file scope. A global without an initializer MUST be zero when the program starts, on every run. An initializer MUST be a constant expression, a string literal, the address of a global or array, or a brace list of these, nested to match an array or struct; a local MAY also use any expression for a scalar. `static` and `extern` MUST be accepted at file scope, and an `extern` name MUST be defined before the file ends.

#### Scenario: Zeroed and initialized globals
- **GIVEN** `int count; int limit = 7; char name[] = "go"; int primes[] = {2, 3, 5};`
- **WHEN** `main` prints `count`, `limit`, `name` and `primes[2]` with `%d`, `%d`, `%s` and `%d`
- **THEN** the screen shows `0`, `7`, `go` and `5`

#### Scenario: A global survives between calls and between runs
- **GIVEN** a function that does `count++` on a global and `main` that calls it twice and prints `count`
- **WHEN** the program is run twice from the shell
- **THEN** both runs show `2`

#### Scenario: A static local persists
- **GIVEN** `int next(void) { static int n = 10; return n++; }`
- **WHEN** `main` prints `next()`, `next()` with `%d`
- **THEN** the screen shows `10` and `11`

#### Scenario: A pointer initialized with an address
- **GIVEN** `int v = 9; int* p = &v; char* s = "hi";`
- **WHEN** `main` prints `*p` and `s` with `%d` and `%s`
- **THEN** the screen shows `9` and `hi`

#### Scenario: A global that is too large
- **GIVEN** `char huge[60000];`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: program too large`

#### Scenario: extern without a definition
- **GIVEN** `extern int missing;` and a use of `missing`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: undefined: missing`

### Requirement: struct and union
mcc MUST accept `struct` and `union` with a tag, members of any type including other aggregates and arrays, and instances at file or function scope. `s.m` and `p->m` MUST reach a member as an lvalue. A struct MUST lay its members out in order with no padding, and a union MUST overlay them. A struct MAY be assigned to another of the same type, and be initialized with a brace list. A struct or union passed or returned by value MUST be an error.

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

#### Scenario: By value is rejected
- **GIVEN** a function taking a `struct pt` parameter
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: unsupported: struct by value`

### Requirement: enum, typedef, and casts
mcc MUST accept `enum` with optional tag and values (each constant is the previous plus one, or a constant expression), `typedef` of any type, and the cast `(type)e` where `type` is any type or typedef name. An enum constant MUST be usable wherever a constant expression is, and a cast MUST convert the value as the target type requires and be valid for pointers.

#### Scenario: Enum values
- **GIVEN** `enum color { RED, GREEN = 5, BLUE };`
- **WHEN** `main` prints `RED`, `GREEN` and `BLUE` with `%d`
- **THEN** the screen shows `0`, `5` and `6`

#### Scenario: typedef
- **GIVEN** `typedef struct pt Point; typedef unsigned word;` and `Point p; word w = 65535;`
- **WHEN** `main` uses them
- **THEN** they behave as the underlying types

#### Scenario: Casts narrow and widen
- **WHEN** `main` prints `(char)300`, `(int)(char)200`, `(long)-1 > 0` and `(unsigned)-1` with `%d`, `%d`, `%d` and `%u`
- **THEN** the screen shows `44`, `200`, `0` and `65535`

#### Scenario: A cast on a pointer
- **GIVEN** `int v = 0x0102; char* b = (char*)&v;`
- **WHEN** `main` prints `b[0]` with `%d`
- **THEN** the screen shows `2`

### Requirement: Constant expressions
mcc MUST evaluate a constant expression, over 32-bit integers, for array lengths, enum values, `case` labels and initializers of globals. It MUST accept literals, enum names, `sizeof`, unary `-`, `~`, `!`, the binary operators, comparisons, `&&`, `||`, `?:` and parentheses. A non-constant where one is needed MUST be an error.

#### Scenario: Computed sizes and values
- **GIVEN** `enum { N = 2 + 3 }; int a[N * 2]; int w = sizeof(a) / 2 + (1 << 4);`
- **WHEN** `main` prints `sizeof a` and `w` with `%d`
- **THEN** the screen shows `20` and `26`

#### Scenario: A variable is not constant
- **GIVEN** `int n = 3; int a[n];`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: not a constant`

### Requirement: Storage-class and qualifier keywords, and goto
mcc MUST accept `const`, `volatile`, `register` and `auto` and ignore them, and MUST accept `goto name;` and `name:` labels within a function. A label MUST be visible in the whole function it is in, a `goto` to a label never defined MUST be an error when the function ends, and a label defined twice MUST be an error.

#### Scenario: Qualifiers are ignored
- **GIVEN** `const int k = 4; volatile int v = 2; register int r = k + v;`
- **WHEN** `main` prints `r` with `%d`
- **THEN** the screen shows `6`

#### Scenario: goto forward and back
- **GIVEN** a function that counts to 3 with a `goto` back to a label, then jumps forward past a `puts("skipped")`
- **WHEN** it runs
- **THEN** the count is 3 and `skipped` does not print

#### Scenario: A label that is never defined
- **GIVEN** a function with `goto nowhere;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: undefined label: nowhere`
