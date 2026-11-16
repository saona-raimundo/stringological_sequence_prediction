//! Burrows-Wheeler transform by brute force (a test oracle).
//!
//! Notation follows Avnery 2026, §2.4. For a word `U`, let `Y = U$` where the
//! sentinel `$` is smaller than every symbol. The suffix array lists the
//! suffixes of `Y` in lexicographic order, and the BWT `L` lists the symbol
//! *preceding* each of them, the suffix `Y` itself being preceded by `$`.
//!
//! The predictors never call this module: they maintain the same transform
//! incrementally and in compressed form. The tests compare the two.

use crate::Symbol;

/// The suffix array of `Y = U$`: `sa[j]` is the starting position of the
/// `j`-th smallest suffix. It has `|U| + 1` entries and `sa[0] = |U|`.
pub fn suffix_array(u: &[Symbol]) -> Vec<usize> {
    let mut sa: Vec<usize> = (0..=u.len()).collect();
    // A suffix of U$ is smaller than another iff the corresponding suffix of
    // U is lexicographically smaller, a proper prefix counting as smaller
    // (because $ is the smallest symbol). That is exactly the order on slices.
    sa.sort_by(|&i, &j| u[i..].cmp(&u[j..]));
    sa
}

/// The BWT of `Y = U$`, with `None` standing for the sentinel.
pub fn bwt(u: &[Symbol]) -> Vec<Option<Symbol>> {
    suffix_array(u).into_iter().map(|i| if i == 0 { None } else { Some(u[i - 1]) }).collect()
}

/// The suffix-array interval `[a, b)` of the rows of `Y = U$` whose suffixes
/// start with `pattern` (Avnery 2026, §2.4). The empty pattern matches every
/// row; a pattern that does not occur gives an empty interval `a == b`.
pub fn interval(u: &[Symbol], pattern: &[Symbol]) -> (usize, usize) {
    let sa = suffix_array(u);
    let smaller = sa.iter().filter(|&&i| !u[i..].starts_with(pattern) && &u[i..] < pattern).count();
    let matching = sa.iter().filter(|&&i| u[i..].starts_with(pattern)).count();
    (smaller, smaller + matching)
}

/// Number of maximal runs of equal entries.
pub fn runs<T: PartialEq>(l: &[T]) -> usize {
    if l.is_empty() { 0 } else { 1 + l.windows(2).filter(|w| w[0] != w[1]).count() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(s: &str) -> Vec<Symbol> {
        s.bytes().map(Symbol::from).collect()
    }

    fn show(l: &[Option<Symbol>]) -> String {
        l.iter().map(|c| c.map_or('$', |c| char::from(c as u8))).collect()
    }

    #[test]
    fn banana() {
        // The textbook example: BWT(banana$) = annb$aa.
        let u = word("banana");
        assert_eq!(suffix_array(&u), vec![6, 5, 3, 1, 0, 4, 2]);
        assert_eq!(show(&bwt(&u)), "annb$aa");
        assert_eq!(interval(&u, &word("ana")), (2, 4));
        assert_eq!(interval(&u, &word("a")), (1, 4));
        // "nab" does not occur; it would sort after "na$" and before "nana$".
        assert_eq!(interval(&u, &word("nab")), (6, 6));
        assert_eq!(interval(&u, &[]), (0, 7));
        assert_eq!(runs(&bwt(&u)), 5);
    }

    #[test]
    fn empty_word() {
        assert_eq!(bwt(&[]), vec![None]);
        assert_eq!(interval(&[], &[]), (0, 1));
    }
}
