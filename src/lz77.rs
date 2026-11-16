//! LZ77 factorization (reference implementations).
//!
//! The factorization used throughout is the one of Kosoy 2026a,
//! Definition 4.4 (equivalently Avnery 2026, Definition 1): the word is cut
//! greedily into phrases, each of which is either
//!
//! * a single symbol that does not occur earlier (a *literal*), or
//! * the longest prefix of the remaining suffix that has an occurrence
//!   starting at an earlier position (a *copy*).
//!
//! The earlier occurrence may overlap the phrase itself: `aaaa` factors as
//! `a | aaa`, the second phrase being copied from position 0.
//!
//! Nothing in the predictors depends on this module; it exists so that their
//! behaviour can be checked against an independent computation of the
//! factorization and of the LZ77 complexity `z`.

use crate::Symbol;

/// One phrase of an LZ77 factorization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Phrase {
    /// Position of the first symbol of the phrase.
    pub start: usize,
    /// Number of symbols in the phrase (at least 1).
    pub len: usize,
    /// For a copy, the starting position of an earlier occurrence (the
    /// leftmost one); `None` for a literal.
    pub source: Option<usize>,
}

/// The LZ77 factorization, computed directly from the definition.
///
/// Quadratic time (cubic on very repetitive inputs); meant for short inputs
/// in tests. See [`factorize`] for long inputs.
pub fn factorize_naive(x: &[Symbol]) -> Vec<Phrase> {
    let n = x.len();
    let mut phrases = Vec::new();
    let mut i = 0;
    while i < n {
        // The longest prefix of x[i..] with an occurrence starting before i.
        let mut best = 0;
        let mut source = None;
        for j in 0..i {
            let mut l = 0;
            while i + l < n && x[j + l] == x[i + l] {
                l += 1;
            }
            if l > best {
                best = l;
                source = Some(j);
            }
        }
        // best == 0 means that x[i] does not occur earlier: a literal.
        let len = best.max(1);
        phrases.push(Phrase { start: i, len, source });
        i += len;
    }
    phrases
}

const NONE: u32 = u32::MAX;

/// Alphabets up to this size get a dense transition table.
const DENSE_ALPHABET: usize = 16;

/// The transition function of the suffix automaton.
enum Transitions {
    /// `table[state * sigma + c]`: compact and fast for small alphabets.
    Dense { sigma: usize, table: Vec<u32> },
    /// For each state, its transitions sorted by symbol: for large alphabets.
    Sparse(Vec<Vec<(u32, u32)>>),
}

impl Transitions {
    fn new(sigma: usize, states: usize) -> Self {
        if sigma <= DENSE_ALPHABET {
            Transitions::Dense { sigma, table: vec![NONE; states * sigma] }
        } else {
            Transitions::Sparse(vec![Vec::new(); states])
        }
    }

    fn get(&self, state: usize, c: u32) -> u32 {
        match self {
            Transitions::Dense { sigma, table } => table[state * sigma + c as usize],
            Transitions::Sparse(lists) => match lists[state].binary_search_by_key(&c, |&(a, _)| a) {
                Ok(k) => lists[state][k].1,
                Err(_) => NONE,
            },
        }
    }

    fn set(&mut self, state: usize, c: u32, to: u32) {
        match self {
            Transitions::Dense { sigma, table } => table[state * *sigma + c as usize] = to,
            Transitions::Sparse(lists) => match lists[state].binary_search_by_key(&c, |&(a, _)| a) {
                Ok(k) => lists[state][k].1 = to,
                Err(k) => lists[state].insert(k, (c, to)),
            },
        }
    }

    fn copy_state(&mut self, from: usize, to: usize) {
        match self {
            Transitions::Dense { sigma, table } => {
                table.copy_within(from * *sigma..(from + 1) * *sigma, to * *sigma);
            }
            Transitions::Sparse(lists) => lists[to] = lists[from].clone(),
        }
    }
}

