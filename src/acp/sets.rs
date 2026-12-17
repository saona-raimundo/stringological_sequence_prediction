//! ACP on sets of positions, for any step pairs.

use std::collections::VecDeque;
use std::sync::Arc;

use super::{Chain, Level, Starts, Steps, Tally, default_steps, gain};
use crate::{Predictor, Symbol};

/// Positions of the history.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Set {
    /// In increasing order. A set with at most one position for every 64 of
    /// the history is kept so.
    List(Vec<u32>),
    /// One bit for every position.
    Bits(Vec<u64>),
}

/// The positions in a bit vector, in increasing order.
fn ones(bits: &[u64]) -> impl Iterator<Item = usize> {
    bits.iter().enumerate().flat_map(|(k, &word)| {
        std::iter::successors((word != 0).then_some(word), |&w| {
            let rest = w & (w - 1);
            (rest != 0).then_some(rest)
        })
        .map(move |w| 64 * k + w.trailing_zeros() as usize)
    })
}

/// `{ i + step : i in both, i + step < limit }`, as bits.
fn shifted(left: &[u64], right: &[u64], step: usize, limit: usize) -> Vec<u64> {
    let (skip, up) = (step / 64, step % 64);
    let mut out = vec![0u64; limit.div_ceil(64)];
    if skip >= out.len() {
        return out;
    }
    let both = left.iter().zip(right).map(|(l, r)| l & r);
    if up == 0 {
        for (word, both) in out[skip..].iter_mut().zip(both) {
            *word = both;
        }
    } else {
        for (word, both) in out[skip..].iter_mut().zip(both.clone()) {
            *word = both << up;
        }
        for (word, both) in out[skip + 1..].iter_mut().zip(both) {
            *word |= both >> (64 - up);
        }
    }
    if !limit.is_multiple_of(64)
        && let Some(last) = out.last_mut()
    {
        *last &= (1 << (limit % 64)) - 1;
    }
    out
}

/// The history, by position and by symbol. Symbols are known by their
/// numbers in the tally.
#[derive(Debug, Clone, Default)]
struct History {
    /// The symbol at every position.
    text: Vec<u32>,
    /// The positions of every symbol, in increasing order.
    places: Vec<Vec<u32>>,
    /// The same as bits, for the symbols that have had more than one position
    /// in 64; empty for the others.
    bits: Vec<Vec<u64>>,
    /// The numbers of the symbols with bits.
    frequent: Vec<u32>,
    /// The number of positions of the symbols without bits.
    rare: usize,
}

impl History {
    fn len(&self) -> usize {
        self.text.len()
    }

    /// The length of a bit vector over the history.
    fn words(&self) -> usize {
        self.len().div_ceil(64)
    }

    fn push(&mut self, number: u32) {
        let (j, c) = (self.len(), number as usize);
        assert!(j < u32::MAX as usize / 2, "the history is too long");
        if c == self.places.len() {
            self.places.push(Vec::new());
            self.bits.push(Vec::new());
        }
        self.text.push(number);
        self.places[c].push(j as u32);
        self.rare += 1;
        let words = self.words();
        if !self.bits[c].is_empty() {
            self.rare -= 1;
            self.bits[c].resize(words, 0);
            self.bits[c][j / 64] |= 1 << (j % 64);
        } else if self.places[c].len() > words {
            self.rare -= self.places[c].len();
            self.frequent.push(number);
            let mut bits = vec![0; words];
            for &i in &self.places[c] {
                bits[i as usize / 64] |= 1 << (i % 64);
            }
            self.bits[c] = bits;
        }
    }

    /// Takes the last symbol back. Returns whether it was the only position
    /// of the symbol, which is then forgotten: the symbol numbered last.
    fn pop(&mut self) -> bool {
        let c = self.text.pop().expect("a symbol to take back") as usize;
        let j = self.len();
        self.places[c].pop();
        if self.bits[c].is_empty() {
            self.rare -= 1;
        } else {
            // A symbol keeps its bits, even if it would not get them now.
            self.bits[c][j / 64] &= !(1 << (j % 64));
        }
        if self.places[c].is_empty() {
            debug_assert_eq!(c + 1, self.places.len());
            self.places.pop();
            if !self.bits.pop().expect("as many as places").is_empty() {
                self.frequent.retain(|&number| number as usize != c);
            }
            return true;
        }
        false
    }

