//! Yardsticks: three textbook predictors, a few lines each, to read the
//! numbers of the real predictors against. They are not implementations of
//! PPM, CTW or LZ78; see BENCHMARKS.md for those.

use std::collections::HashMap;

use strpred::{Predictor, Symbol};

/// The symbols that followed one context, and the most frequent of them
/// (the smallest one in a tie).
#[derive(Debug, Clone, Default)]
struct Followers {
    counts: Vec<(Symbol, u64)>,
    best: Option<(u64, Symbol)>,
}

impl Followers {
    fn add(&mut self, symbol: Symbol) {
        let count = match self.counts.iter_mut().find(|(s, _)| *s == symbol) {
            Some((_, count)) => {
                *count += 1;
                *count
            }
            None => {
                self.counts.push((symbol, 1));
                1
            }
        };
        if self.best.is_none_or(|(most, held)| count > most || (count == most && symbol < held)) {
            self.best = Some((count, symbol));
        }
    }

    fn favourite(&self) -> Option<Symbol> {
        self.best.map(|(_, symbol)| symbol)
    }
}

/// Predicts the symbol seen most often so far.
#[derive(Debug, Clone, Default)]
pub struct Majority(Followers);

impl Predictor for Majority {
    fn predict(&self) -> Option<Symbol> {
        self.0.favourite()
    }
    fn update(&mut self, symbol: Symbol) {
        self.0.add(symbol);
    }
}

/// Predicts that the last symbol repeats.
#[derive(Debug, Clone, Default)]
pub struct Last(Option<Symbol>);

impl Predictor for Last {
    fn predict(&self) -> Option<Symbol> {
        self.0
    }
    fn update(&mut self, symbol: Symbol) {
        self.0 = Some(symbol);
    }
}

/// Context statistics of order at most `k`, with back-off: predicts the
/// symbol that most often followed the longest suffix of the past, of
/// length at most `k`, that has occurred before (the scheme known as
/// all-k-th-order Markov).
#[derive(Debug, Clone)]
pub struct Backoff {
    /// The last `k` symbols, oldest first.
    recent: Vec<Symbol>,
    /// `tables[j]`: the followers of every context of length `j` seen.
    tables: Vec<HashMap<Vec<Symbol>, Followers>>,
}

impl Backoff {
    /// Statistics of all orders up to `k`.
    pub fn new(k: usize) -> Self {
        Backoff { recent: Vec::with_capacity(k + 1), tables: vec![HashMap::new(); k + 1] }
    }

    /// The last `j` symbols.
    fn context(&self, j: usize) -> &[Symbol] {
        &self.recent[self.recent.len() - j..]
    }
}

impl Predictor for Backoff {
    fn predict(&self) -> Option<Symbol> {
        (0..=self.recent.len()).rev().find_map(|j| self.tables[j].get(self.context(j)).and_then(Followers::favourite))
    }

    fn update(&mut self, symbol: Symbol) {
        for j in 0..=self.recent.len() {
            let context = &self.recent[self.recent.len() - j..];
            match self.tables[j].get_mut(context) {
                Some(followers) => followers.add(symbol),
                None => {
                    let mut followers = Followers::default();
                    followers.add(symbol);
                    self.tables[j].insert(context.to_vec(), followers);
                }
            }
        }
        // Keep the last `k` symbols.
        let k = self.tables.len() - 1;
        if k > 0 {
            if self.recent.len() == k {
                self.recent.remove(0);
            }
            self.recent.push(symbol);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guesses<P: Predictor>(mut p: P, x: &[Symbol]) -> Vec<Option<Symbol>> {
        x.iter()
            .map(|&c| {
                let guess = p.predict();
                p.update(c);
                guess
            })
            .collect()
    }

    #[test]
    fn majority_and_last() {
        let x = [3, 1, 1, 3, 3, 2];
        assert_eq!(guesses(Majority::default(), &x), [None, Some(3), Some(1), Some(1), Some(1), Some(3)]);
        assert_eq!(guesses(Last::default(), &x), [None, Some(3), Some(1), Some(1), Some(3), Some(3)]);
    }

    #[test]
    fn backoff_uses_the_longest_context_seen() {
        // Order 0 is the majority vote.
        let x = [3, 1, 1, 3, 3, 2, 2, 2];
        assert_eq!(guesses(Backoff::new(0), &x), guesses(Majority::default(), &x));
        // Order 2 on 0 1 0 0 1 0 0 1: after "0 1" comes 0, after "1 0" comes
        // 0, after "0 0" comes 1.
        let x = [0, 1, 0, 0, 1, 0, 0, 1, 0, 0];
        let expected = [
            None,    // nothing seen
            Some(0), // order 0: only 0 seen
            Some(0), // context "1" is new; order 0: 0 and 1 tie, the smaller wins
            Some(1), // context "0" was followed by 1
            Some(0), // "0 0" is new; "0" was followed by 1 and 0: tie, 0
            Some(0), // "0 1" was followed by 0
            Some(0), // "1 0" was followed by 0
            Some(1), // "0 0" was followed by 1
            Some(0), // "0 1" -> 0
            Some(0), // "1 0" -> 0
        ];
        assert_eq!(guesses(Backoff::new(2), &x), expected);
        // A periodic word is learned after one period plus the order.
        let x: Vec<Symbol> = (0..60).map(|t| [0, 1, 1, 0, 2, 1, 0][t % 7]).collect();
        let wrong = guesses(Backoff::new(3), &x).iter().zip(&x).skip(12).filter(|(g, c)| **g != Some(**c)).count();
        assert_eq!(wrong, 0);
    }
}
