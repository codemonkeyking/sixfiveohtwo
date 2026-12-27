# Spec Delta

## ADDED Requirements

### Requirement: Declarators nest
mcc MUST read C89 declarators and abstract declarators with parentheses: pointers to arrays and to functions, arrays of pointers to functions, and functions that return them. A declaration MAY declare functions and variables together, and a function MAY be declared inside another one.

#### Scenario: A pointer to an array
- **GIVEN** `char arr[2][4], (*p)[4]` and `p = arr`
- **WHEN** `arr[1][3]` is 2
- **THEN** `p[1][3]` is 2

### Requirement: Function pointers
The name of a function MUST be a value that converts to a pointer to it, with or without `&`. A call through a pointer, `p(...)` or `(*p)(...)`, MUST pass arguments as a direct call does: converted to the parameters of its type, or promoted when the type is `()` or for the arguments of `...`. The wrong number of arguments for a prototype MUST be an error. It MUST work for functions in overlay segments and of the library.

#### Scenario: A table of functions
- **GIVEN** `long (*ops[2])(long, int) = {add, sub}`
- **WHEN** a program prints `ops[0](70000, 5)` and `(*ops[1])(70000, 5)` with `%ld`
- **THEN** the screen shows `70005` and `69995`

#### Scenario: Between segments
- **GIVEN** each function in a segment of its own
- **WHEN** `main` calls another one through a pointer
- **THEN** the result is that of a direct call

### Requirement: Names end with their block
A struct or union tag, a typedef name and an enum constant MUST be visible from their declaration to the end of the block, and hide the same name outside. A variable hides a typedef name. A label MAY have the name of anything else.

#### Scenario: A tag in an inner block
- **GIVEN** `struct T { int x; }` and in a block `struct T { char y; }`
- **WHEN** `sizeof(struct T)` is taken in the block and after it
- **THEN** it is 1 and 2

### Requirement: String literals side by side
String literals with only space or line ends between them MUST be one string.

#### Scenario: Two lines
- **WHEN** a program prints `"abc"` and `"def"` written on two lines
- **THEN** the screen shows `abcdef`

### Requirement: Repeated definitions of a global
A global without an initializer MAY be defined again, with the same type and at most one initializer. An `extern` global that is used and never defined MUST be an error, and one that is not used MUST NOT.

#### Scenario: One initializer
- **WHEN** a source has `int x; int x = 3; int x;`
- **THEN** `x` starts as 3

### Requirement: Inner braces may be left out
In a list in braces, an inner array or struct without braces MUST take as many of the values that follow as it has members.

#### Scenario: Pairs in one list
- **GIVEN** `struct { char c[2]; int n; } a[] = {1, 2, 300, 4, 5, 600}`
- **THEN** `a` has 2 elements and `a[1].n` is 600

## MODIFIED Requirements

### Requirement: Globals and initializers
mcc MUST accept variables and arrays at file scope. A global without an initializer MUST be zero when the program starts, on every run. An initializer MUST be a constant expression, a string literal, the address of a global, array or function, or a brace list of these, nested to match an array or struct; a local MAY also use any expression for a scalar. `static` and `extern` MUST be accepted at file scope, and an `extern` name that is used MUST be defined before the file ends.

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
