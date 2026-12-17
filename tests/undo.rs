//! Taking symbols back from the RLBWT predictors (`pop`), as a drafter does.
//!
//! The oracle is the definition: after any mix of updates and pops, a
//! predictor must be the one built from scratch on the history that
//! remains, field by field, down to the shape of its trees, and it must
//! predict and vote as that one does. The papers have no such operation;
//! see `strpred/README.md`, "Where the code departs from the papers".

mod common;

use common::{for_each_word, structured, unstructured};
use strpred::lzp::{RlbwtLzm, RlbwtLzp, RlbwtState, VoterListLzp};
use strpred::rle::{BTreeRle, IncrementalRle, Majority, NaiveRle, NoAug};
use strpred::rng::SplitMix64;
use strpred::{Predictor, Symbol};

/// Asserts that two states are equal: every field, the BWT, and the
/// run-length structure itself.
fn same_state<R: IncrementalRle + PartialEq + std::fmt::Debug>(x: &RlbwtState<R>, y: &RlbwtState<R>, what: &str) {
    assert_eq!(x.len(), y.len(), "{what}: length");
    assert_eq!(x.phrases(), y.phrases(), "{what}: phrases");
    assert_eq!(x.phrase_len(), y.phrase_len(), "{what}: phrase length");
    assert_eq!(x.interval(), y.interval(), "{what}: interval");
    assert_eq!(x.sentinel_row(), y.sentinel_row(), "{what}: row of the sentinel");
    assert_eq!(x.runs(), y.runs(), "{what}: runs");
    assert!(x.rle() == y.rle(), "{what}: the run-length structures differ");
    assert_eq!(x.bwt(), y.bwt(), "{what}: BWT");
}

fn lzm(fanout: usize) -> RlbwtLzm {
    RlbwtLzm::over(BTreeRle::with_fanout(fanout))
}

fn lzp(fanout: usize, sigma: u32) -> RlbwtLzp<BTreeRle<NoAug>> {
    RlbwtLzp::over_with_alphabet(BTreeRle::with_fanout(fanout), sigma)
}

fn fed<P: Predictor>(mut p: P, x: &[Symbol]) -> P {
    for &c in x {
        p.update(c);
    }
    p
}

fn same_lzm(x: &RlbwtLzm, y: &RlbwtLzm, what: &str) {
    same_state(x.state(), y.state(), what);
    assert_eq!(x.predict(), y.predict(), "{what}: prediction");
    assert_eq!(x.guess_with_share(), y.guess_with_share(), "{what}: share");
}

fn same_lzp(x: &RlbwtLzp<BTreeRle<NoAug>>, y: &RlbwtLzp<BTreeRle<NoAug>>, what: &str) {
    same_state(x.state(), y.state(), what);
    assert_eq!(x.predict(), y.predict(), "{what}: prediction");
    assert_eq!(x.votes(), y.votes(), "{what}: votes");
}

/// Every word up to length 7 over three letters (and 9 over two): every
/// cut `m`, the rest pushed, then popped one symbol at a time, each state
/// compared with a fresh build; then the rest pushed again.
#[test]
fn exhaustive_on_short_words() {
    let mut words = 0;
    for (sigma, max_len) in [(2u32, 9usize), (3, 7)] {
        for len in 1..=max_len {
            for_each_word(sigma, len, |w| {
                words += 1;
                for fanout in [4usize, 32] {
                    for m in 0..len {
                        let mut p = fed(lzm(fanout).with_undo(len), &w[..m]);
                        let mut q = fed(lzp(fanout, 0).with_undo(len), &w[..m]);
                        // A declared alphabet larger than the one in use.
                        let mut q4 = fed(lzp(fanout, 4).with_undo(len), &w[..m]);
                        for &c in &w[m..] {
                            p.update(c);
                            q.update(c);
                            q4.update(c);
                        }
                        for k in (m..len).rev() {
                            assert_eq!(p.pop(), Some(w[k]));
                            assert_eq!(q.pop(), Some(w[k]));
                            assert_eq!(q4.pop(), Some(w[k]));
                            let what = format!("{w:?} cut at {k}");
                            same_lzm(&p, &fed(lzm(fanout), &w[..k]), &what);
                            same_lzp(&q, &fed(lzp(fanout, 0), &w[..k]), &what);
                            same_lzp(&q4, &fed(lzp(fanout, 4), &w[..k]), &what);
                        }
                        for &c in &w[m..] {
                            p.update(c);
                            q.update(c);
                        }
                        let what = format!("{w:?} pushed again after {m}");
                        same_lzm(&p, &fed(lzm(fanout), w), &what);
                        same_lzp(&q, &fed(lzp(fanout, 0), w), &what);
                    }
                }
            });
        }
    }
    assert_eq!(words, (1..=9).map(|l| 1 << l).sum::<usize>() + (1..=7).map(|l| 3usize.pow(l)).sum::<usize>());
}