/// The LZ77 factorization, computed with a suffix automaton.
///
/// Runs in `O(n log σ)` time, where `σ` is the number of distinct symbols.
/// For `σ <= 16` it uses about `8 n (σ + 3)` bytes, which makes inputs of
/// tens of millions of symbols over small alphabets practical. Produces
/// exactly the same phrases as [`factorize_naive`] (the tests check this),
/// including the leftmost source of every copy.
pub fn factorize(x: &[Symbol]) -> Vec<Phrase> {
    let n = x.len();
    assert!(n < (NONE / 2) as usize, "input too long for the suffix automaton");
    if n == 0 {
        return Vec::new();
    }
    // Compact the alphabet to 0..sigma.
    let mut alphabet: Vec<Symbol> = x.to_vec();
    alphabet.sort_unstable();
    alphabet.dedup();
    let sigma = alphabet.len();
    let codes: Vec<u32> =
        x.iter().map(|s| alphabet.binary_search(s).expect("symbol is in the alphabet") as u32).collect();

    // Suffix automaton of x (Blumer et al. 1985), with, for every state, the
    // end position of the first occurrence of its strings.
    let cap = 2 * n;
    let mut next = Transitions::new(sigma, cap);
    let mut link = vec![NONE; cap];
    let mut len = vec![0u32; cap];
    let mut first_end = vec![0u32; cap];
    let mut states = 1usize; // state 0 is the initial state
    let mut last = 0usize;
    for (pos, &c) in codes.iter().enumerate() {
        let cur = states;
        states += 1;
        len[cur] = len[last] + 1;
        first_end[cur] = pos as u32;
        let mut p = last as u32;
        while p != NONE && next.get(p as usize, c) == NONE {
            next.set(p as usize, c, cur as u32);
            p = link[p as usize];
        }
        if p == NONE {
            link[cur] = 0;
        } else {
            let q = next.get(p as usize, c) as usize;
            if len[p as usize] + 1 == len[q] {
                link[cur] = q as u32;
            } else {
                let clone = states;
                states += 1;
                len[clone] = len[p as usize] + 1;
                next.copy_state(q, clone);
                link[clone] = link[q];
                first_end[clone] = first_end[q];
                while p != NONE && next.get(p as usize, c) == q as u32 {
                    next.set(p as usize, c, clone as u32);
                    p = link[p as usize];
                }
                link[q] = clone as u32;
                link[cur] = clone as u32;
            }
        }
        last = cur;
    }

    // Greedy parsing: from position i, follow x[i], x[i + 1], ... in the
    // automaton for as long as the string read so far first occurs before i.
    let mut phrases = Vec::new();
    let mut i = 0;
    while i < n {
        let mut state = 0usize;
        let mut l = 0usize;
        while i + l < n {
            let to = next.get(state, codes[i + l]) as usize;
            // x[i..=i + l] first occurs ending at first_end[to], hence
            // starting at first_end[to] - l; it is an earlier occurrence iff
            // that is smaller than i.
            if (first_end[to] as usize) < i + l {
                state = to;
                l += 1;
            } else {
                break;
            }
        }
        if l == 0 {
            phrases.push(Phrase { start: i, len: 1, source: None });
            i += 1;
        } else {
            let source = first_end[state] as usize + 1 - l;
            phrases.push(Phrase { start: i, len: l, source: Some(source) });
            i += l;
        }
    }
    phrases
}

/// The LZ77 complexity `z(x)`: the number of phrases of the factorization.
pub fn complexity(x: &[Symbol]) -> u64 {
    factorize(x).len() as u64
}

