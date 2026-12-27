# Design

mcc writes code as it reads, so the type of the second arm is not known when the first is written. Only one conversion of the first arm takes code: from 16 bits to a `long`. When it is needed, it goes behind the second arm:

```text
  JMP e
f: second arm, converted
  JMP x
e: convert the first arm
x:
```

Without it the output is what it was, so most programs do not change by a byte. Alternative: widen every first arm to `long`. That costs all programs time and bytes.