/// How the drafter guesses: its own predictions, or arbitrary symbols
/// (including ones never seen), `k` at a time.
#[derive(Clone, Copy, Debug)]
enum Draft {
    Own,
    Random,
}

/// The drafting loop on a long word: before every true symbol, push a draft
/// of up to `k` symbols, then pop all of it, or (`keep_hits`) only the
/// part after the first wrong guess, the rest being popped once the true
/// symbols are known. A mirror that only ever sees the true history must
/// be the same predictor at every step.
fn drafting_loop(x: &[Symbol], k: usize, how: Draft, keep_hits: bool, seed: u64) {
    drafting_loop_with(x, k, how, keep_hits, false, seed);
}

/// As [`drafting_loop`], and with `toggle` the drafter keeps nothing while
/// it reads the true symbols: it sets the undo depth to 0, and back to `k`
/// before it guesses.
fn drafting_loop_with(x: &[Symbol], k: usize, how: Draft, keep_hits: bool, toggle: bool, seed: u64) {
    let mut rng = SplitMix64::new(seed);
    let alphabet_end = x.iter().copied().max().unwrap_or(0).saturating_add(3);
    let fanout = [4usize, 7, 32][(seed % 3) as usize];
    let mut p = lzm(fanout).with_undo(k);
    let mut q = lzp(fanout, 0).with_undo(k);
    let mut mirror_p = lzm(fanout);
    let mut mirror_q = lzp(fanout, 0);
    let mut t = 0;
    while t < x.len() {
        if toggle {
            p.set_undo_depth(k);
            q.set_undo_depth(k);
        }
        // Draft with p (q follows the same symbols).
        let mut draft = Vec::new();
        for _ in 0..k {
            let g = match how {
                Draft::Own => p.predict().unwrap_or(0),
                Draft::Random => {
                    if rng.chance(1, 2) {
                        rng.below(u64::from(alphabet_end)) as Symbol
                    } else {
                        x[(t + draft.len()).min(x.len() - 1)]
                    }
                }
            };
            p.update(g);
            q.update(g);
            draft.push(g);
        }
        // Keep the longest correct prefix if asked, pop the rest.
        let hits = if keep_hits { draft.iter().zip(&x[t..]).take_while(|(g, c)| g == c).count() } else { 0 };
        for _ in hits..draft.len() {
            let g = draft.pop().unwrap();
            assert_eq!(p.pop(), Some(g));
            assert_eq!(q.pop(), Some(g));
        }
        if toggle {
            p.set_undo_depth(0);
            q.set_undo_depth(0);
            assert_eq!(p.pop(), None, "nothing is kept at depth 0");
            assert_eq!(q.pop(), None);
        }
        // The kept guesses are true symbols; then one true symbol more.
        for &c in &x[t..t + hits] {
            mirror_p.update(c);
            mirror_q.update(c);
        }
        t += hits;
        if t < x.len() {
            let c = x[t];
            p.update(c);
            q.update(c);
            mirror_p.update(c);
            mirror_q.update(c);
            t += 1;
        }
        assert_eq!(p.state().len(), t as u64);
        assert_eq!(p.predict(), mirror_p.predict(), "LZM prediction at {t} ({how:?}, k = {k})");
        assert_eq!(p.guess_with_share(), mirror_p.guess_with_share());
        assert_eq!(q.predict(), mirror_q.predict(), "LZP prediction at {t} ({how:?}, k = {k})");
        assert_eq!(q.votes(), mirror_q.votes());
        assert_eq!(p.state().interval(), mirror_p.state().interval());
        assert_eq!(p.state().phrases(), mirror_p.state().phrases());
        if t % 101 == 0 {
            same_state(p.state(), mirror_p.state(), "LZM");
            same_state(q.state(), mirror_q.state(), "LZP");
        }
    }
    same_state(p.state(), mirror_p.state(), "LZM at the end");
    same_state(q.state(), mirror_q.state(), "LZP at the end");
}

#[test]
fn drafting_on_structured_and_unstructured_words() {
    let mut seed = 0;
    for (name, x) in structured(1500).into_iter().chain(unstructured(700)) {
        for (k, how, keep_hits) in [
            (1, Draft::Own, true),
            (4, Draft::Own, true),
            (16, Draft::Own, true),
            (5, Draft::Random, false),
            (3, Draft::Random, true),
        ] {
            seed += 1;
            eprintln!("{name}, k = {k}, {how:?}");
            drafting_loop(&x, k, how, keep_hits, seed);
        }
    }
}