    /// The positions `i + step < limit` for the positions `i` of the symbol.
    fn starts(&self, number: u32, step: usize, limit: usize) -> (Set, u64) {
        let places = &self.places[number as usize];
        let count = places.partition_point(|&i| i as usize + step < limit);
        let bits = &self.bits[number as usize];
        let set = if count <= self.words() || bits.is_empty() {
            Set::List(places[..count].iter().map(|&i| i + step as u32).collect())
        } else {
            Set::Bits(shifted(bits, bits, step, limit))
        };
        (set, count as u64)
    }

    /// Replaces a set by the positions `i + step < limit` for its positions
    /// `i` of the symbol, and returns how many they are.
    fn keep(&self, set: &mut Set, number: u32, step: usize, limit: usize) -> u64 {
        match set {
            Set::List(list) => {
                list.retain_mut(|i| {
                    let right = self.text[*i as usize] == number;
                    *i += step as u32;
                    right && (*i as usize) < limit
                });
                list.len() as u64
            }
            Set::Bits(bits) => {
                let symbol = &self.bits[number as usize];
                if symbol.is_empty() {
                    // Few positions have the symbol: look each of them up.
                    let list: Vec<u32> = self.places[number as usize]
                        .iter()
                        .filter(|&&i| bits.get(i as usize / 64).is_some_and(|word| word >> (i % 64) & 1 == 1))
                        .map(|&i| i + step as u32)
                        .take_while(|&i| (i as usize) < limit)
                        .collect();
                    let count = list.len() as u64;
                    *set = Set::List(list);
                    return count;
                }
                let kept = shifted(bits, symbol, step, limit);
                let count: usize = kept.iter().map(|word| word.count_ones() as usize).sum();
                *set = if count <= self.words() {
                    Set::List(ones(&kept).map(|i| i as u32).collect())
                } else {
                    Set::Bits(kept)
                };
                count as u64
            }
        }
    }

    /// Adds `part` votes for the symbol of every position of the set.
    fn vote(&self, set: &Set, count: u64, part: u128, tally: &mut Tally) {
        match set {
            Set::List(list) => {
                for &i in list {
                    tally.add(self.text[i as usize], part);
                }
            }
            // Counting the positions of every symbol but one, which has those
            // that are left, takes fewer steps than looking every position up.
            // (Not all symbols are rare: there are more positions than that.)
            Set::Bits(bits) if bits.len() * self.frequent.len().saturating_sub(1) + self.rare < count as usize => {
                let (last, others) = self.frequent.split_last().expect("a symbol with bits");
                let mut left = count;
                for &number in others {
                    let both = bits.iter().zip(&self.bits[number as usize]);
                    let common: u64 = both.map(|(l, r)| u64::from((l & r).count_ones())).sum();
                    tally.add(number, part * u128::from(common));
                    left -= common;
                }
                if self.rare > 0 {
                    for (number, _) in self.bits.iter().enumerate().filter(|(_, bits)| bits.is_empty()) {
                        for &i in &self.places[number] {
                            if bits.get(i as usize / 64).is_some_and(|word| word >> (i % 64) & 1 == 1) {
                                tally.add(number as u32, part);
                                left -= 1;
                            }
                        }
                    }
                }
                tally.add(*last, part * u128::from(left));
            }
            Set::Bits(bits) => {
                for i in ones(bits) {
                    tally.add(self.text[i], part);
                }
            }
        }
    }
}

/// The sources of one class of targets, `None` when it has none. A copy of the
/// predictor shares them with the original until one of the two changes them.
type Class = Option<Arc<Chain<Set>>>;

/// The bytes that the sources of a class count for in the budget: those of
/// its positions, and 64 for every set.
fn size(sources: &Chain<Set>) -> usize {
    let positions = |set: &Set| match set {
        Set::List(list) => 4 * list.len(),
        Set::Bits(bits) => 8 * bits.len(),
    };
    sources.levels.iter().map(|level| 64 + positions(&level.set)).sum()
}