/// Checks that `phrases` is the greedy LZ77 factorization of `x`, straight
/// from the two conditions of the definition. Used by the tests.
pub fn is_greedy_factorization(x: &[Symbol], phrases: &[Phrase]) -> bool {
    let n = x.len();
    let mut pos = 0;
    for (k, f) in phrases.iter().enumerate() {
        if f.start != pos || f.len == 0 || pos + f.len > n {
            return false;
        }
        let occurs_before = |len: usize| (0..pos).any(|j| (0..len).all(|d| pos + d < n && x[j + d] == x[pos + d]));
        match f.source {
            None => {
                // A literal: a single symbol with no earlier occurrence.
                if f.len != 1 || x[..pos].contains(&x[pos]) {
                    return false;
                }
            }
            Some(j) => {
                if j >= pos || (0..f.len).any(|d| x[j + d] != x[pos + d]) {
                    return false;
                }
            }
        }
        // Maximality: except for the last phrase, one more symbol would no
        // longer have an earlier occurrence.
        let is_last = k + 1 == phrases.len();
        if !is_last && f.source.is_some() && occurs_before(f.len + 1) {
            return false;
        }
        if is_last && pos + f.len != n {
            return false;
        }
        pos += f.len;
    }
    pos == n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seq;

    fn lens(x: &[Symbol]) -> Vec<usize> {
        factorize_naive(x).iter().map(|f| f.len).collect()
    }

    fn word(s: &str) -> Vec<Symbol> {
        s.bytes().map(Symbol::from).collect()
    }

    #[test]
    fn small_examples() {
        assert!(factorize_naive(&[]).is_empty());
        assert!(factorize(&[]).is_empty());
        // a | aaa : the copy overlaps its source.
        assert_eq!(lens(&word("aaaa")), vec![1, 3]);
        let f = factorize_naive(&word("aaaa"));
        assert_eq!(f[1], Phrase { start: 1, len: 3, source: Some(0) });
        // a | b | ababab
        assert_eq!(lens(&word("abababab")), vec![1, 1, 6]);
        // a | b | r | a | c | a | d | abra
        assert_eq!(lens(&word("abracadabra")), vec![1, 1, 1, 1, 1, 1, 1, 4]);
        // a | b | a | aba | baaba | ab   (Fibonacci word, 13 symbols)
        let fib: Vec<Symbol> = seq::fibonacci_word(13);
        assert_eq!(lens(&fib), vec![1, 1, 1, 3, 5, 2]);
    }

    #[test]
    fn suffix_automaton_agrees_with_the_definition() {
        let mut inputs: Vec<Vec<Symbol>> = Vec::new();
        for seed in 0..40 {
            // Alphabets on both sides of the dense/sparse switch.
            let sigma = [2, 2, 3, 4, 7, 16, 17, 50, 5000][seed as usize % 9];
            inputs.push(seq::random(sigma, seed, 1 + (seed as usize * 37) % 400));
            inputs.push(seq::random_repetitive(sigma, seed, 1 + (seed as usize * 53) % 600));
        }
        inputs.push(seq::take(seq::thue_morse, 700));
        inputs.push(seq::take(seq::rudin_shapiro, 700));
        inputs.push(seq::fibonacci_word(700));
        inputs.push(seq::quadratic_growth_word(700));
        inputs.push(seq::periodic(&[3, 1, 4, 1, 5], 500));
        inputs.push(vec![9; 300]);
        for x in &inputs {
            let naive = factorize_naive(x);
            assert!(is_greedy_factorization(x, &naive));
            assert_eq!(factorize(x), naive);
        }
    }

    #[test]
    fn every_prefix_of_a_short_word() {
        let x = seq::random_repetitive(3, 99, 120);
        for k in 0..=x.len() {
            let naive = factorize_naive(&x[..k]);
            assert!(is_greedy_factorization(&x[..k], &naive));
            assert_eq!(factorize(&x[..k]), naive);
        }
    }

    #[test]
    fn complexity_of_structured_words_is_logarithmic() {
        // z(x[..n]) = O(log n) for automatic and Sturmian words
        // (Kosoy 2026a, Appendix G).
        let n = 1 << 16;
        assert!(complexity(&seq::take(seq::thue_morse, n)) <= 2 * 16 + 2);
        assert!(complexity(&seq::fibonacci_word(n)) <= 2 * 16 + 2);
        // ... and Θ(√n) for the quadratic-growth morphic word.
        let z = complexity(&seq::quadratic_growth_word(n)) as f64;
        let root = (n as f64).sqrt();
        assert!(z > 0.5 * root && z < 4.0 * root, "z = {z}");
    }
}
