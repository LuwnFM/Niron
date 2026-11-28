# Computational universality and local byte buffers

[Русский](computability.ru.md)

This page records the 0.1.2 checkpoint. Current Buffer rules are in the [core plan](language-core-plan.en.md#buffer-ownership-preview).

## Plan and status

General-purpose native computation is a design goal. The core plan requires typed IR, explicit layout, ownership before dynamic storage, and reproducible tests. The previous checkpoint has typed local slots and explicit multi-file compilation. Full import namespaces and general-purpose ownership are not finished. This checkpoint brings forward a restricted local-owner byte buffer solely to establish the required memory and exercise cleanup. It does not finalize collection syntax or a general borrowing/move system.

## Restricted buffer model

```text
fn main
    var tape = buffer()
    buffer_push(tape, 42)
    print(buffer_empty(tape))
    print(buffer_pop(tape))
```

Expected stdout: false, then 42 on separate lines. Each constructor creates a unique mutable local owner. No explicit type annotation, pointer, manual free or new grammar construct. A buffer cannot be assigned, copied, passed to a user/foreign function, returned, compared, or printed directly; operation arguments must identify a local owner. The four builtin names are reserved for these operations; a local shadow follows existing call resolution rules. Push accepts Integer 0..255, pop returns Integer, empty returns Boolean. No fixed total length counter: allocation grows in linked 256-byte chunks. Pop frees empty chunks; scope exit frees remaining chunks and the owner. Cleanup is in reverse declaration order, including loop iterations and early returns; return expressions are evaluated before cleanup. Process-terminating runtime errors do not unwind, and the OS reclaims process memory. No recoverable allocation-error semantics are promised yet.

E111 rejects unsupported ownership operations; E104 rejects wrong arity, E103 rejects wrong scalar argument types. Runtime errors: R004 allocation failure, R005 empty pop, R006 out-of-range byte; exit 1. Existing Integer overflow remains checked, existing C ABI unchanged. Only the existing system allocator is used, no additional user-installed runtime.

## Constructive universality argument

Under the conventional idealization of unbounded available storage, a finite control with two unbounded stacks simulates a Turing machine. See [Helsinki University of Technology, two-stack construction](https://www.tcs.hut.fi/Studies/T-79.148/2003S/harj/soln9.pdf).

Use a fixed universal machine with a finite alphabet encoded in bytes (or encode each tape symbol by a fixed-length group of bytes). Represent its finite state with Integer and its currently scanned symbol with a scalar. Store the symbols to the left of the head in one buffer, nearest first at the top, and the symbols to the right in a second buffer, nearest first at the top. An empty stack means the unvisited tape is blank.

For every transition, select the rule by state and scanned symbol using if/else, write the new symbol and update state. A right move pushes the written symbol to the left buffer and pops the right buffer (blank if empty). A left move does the converse. A stationary transition changes the symbol without moving the stacks. A while loop repeats until a halting state, or continues forever when the simulated machine does. Induction on steps preserves the tape representation and state, hence preserves computation and halting. The finite transition table can be expressed in existing Niron branches. Finite input can be encoded in the initial pushes in the generated source; general runtime input is a separate planned feature. No FFI, recursion, arbitrary-precision Integer, generics or async is needed for this construction. This establishes universality of the idealized buffer semantics, not an infinite physical RAM or proof of compiler correctness. The implementation and proof are distinct: execution tests must pass before describing this checkpoint as verified.

## Validation

- examples/turing.niron: a finite-control two-way tape machine increments 111 to 1000, traversing both sides and an implicit blank.
- examples/buffers.nrn: 1025 pushes cross multiple chunks, transfer between two independent buffers, validate order, allocate inside a loop, and recurse with early returns.
- CLI tests: execute and format both, reject invalid alias/copy/constructor/type/assignment cases, check runtime errors.
- Linux sanitizer test: compile the real example with the compiler and instrumented C runtime, check leaks/undefined behavior on a normal exit.
- Portable Windows diagnostic script: run both examples without external toolchains.
- Preserve all earlier tests. Memory and performance limits of physical systems remain; broader ownership, files, dynamic Text, arrays and modules are still planned.

Unlike Python lists or Rust Vec, this first facility only exposes stack operations on a local owner. That is sufficient for the proof, with fewer ownership rules. Future work can generalize this after module resolution and layout decisions. Do not equate this example with a universal-machine interpreter or claim that a finite test proves universality.