/// The bytes that the sources may count for, unless [`Acp::with_budget`] says
/// otherwise: so many at first, and so many more with every symbol.
const BUDGET: (usize, usize) = (1 << 25, 1 << 10);

/// A position that votes in the next round, as reported by [`Acp::sources`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Source {
    /// The steps of the equation.
    pub steps: Steps,
    /// The position, before the one to predict.
    pub position: usize,
    /// The votes it has.
    pub weight: u128,
}

/// A pair that was dropped, with its classes and their entries in
/// [`Acp::since`].
#[derive(Debug, Clone)]
struct Dropped {
    steps: Steps,
    classes: Vec<Class>,
    since: Vec<u64>,
}

/// What one update overwrote.
#[derive(Debug, Clone)]
struct Undo {
    /// The class of the target, for every pair.
    classes: Vec<Class>,
    /// Its entry in [`Acp::since`], if there are any.
    since: Vec<u64>,
    /// The pairs that the update dropped, in this order.
    dropped: Vec<Dropped>,
    stored: usize,
    ballot: Vec<(u32, u128)>,
    guess: Option<Symbol>,
    created: u128,
    alive: u128,
    mistakes: u64,
}

/// Arithmetic-Copy Plurality over any finite set of step pairs.
///
/// See the [module documentation](super) for the algorithm and its bound.
///
/// An update looks at one class for every pair. With `n` symbols read, a set
/// of a class takes the lesser of its size and `n / 64` steps, and a mistake
/// takes `n / 64` steps for every pair. On a sequence that the predictor has
/// understood few sources are left and an update takes a few steps for every
/// pair; on one that it never understands the time grows like `n` for every
/// symbol.
///
/// The sources have a budget, 32 MiB and 1 KiB more for every symbol read by
/// default. When they take more, the pair with the longest target step is
/// dropped for good, and the next one if that is not enough. A sequence that
/// the predictor understands does not come near it; on one that it does not
/// understand, the long steps go first. Theorem 1 holds for equations with
/// steps among the pairs that are left, with `|S|` as it was at first, because
/// dropping sources only makes the total weight smaller. With a budget of
/// `usize::MAX` it holds for all.
///
/// A copy takes one step for every class, and time for the history; it shares
/// the sources with the original. So the tolerant version,
/// [`Tolerant`](crate::noise::Tolerant)`<Acp>`, can afford its copies.
///
/// ```
/// use strpred::acp::Acp;
/// use strpred::lzp::RlbwtLzp;
/// use strpred::seq;
///
/// // Two automatic sequences and the Fibonacci word, one symbol of each in
/// // turn, after a preamble of 10 symbols.
/// let words = [
///     seq::take(seq::thue_morse, 10_000),
///     seq::take(seq::rudin_shapiro, 10_000),
///     seq::fibonacci_word(10_000),
/// ];
/// let mixed: Vec<u32> = (0..30_000).map(|t| words[t % 3][t / 3]).collect();
/// let x = [seq::random(2, 1, 10), mixed].concat();
///
/// let acp = strpred::run(&mut Acp::new(), x.iter().copied());
/// let lzp = strpred::run(&mut RlbwtLzp::new(), x.iter().copied());
/// assert_eq!((acp.mistakes, lzp.mistakes), (113, 3796));
/// ```
#[derive(Debug, Clone)]
pub struct Acp {
    steps: Vec<Steps>,
    starts: Starts,
    history: History,
    tally: Tally,
    /// The classes of every pair, one after the other.
    classes: Vec<Class>,
    /// Where the classes of every pair begin.
    first: Vec<usize>,
    /// The class of the next target, for every pair.
    next: Vec<usize>,
    /// How many targets of every class have passed since one was predicted
    /// wrongly. Empty unless the starts depend on it.
    since: Vec<u64>,
    /// The bytes that the sources may count for, at first and more with every
    /// symbol, and those that they count for now.
    budget: (usize, usize),
    stored: usize,
    guess: Option<Symbol>,
    /// The weight of all starts, and the weight of the sources there are.
    created: u128,
    alive: u128,
    mistakes: u64,
    undo_depth: usize,
    undo: VecDeque<Undo>,
}

