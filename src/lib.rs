//! # silo-core
//!
//! **Core math silo for the SuperInstance ternary fleet.**
//!
//! Separates pure Z₃ computation (the Silo) from the Pincher reflex runtime.
//! Ternary math crates are meant to depend on `silo-core` → `ternary-types`,
//! forming a clean dependency hierarchy (the design, not a survey of what
//! depends on what today):
//!
//! ```text
//! ┌─────────────────────────────────────────────┐
//! │               Pincher (runtime)              │
//! │  Vector DB, reflexes, agents, persistence   │
//! ├─────────────────────────────────────────────┤
//! │              ternary-math-crates             │
//! │  (matmul, conv, fuse, hmm, knn, prune, …)  │
//! ├─────────────────── SILO ────────────────────┤
//! │                silo-core                     │
//! │   Core algebra, geometry, analysis on Z₃    │
//! ├─────────────────────────────────────────────┤
//! │              ternary-types                   │
//! │      Ternary enum, TritVector, Matrix       │
//! └─────────────────────────────────────────────┘
//! ```
//!
//! ## Silo vs Pincher
//!
//! | Layer | Role | Dependencies |
//! |-------|------|--------------|
//! | **Silo** | Pure math on Z₃ | `ternary-types` only |
//! | **Pincher** | Runtime, reflexes, persistence | `ternary-types` today; `silo-core` by design |

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod algebra;
pub mod analysis;
pub mod geometry;

// Re-export ternary-types for convenience
pub use ternary_types::{PackedTrits, Ternary, TernaryError, TernaryMatrix, TritVector};

/// Short aliases for Ternary variants.
pub mod trits {
    pub use ternary_types::Ternary::{Negative, Neutral, Positive};
}

// Compile and run every Rust example in the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
