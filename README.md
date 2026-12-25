# silo-core

**Core math silo for the SuperInstance ternary fleet.**

## Install

```sh
cargo add silo-core
```

or in Cargo.toml:

```toml
[dependencies]
silo-core = "0.1.2"
```

Latest release: **0.1.2** — [docs.rs](https://docs.rs/silo-core) · [source](https://github.com/SuperInstance/silo-core) · [CHANGELOG](CHANGELOG.md)

## Version history

| Version | Released | What changed |
|---|---|---|
| 0.1.2 | 2026-12-25 | Released 2026-12-25. |
| 0.1.1 | 2026-12-25 | `convolve` adds up a whole row of ordinary numbers and takes them mod 3 once at the end, instead of reducing every product as it goes. The r |
| 0.1.0 | 2026-12-24 | Released 2026-12-24. |


Separates pure Z₃ computation (the **Silo**) from the Pincher reflex runtime.
Ternary math crates are meant to depend on `silo-core` → `ternary-types`,
forming a clean dependency hierarchy.

It is small: polynomials, 3×3 determinants, convolution, distances, differences
and entropy over the three trits, with no `unsafe` code and one dependency.

```toml
[dependencies]
silo-core = "0.1"
```

Until it is on crates.io, use `silo-core = { git = "https://github.com/SuperInstance/silo-core" }`.

## Architecture

```text
┌──────────────────────────────────────────────────┐
│              Pincher (reflex runtime)             │
│    Vector DB, reflexes, agents, persistence      │
├──────────────────────────────────────────────────┤
│              ternary-math-crates                  │
│  (matmul, conv, fuse, hmm, knn, prune, …)       │
├─────────────────── SILO ─────────────────────────┤
│                  silo-core                        │
│   Core algebra, geometry, analysis on Z₃         │
├──────────────────────────────────────────────────┤
│                ternary-types                      │
│    Ternary enum, TritVector, Matrix, PackedTrits │
└──────────────────────────────────────────────────┘
```

| Layer | Role | Dependencies |
|-------|------|--------------|
| **Silo** (`silo-core`) | Pure math on Z₃ | `ternary-types` only |
| **Pincher** | Runtime, reflexes, persistence | `ternary-types` today; `silo-core` by design |

The diagram is the design. Today Pincher lists `silo-core` in its workspace
manifest but none of its crates calls it yet.

## The Silo Pattern

The Silo/Pincher separation solves the "Ternary Connection Gap":

1. **Silo** owns the math — algebra, geometry, analysis, and invariants.
   - Has zero knowledge of Pincher
   - Ships pure computations that can run anywhere
   - Is the canonical source of truth for Z₃ operations

2. **Pincher** owns the runtime — vector database, reflex engine, persistence.
   - Is meant to depend on the Silo for math
   - Adds state, persistence, and real-time reactivity

3. **Ternary crates** (the math-stack crates) operate in the Silo layer.
   - Each depends on `ternary-types` for the shared type schema
   - Each can optionally depend on `silo-core` for higher-level math

## Modules

| Module | Description |
|--------|-------------|
| `algebra` | Polynomial evaluation, matrix invariants, convolution over Z₃, float quantization |
| `geometry` | Distances (L1, squared L2, L∞), rotations, reflections, ternary spheres |
| `analysis` | Discrete calculus, autocorrelation, entropy, local extrema |

## Usage

```rust
use silo_core::Ternary::{Positive, Negative, Neutral};
use silo_core::algebra::dot;
use silo_core::geometry::manhattan_distance;
use silo_core::analysis::ternary_entropy;

let a = [Positive, Negative, Neutral];
let b = [Positive, Positive, Neutral];

// Arithmetic is mod 3: (+1) + (-1) + 0 = 0
assert_eq!(dot(&a, &b), Neutral);

// Distances use the integers -1, 0, +1
let d = manhattan_distance(&a, &b);
assert_eq!(d, 2);
println!("Manhattan distance: {d}");

let h = ternary_entropy(&[Positive, Negative, Neutral, Positive]);
println!("Entropy: {h:.3} bits");
```

Functions that take two vectors of the same kind (`dot`, the distances) panic if
the lengths differ.

`Ternary`, `TritVector`, `TernaryMatrix`, `PackedTrits` and `TernaryError` are
re-exported from [`ternary-types`](https://github.com/SuperInstance/ternary-types),
so a new major version of that crate is a new major version of this one.

```bash
cargo test
```

## Connectivity

`silo-core` is meant to be the structural hub that connects the fleet:

- `ternary-types` → shared type schema
- `silo-core` → shared math operations
- Fleet crates → consume both

Target (a goal, not a measurement): **>80%** of ternary crates connected to
`silo-core` / `ternary-types`.

## License

Licensed under the [MIT License](LICENSE).