impl Default for Acp {
    fn default() -> Self {
        Self::new()
    }
}

impl Acp {
    /// The predictor for [`default_steps`].
    pub fn new() -> Self {
        Self::with_steps(&default_steps())
    }

    /// The predictor for the given pairs. A pair that is repeated counts
    /// once.
    pub fn with_steps(steps: &[Steps]) -> Self {
        assert!(!steps.is_empty(), "a predictor needs a pair of steps");
        assert!(steps.iter().all(|s| s.source.max(s.target) < 1 << 31), "a step is too long");
        let mut steps = steps.to_vec();
        steps.sort_unstable();
        steps.dedup();
        let mut first = Vec::with_capacity(steps.len());
        let mut classes = 0;
        for s in &steps {
            first.push(classes);
            classes += s.target;
        }
        Acp {
            steps,
            starts: Starts::default(),
            history: History::default(),
            tally: Tally::default(),
            classes: vec![None; classes],
            next: first.clone(),
            first,
            since: Vec::new(),
            budget: BUDGET,
            stored: 0,
            guess: None,
            created: 0,
            alive: 0,
            mistakes: 0,
            undo_depth: 0,
            undo: VecDeque::new(),
        }
    }

    /// With more starts than the guarantee needs. To be called before the
    /// first symbol. With many pairs the extra sources use up the
    /// [budget](Self::with_budget), on sequences that the predictor understands
    /// as well.
    pub fn with_starts(mut self, starts: Starts) -> Self {
        assert!(self.is_empty(), "the history has begun");
        self.starts = starts;
        self.since = if starts == Starts::Doubling { vec![0; self.classes.len()] } else { Vec::new() };
        self
    }

    /// With another budget for the sources: `first` bytes, and `more` with
    /// every symbol read. One pair always stays.
    pub fn with_budget(mut self, first: usize, more: usize) -> Self {
        self.budget = (first, more);
        self
    }

    /// Keeps what the last `depth` updates overwrote, so that
    /// [`pop`](Self::pop) can take them back.
    pub fn with_undo(mut self, depth: usize) -> Self {
        self.set_undo_depth(depth);
        self
    }

    /// As [`with_undo`](Self::with_undo), on a predictor in use.
    pub fn set_undo_depth(&mut self, depth: usize) {
        self.undo_depth = depth;
        while self.undo.len() > depth {
            self.undo.pop_front();
        }
    }

    /// The pairs, in the order of their target steps, without those that were
    /// dropped (see [`with_budget`](Self::with_budget)).
    pub fn steps(&self) -> &[Steps] {
        &self.steps
    }

    /// The bytes that the sources count for now, and those that they may count
    /// for.
    pub fn budget(&self) -> (usize, usize) {
        (self.stored, self.budget.1.saturating_mul(self.len()).saturating_add(self.budget.0))
    }

    /// Drops the last pair with all its sources.
    fn drop_last_pair(&mut self) {
        let steps = self.steps.pop().expect("a pair to drop");
        let first = self.first.pop().expect("as many as pairs");
        self.next.pop();
        let classes = self.classes.split_off(first);
        let since = self.since.split_off(first.min(self.since.len()));
        for sources in classes.iter().flatten() {
            self.stored -= size(sources);
            self.alive -= sources.weight();
        }
        if let Some(undo) = self.undo.back_mut() {
            undo.dropped.push(Dropped { steps, classes, since });
        }
    }

    /// The length of the history.
    pub fn len(&self) -> usize {
        self.history.len()
    }

    /// Whether no symbol has been read yet.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// How many of the symbols read were not what it predicted.
    pub fn mistakes(&self) -> u64 {
        self.mistakes
    }

    /// The votes for a symbol in the next round.
    pub fn votes_for(&self, symbol: Symbol) -> u128 {
        self.tally.votes_for(symbol)
    }

