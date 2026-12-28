# Spec Delta

## ADDED Requirements

### Requirement: Text around a macro in an argument
When a macro with arguments is used inside the argument of another macro, or in an `#if`, `#elif` or `#line`, all text before and after it MUST be kept in its order.

#### Scenario: Text before a nested call
- **GIVEN** `#define S(y) (y)`
- **WHEN** `x = S(b + S(1));` is preprocessed
- **THEN** the output holds `b +` before the inner `(1)`

#### Scenario: Two calls in one argument
- **GIVEN** `#define I(g) f(g)` and `#define S(y) (y)`
- **WHEN** `I(S(1) + S(2));` is preprocessed
- **THEN** the output holds `(1)`, `+` and `(2)` in this order

#### Scenario: As a string and as a value
- **GIVEN** `#define T(c) #c`, `#define E(g) f(T(g), (g))` and `#define S(y) (y)`
- **WHEN** `E(a[S(1)]);` is preprocessed
- **THEN** there is no error
- **AND** both the string and the value begin with `a[`

#### Scenario: In a condition
- **GIVEN** `#define S(y) (y)`
- **WHEN** lines between `#if (3 + S(1)) == 4` and `#endif` are preprocessed
- **THEN** the lines are kept