#[test]
fn drafting_with_nothing_kept_for_the_true_symbols() {
    for (seed, (name, x)) in structured(800).into_iter().chain(unstructured(400)).enumerate() {
        for (k, how) in [(6, Draft::Own), (4, Draft::Random)] {
            eprintln!("{name}, k = {k}, {how:?}, toggled");
            drafting_loop_with(&x, k, how, true, true, 500 + seed as u64);
        }
    }
}

#[test]
fn pops_stop_at_the_undo_depth() {
    let x: Vec<Symbol> = (0..60).map(|i| (i * i % 7) as Symbol).collect();
    for depth in [1usize, 3, 10] {
        let mut p = fed(RlbwtLzm::new().with_undo(depth), &x);
        let mut q = fed(RlbwtLzp::new().with_undo(depth), &x);
        let mut s = RlbwtState::new(BTreeRle::<NoAug>::new()).with_undo(depth);
        for &c in &x {
            s.push(c);
        }
        assert_eq!(p.state().undoable(), depth);
        assert_eq!(p.state().rle().undoable(), depth);
        for k in 0..depth {
            let c = x[x.len() - 1 - k];
            assert_eq!(p.pop(), Some(c));
            assert_eq!(q.pop(), Some(c));
            assert_eq!(s.pop(), Some(c));
        }
        assert_eq!(p.pop(), None, "a pop past the undo depth");
        assert_eq!(q.pop(), None);
        assert_eq!(s.pop(), None);
        assert_eq!(p.state().rle().undoable(), 0);
        let rest = &x[..x.len() - depth];
        same_lzm(&p, &fed(RlbwtLzm::new(), rest), "after the last pop");
        same_state(&s, &fed_state(rest), "the bare state");
    }
    // The default keeps nothing.
    let mut p = fed(RlbwtLzm::new(), &x);
    assert_eq!(p.pop(), None);
}

/// A bare state fed with `x`, keeping nothing for undoing.
fn fed_state(x: &[Symbol]) -> RlbwtState<BTreeRle<NoAug>> {
    let mut s = RlbwtState::new(BTreeRle::<NoAug>::new());
    for &c in x {
        s.push(c);
    }
    s
}

#[test]
fn pops_over_the_naive_structure() {
    // The naive structure undoes an insertion by removing the symbol.
    let mut rng = SplitMix64::new(3);
    let x: Vec<Symbol> = (0..400).map(|_| rng.below(3) as Symbol).collect();
    let mut p = RlbwtLzm::over(NaiveRle::new()).with_undo(8);
    let mut mirror = RlbwtLzm::over(NaiveRle::new());
    for &c in &x {
        let k = 1 + rng.below(8);
        for _ in 0..k {
            p.update(rng.below(4) as Symbol);
        }
        for _ in 0..k {
            assert!(p.pop().is_some());
        }
        p.update(c);
        mirror.update(c);
        same_state(p.state(), mirror.state(), "naive");
        assert_eq!(p.predict(), mirror.predict());
    }
}

/// `guess_with_share` reports the votes of Lemma 17, as counted by the
/// voter-list oracle, which shares no code with the BWT.
#[test]
fn the_share_of_the_votes_matches_the_oracle() {
    for (name, x) in structured(2000).into_iter().chain(unstructured(1000)) {
        let mut exact = VoterListLzp::new();
        let mut p: RlbwtLzm<BTreeRle<Majority>> = lzm(5);
        assert_eq!(p.guess_with_share(), None, "{name}: no guess before the first symbol");
        let mut majorities = 0;
        for (t, &c) in x.iter().enumerate() {
            if t > 0 {
                let votes = exact.votes();
                let total: u64 = votes.values().sum();
                let (guess, mine, all) = p.guess_with_share().expect("a guess after the first symbol");
                assert_eq!(all, total, "{name}: all votes at {t}");
                assert_eq!(mine, votes.get(&guess).copied().unwrap_or(0), "{name}: votes for {guess} at {t}");
                assert_eq!(Some(guess), p.predict());
                if let Some((&m, _)) = votes.iter().find(|&(_, &v)| 2 * v > total) {
                    assert_eq!(guess, m, "{name}: a strict majority not reported at {t}");
                    assert!(2 * mine > all);
                    majorities += 1;
                } else {
                    assert!(2 * mine <= all, "{name}: a majority that is not one at {t}");
                }
            }
            exact.update(c);
            p.update(c);
        }
        assert!(majorities > 0 || name.starts_with("random"), "{name}: no round with a majority");
    }
}