    /// The votes of the next round, for every symbol that has some, in the
    /// order of the symbols.
    pub fn votes(&self) -> Vec<(Symbol, u128)> {
        let mut votes: Vec<(Symbol, u128)> =
            self.tally.ballot().iter().map(|&(number, v)| (self.tally.names[number as usize], v)).collect();
        votes.sort_unstable();
        votes
    }

    /// The weight of all starts so far: at most `2^56` for every pair and
    /// start.
    pub fn created(&self) -> u128 {
        self.created
    }

    /// The weight of all sources there are, those of later targets included.
    /// Never more than [`created`](Self::created).
    pub fn alive(&self) -> u128 {
        self.alive
    }

    /// The sources that vote in the next round, by pair and position. For
    /// tests and inspection.
    pub fn sources(&self) -> Vec<Source> {
        let mut sources = Vec::new();
        for (s, &steps) in self.steps.iter().enumerate() {
            let mut seen = std::collections::BTreeMap::new();
            for level in self.levels(s) {
                let positions: Vec<usize> = match &level.set {
                    Set::List(list) => list.iter().map(|&i| i as usize).collect(),
                    Set::Bits(bits) => ones(bits).collect(),
                };
                for i in positions {
                    seen.entry(i).or_insert(level.weight);
                }
            }
            sources.extend(seen.into_iter().map(|(position, weight)| Source { steps, position, weight }));
        }
        sources
    }

    /// How many sets of sources the next round looks at, over all pairs.
    pub fn sets(&self) -> usize {
        (0..self.steps.len()).map(|s| self.levels(s).len()).sum()
    }

    /// Bytes of heap memory held by the history and the sources, those that it
    /// shares with copies of it included.
    pub fn heap_bytes(&self) -> usize {
        use std::mem::size_of;
        let set = |set: &Set| match set {
            Set::List(list) => 4 * list.capacity(),
            Set::Bits(bits) => 8 * bits.capacity(),
        };
        let chains = self.classes.iter().flatten();
        let levels = chains.clone().flat_map(|chain| &chain.levels);
        4 * self.history.text.capacity()
            + self.history.places.iter().map(|p| size_of::<Vec<u32>>() + 4 * p.capacity()).sum::<usize>()
            + self.history.bits.iter().map(|b| size_of::<Vec<u64>>() + 8 * b.capacity()).sum::<usize>()
            + self.classes.capacity() * size_of::<Class>()
            + 8 * self.since.capacity()
            + chains.map(|_| size_of::<Chain<Set>>() + 2 * size_of::<usize>()).sum::<usize>()
            + levels.map(|l| size_of::<Level<Set>>() + set(&l.set)).sum::<usize>()
    }

    /// The sources for the next target, for the pair numbered `s`.
    fn levels(&self, s: usize) -> &[Level<Set>] {
        self.classes[self.next[s]].as_ref().map_or(&[], |chain| &chain.levels)
    }

    /// Turns to the class of the target after the next one, for every pair.
    fn forward(&mut self) {
        for ((next, &first), steps) in self.next.iter_mut().zip(&self.first).zip(&self.steps) {
            *next = if *next + 1 == first + steps.target { first } else { *next + 1 };
        }
    }

    /// Turns back to the class of the target before the next one.
    fn back(&mut self) {
        for ((next, &first), steps) in self.next.iter_mut().zip(&self.first).zip(&self.steps) {
            *next = if *next == first { first + steps.target - 1 } else { *next - 1 };
        }
    }

    /// Takes back the last symbol read, and returns it; `None` if no update
    /// is kept (see [`with_undo`](Self::with_undo)).
    pub fn pop(&mut self) -> Option<Symbol> {
        let undo = self.undo.pop_back()?;
        let number = *self.history.text.last().expect("an update to take back");
        let symbol = self.tally.names[number as usize];
        self.tally.clear();
        if self.history.pop() {
            self.tally.forget_last();
        }
        for Dropped { steps, classes, since } in undo.dropped.into_iter().rev() {
            self.first.push(self.classes.len());
            self.next.push(self.classes.len() + (self.len() + 1) % steps.target);
            self.steps.push(steps);
            self.classes.extend(classes);
            self.since.extend(since);
        }
        self.back();
        for (class, &at) in undo.classes.into_iter().zip(&self.next) {
            self.classes[at] = class;
        }
        for (since, &at) in undo.since.into_iter().zip(&self.next) {
            self.since[at] = since;
        }
        self.tally.restore(&undo.ballot);
        self.stored = undo.stored;
        self.guess = undo.guess;
        self.created = undo.created;
        self.alive = undo.alive;
        self.mistakes = undo.mistakes;
        Some(symbol)
    }
}

