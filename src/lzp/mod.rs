//! Lempel-Ziv prediction.
//!
//! # The predictor
//!
//! **LZP**, the Lempel-Ziv Plurality predictor of Kosoy 2026a (§4.3), keeps
//! the LZ77 factorization of the history. To guess the next symbol it takes
//! the last phrase `P` of that factorization, looks up every *earlier*
//! occurrence of `P` in the history, and predicts the symbol that most often
//! comes right after one of them. Each earlier occurrence is a hypothesis
//! about where the current phrase is being copied from; a hypothesis that
//! mispredicts is dropped, and when none is left a new phrase begins.
//!
//! **Guarantee.** On every sequence `x` of length `n >= 1`,
//!
//! ```text
//! mistakes(x) <= z(x) (log2 n + 1)
//! ```
//!
//! where `z(x)` is the number of LZ77 phrases of `x` (Kosoy 2026a,
//! Theorem 4.6). There is no assumption on `x`: the bound is small exactly
//! when `x` is highly repetitive. Automatic sequences, Sturmian words and
//! most morphic sequences have `z = O(log n)`, hence `O(log² n)` mistakes.
//!
//! **LZM**, the Lempel-Ziv Majority predictor of Avnery 2026 (§4.3), only
//! promises to predict a symbol that holds a *strict majority* of the votes.
//! The proof of the bound uses nothing else, so LZM satisfies it too.
//!
//! # The implementations
//!
//! * [`RlbwtLzp`] and [`RlbwtLzm`] are the efficient ones (Avnery 2026,
//!   Algorithms 1 and 2). Their state is a run-length encoded BWT of the
//!   reversed history: `O(log r)` time per symbol for LZM and `O(σ log r)`
//!   for LZP, in `O(r)` words, where `r = O(z log z log n)` is the number of
//!   runs of the BWT.
//! * [`DefinitionLzp`] and [`VoterListLzp`] compute the same predictions
//!   from the explicit history. They are the oracles the efficient versions
//!   are tested against.

pub mod reference;
pub mod rlbwt;

pub use reference::{DefinitionLzp, VoterListLzp};
pub use rlbwt::{RlbwtLzm, RlbwtLzp, RlbwtState};