impl Predictor for Acp {
    fn predict(&self) -> Option<Symbol> {
        self.guess
    }

    fn update(&mut self, symbol: Symbol) {
        let j = self.len();
        if self.undo_depth > 0 {
            if self.undo.len() == self.undo_depth {
                self.undo.pop_front();
            }
            self.undo.push_back(Undo {
                classes: self.next.iter().map(|&at| self.classes[at].clone()).collect(),
                since: self.next.iter().filter_map(|&at| self.since.get(at).copied()).collect(),
                dropped: Vec::new(),
                stored: self.stored,
                ballot: self.tally.ballot(),
                guess: self.guess,
                created: self.created,
                alive: self.alive,
                mistakes: self.mistakes,
            });
        }
        let mistake = self.guess != Some(symbol);
        self.mistakes += u64::from(mistake);
        let gain = gain(self.tally.total, self.tally.votes_for(symbol));
        self.alive -= self.tally.total;

        let number = self.tally.number(symbol);
        self.history.push(number);
        for (&at, &steps) in self.next.iter().zip(&self.steps) {
            let start = match self.since.get_mut(at) {
                Some(since) => {
                    *since = if mistake { 0 } else { *since + 1 };
                    self.starts.now(mistake, *since)
                }
                None => self.starts.now(mistake, 0),
            };
            let class = &mut self.classes[at];
            if class.is_none() && !start {
                continue;
            }
            let limit = j + steps.target;
            let sources = Arc::make_mut(class.get_or_insert_with(|| Arc::new(Chain::new())));
            self.stored -= size(sources);
            sources.advance(gain, |set| self.history.keep(set, number, steps.source, limit));
            if start {
                let (set, count) = self.history.starts(number, steps.source, limit);
                self.created += sources.start(set, count);
            }
            self.alive += sources.weight();
            self.stored += size(sources);
            if sources.levels.is_empty() {
                *class = None;
            }
        }
        while self.budget().0 > self.budget().1 && self.steps.len() > 1 {
            self.drop_last_pair();
        }
        debug_assert!(self.alive <= self.created, "the weight has grown");

        self.forward();
        self.tally.clear();
        for chain in self.next.iter().filter_map(|&at| self.classes[at].as_ref()) {
            for (part, level) in chain.parts() {
                self.history.vote(&level.set, level.count, part, &mut self.tally);
            }
        }
        self.guess = self.tally.winner();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(positions: &[usize], words: usize) -> Vec<u64> {
        let mut out = vec![0; words];
        for &i in positions {
            out[i / 64] |= 1 << (i % 64);
        }
        out
    }

    #[test]
    fn the_positions_of_a_bit_vector() {
        for positions in [vec![], vec![0], vec![63, 64, 127, 128], vec![5, 6, 7, 190]] {
            assert_eq!(ones(&bits(&positions, 3)).collect::<Vec<_>>(), positions);
        }
    }

    /// Against the definition, for shifts and limits around the word size.
    #[test]
    fn shifting_two_sets() {
        let mut rng = crate::rng::SplitMix64::new(5);
        for round in 0..2000 {
            let n = 1 + rng.below(300) as usize;
            let mut draw = || -> Vec<usize> { (0..n).filter(|_| rng.below(2) == 0).collect() };
            let (left, right) = (draw(), draw());
            let step = [1, 2, 63, 64, 65, 127, 128, 129, 200][round % 9];
            let limit = n + rng.below(step as u64 + 2) as usize;
            let expected: Vec<usize> =
                left.iter().filter(|i| right.contains(i)).map(|i| i + step).filter(|&i| i < limit).collect();
            // The vectors may have different lengths.
            let words = |set: &[usize]| set.last().map_or(0, |i| i / 64 + 1);
            let out = shifted(&bits(&left, n.div_ceil(64)), &bits(&right, words(&right)), step, limit);
            assert_eq!(ones(&out).collect::<Vec<_>>(), expected, "n = {n}, step = {step}, limit = {limit}");
            assert_eq!(out.len(), limit.div_ceil(64));
        }
    }

    /// 4 bytes for a position in a list, 1 for 8 positions as bits, and 64 for
    /// every set.
    #[test]
    fn what_the_sources_count_for() {
        let mut sources = Chain::new();
        assert_eq!(size(&sources), 0);
        sources.start(Set::List(vec![5, 7, 8]), 3);
        assert_eq!(size(&sources), 64 + 12);
        sources.start(Set::Bits(vec![u64::MAX, 3]), 66);
        assert_eq!(size(&sources), 64 + 12 + 64 + 16);
    }

    /// What the sources count for is kept up to date, and is within the budget
    /// as long as there is a pair to drop.
    #[test]
    fn the_budget_is_kept() {
        let mut rng = crate::rng::SplitMix64::new(9);
        for (first, more) in [(0, 0), (500, 10), (3000, 0), (0, 100), (usize::MAX, 0)] {
            let mut acp = Acp::with_steps(&crate::acp::dividing(6)).with_budget(first, more).with_undo(20);
            let (mut popped, mut least) = (0, usize::MAX);
            for _ in 0..600 {
                if rng.below(3) == 0 {
                    popped += usize::from(acp.pop().is_some());
                } else {
                    acp.update(rng.below(2) as Symbol);
                }
                let (stored, allowed) = acp.budget();
                assert_eq!(stored, acp.classes.iter().flatten().map(|sources| size(sources)).sum::<usize>());
                assert_eq!(allowed, if first == usize::MAX { first } else { first + more * acp.len() });
                assert!(stored <= allowed || acp.steps.len() == 1);
                least = least.min(acp.steps.len());
            }
            assert!(popped > 100);
            // All 14 pairs are within the last budget, and some within others.
            let expected = if first == usize::MAX { 14..=14 } else { 1..=13 };
            assert!(expected.contains(&least), "{least} pairs with {first} + {more} n bytes");
        }
    }

    /// A symbol gets bits when it has more than one position in 64, and the
    /// three indexes agree after any pushes and pops.
    #[test]
    fn the_indexes_of_the_history() {
        let mut rng = crate::rng::SplitMix64::new(8);
        let mut history = History::default();
        let mut text: Vec<u32> = Vec::new();
        let mut symbols = 0;
        for _ in 0..4000 {
            if !text.is_empty() && rng.below(5) < 2 {
                let last = text.pop().unwrap();
                assert_eq!(history.pop(), !text.contains(&last));
                symbols -= u32::from(!text.contains(&last));
            } else {
                // Mostly few symbols, sometimes a new one.
                let number = if rng.below(20) == 0 { symbols } else { (rng.below(3) as u32).min(symbols) };
                symbols += u32::from(number == symbols);
                history.push(number);
                text.push(number);
                let count = text.iter().filter(|&&c| c == number).count();
                assert!(
                    count <= history.words() || history.frequent.contains(&number),
                    "no bits for a frequent symbol"
                );
            }
            assert_eq!(history.text, text);
            assert_eq!(history.places.len(), symbols as usize);
            let mut rare = 0;
            for number in 0..symbols {
                let places: Vec<usize> = (0..text.len()).filter(|&i| text[i] == number).collect();
                assert_eq!(history.places[number as usize].iter().map(|&i| i as usize).collect::<Vec<_>>(), places);
                let bits = &history.bits[number as usize];
                assert_eq!(history.frequent.contains(&number), !bits.is_empty());
                if bits.is_empty() {
                    rare += places.len();
                } else {
                    assert_eq!(ones(bits).collect::<Vec<_>>(), places);
                }
            }
            assert_eq!(history.rare, rare);
        }
        assert!(history.frequent.len() > 2 && history.rare > 0);
    }
}
