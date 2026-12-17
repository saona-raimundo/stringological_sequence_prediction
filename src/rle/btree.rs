//! A dynamic run-length encoded string on balanced trees.
//!
//! This is the balanced-tree structure of Avnery 2026, §3.1 (Lemma 11) and,
//! with the [`Majority`] augmentation, the majority tree of §3.3 (Lemma 15).
//!
//! # Layout
//!
//! The string is `L = c_1^{e_1} ... c_r^{e_r}`. Runs are never deleted and
//! never merged by an insertion (Avnery 2026, Lemma 8), so every run gets a
//! permanent identifier and lives in an arena. Two B+-trees index the runs:
//!
//! * the **L-tree** holds the runs in the order of `L`, with the total length
//!   of every subtree. Descending by prefix sums finds the run that contains
//!   a given position. (The paper's partial-sums structure `A`.)
//! * the **F-tree** holds the same runs sorted by symbol and, within a
//!   symbol, in the order of `L`, again with subtree lengths. A prefix sum in
//!   it is the number of symbols smaller than `c` plus the length of the
//!   `c`-runs before a given place: exactly `C_L(c) + rank_c(L, i)`, the
//!   quantity of the backward-search step. (It plays the role of the paper's
//!   per-symbol structures `A_c` together with the dictionary `F`.)
//!
//! Searching the F-tree means comparing runs by their position in `L`. The
//! paper gets this from a dynamic `rank` structure over the string of run
//! heads; like the practical implementations it follows (Ohno et al. 2018),
//! we instead keep an *order-maintenance label* on every run: an integer
//! that increases along `L`. Labels are assigned by the tag-range relabelling
//! scheme of Bender, Cole, Demaine, Farach-Colton and Zito (2002).
//!
//! # Costs
//!
//! With `r` runs and fan-out `B`, the trees have height `O(log_B r)` and
//! every operation visits `O(1)` root-to-leaf paths, scanning `O(B)` entries
//! per node: `O(B log_B r) = O(log r)` time for constant `B`, and `O(r)`
//! words of space. Two things are amortized rather than worst-case, unlike in
//! the paper: relabelling (`O(log r)` amortized per new run) and the growth
//! of the arenas.
//!
//! # Undo
//!
//! A drafter guesses several symbols ahead by inserting its own guesses and
//! then takes back those that turned out wrong. With
//! [`set_undo_depth`](IncrementalRle::set_undo_depth) the structure keeps a
//! journal of what the last insertions changed: the old contents of every
//! tree node they touched, the old links and labels of the runs, and the
//! sizes of the arenas. [`undo_insert`](IncrementalRle::undo_insert) writes
//! them back and cuts the arenas to their old sizes, so the structure
//! becomes exactly what it was, down to the shape of the trees. The shape
//! matters: the majority query answers arbitrarily when there is no
//! majority, and it must answer the same way before and after a draft.
//! Undoing costs what the insertion cost, `O(log r)` amortized, and the
//! journal holds `O(log r)` node copies per insertion it keeps.

use std::collections::VecDeque;

use super::{AugmentedRle, IncrementalRle};
use crate::Symbol;

/// "No run" / "no node".
const NIL: u32 = u32::MAX;

/// Upper bound on the height of a tree. With at least two entries per node
/// and fewer than 2^32 runs, the height never exceeds 33.
const MAX_HEIGHT: usize = 34;

/// Default maximum number of entries per tree node.
pub const DEFAULT_FANOUT: usize = 32;

/// Order-maintenance labels live in `0..2^LABEL_BITS`.
const LABEL_BITS: u32 = 62;

// ---------------------------------------------------------------------------
// Augmentations
// ---------------------------------------------------------------------------

/// Extra information kept for every subtree of the L-tree.
///
/// `combine` does not have to be associative, but it has to be *sound under
/// any grouping*: whatever property the summaries certify must hold for every
/// way of splitting a range into consecutive pieces.
pub trait Augment: Copy + PartialEq + std::fmt::Debug {
    /// The summary of the empty string.
    const NEUTRAL: Self;
    /// The summary of the string `sym^len`.
    fn of_run(sym: Symbol, len: u64) -> Self;
    /// The summary of a concatenation, given the summaries of the two parts.
    fn combine(self, rhs: Self) -> Self;
}

/// No augmentation: the plain incremental RLE structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoAug;

impl Augment for NoAug {
    const NEUTRAL: Self = NoAug;
    fn of_run(_: Symbol, _: u64) -> Self {
        NoAug
    }
    fn combine(self, _: Self) -> Self {
        NoAug
    }
}

/// A Boyer-Moore cancellation summary (Avnery 2026, §3.3).
///
/// A summary `(sym, count)` is *valid* for a multiset of symbols if the
/// multiset can be split into pairs of distinct symbols plus `count` copies
/// of `sym`. `count == 0` is the empty summary `⊥`. A symbol that makes up
/// more than half of the multiset survives in every valid summary
/// (Lemma 14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Majority {
    /// The surviving candidate (meaningless when `count == 0`).
    pub sym: Symbol,
    /// The number of its copies left after cancellation.
    pub count: u64,
}

impl Augment for Majority {
    const NEUTRAL: Self = Majority { sym: 0, count: 0 };

    fn of_run(sym: Symbol, len: u64) -> Self {
        if len == 0 { Self::NEUTRAL } else { Majority { sym, count: len } }
    }

    /// Avnery 2026, Equation (3).
    fn combine(self, rhs: Self) -> Self {
        if self.count == 0 {
            rhs
        } else if rhs.count == 0 {
            self
        } else if self.sym == rhs.sym {
            Majority { sym: self.sym, count: self.count + rhs.count }
        } else if self.count > rhs.count {
            Majority { sym: self.sym, count: self.count - rhs.count }
        } else if rhs.count > self.count {
            Majority { sym: rhs.sym, count: rhs.count - self.count }
        } else {
            Self::NEUTRAL
        }
    }
}

// ---------------------------------------------------------------------------
// The arena of runs, with order-maintenance labels
// ---------------------------------------------------------------------------

/// A key of the F-tree: the symbol of a run and its label.
type Key = (Symbol, u64);

/// The runs of `L`, as a doubly linked list in the order of `L`.
#[derive(Debug, Clone)]
struct Runs {
    /// The symbol of each run. Never changes.
    sym: Vec<Symbol>,
    /// The order-maintenance label of each run: increasing along `L`.
    label: Vec<u64>,
    prev: Vec<u32>,
    next: Vec<u32>,
    /// The first run of `L`, or `NIL`.
    head: u32,
    /// Total number of label assignments made by relabelling.
    relabelled: u64,
    /// What the insertion in progress changed, when it is being recorded.
    recording: Option<RunsStep>,
}

/// What one insertion changed in the list of runs. The runs it created are
/// the last ones of the arena, so only the runs that existed before need
/// their old links and labels kept.
#[derive(Debug, Clone)]
struct RunsStep {
    /// The number of runs before the insertion.
    len: usize,
    head: u32,
    relabelled: u64,
    /// `(run, prev, next)` before a change of the run's links.
    links: Vec<(u32, u32, u32)>,
    /// `(run, label)` before a change of the run's label.
    labels: Vec<(u32, u64)>,
}

impl RunsStep {
    fn heap_bytes(&self) -> usize {
        self.links.capacity() * std::mem::size_of::<(u32, u32, u32)>()
            + self.labels.capacity() * std::mem::size_of::<(u32, u64)>()
    }
}

impl Runs {
    fn new() -> Self {
        Runs {
            sym: Vec::new(),
            label: Vec::new(),
            prev: Vec::new(),
            next: Vec::new(),
            head: NIL,
            relabelled: 0,
            recording: None,
        }
    }

    fn len(&self) -> usize {
        self.sym.len()
    }

    fn key(&self, run: u32) -> Key {
        (self.sym[run as usize], self.label[run as usize])
    }

    /// Whether two lists hold the same runs, links and labels.
    fn same(&self, other: &Runs) -> bool {
        (&self.sym, &self.label, &self.prev, &self.next, self.head, self.relabelled)
            == (&other.sym, &other.label, &other.prev, &other.next, other.head, other.relabelled)
    }

    /// Starts recording an insertion.
    fn begin(&mut self) {
        self.recording = Some(RunsStep {
            len: self.len(),
            head: self.head,
            relabelled: self.relabelled,
            links: vec![],
            labels: vec![],
        });
    }

    /// Stops recording, and returns what was recorded.
    fn finish(&mut self) -> RunsStep {
        self.recording.take().expect("no insertion is being recorded")
    }

    /// Puts back what a recorded insertion changed, the last change first.
    fn undo(&mut self, step: RunsStep) {
        for &(run, label) in step.labels.iter().rev() {
            self.label[run as usize] = label;
        }
        for &(run, prev, next) in step.links.iter().rev() {
            self.prev[run as usize] = prev;
            self.next[run as usize] = next;
        }
        self.head = step.head;
        self.relabelled = step.relabelled;
        self.sym.truncate(step.len);
        self.label.truncate(step.len);
        self.prev.truncate(step.len);
        self.next.truncate(step.len);
    }

    /// Records the links of `run` before they change.
    fn keep_links(&mut self, run: u32) {
        if let Some(step) = &mut self.recording
            && run != NIL
            && (run as usize) < step.len
        {
            step.links.push((run, self.prev[run as usize], self.next[run as usize]));
        }
    }

    /// Records the label of `run` before it changes.
    fn keep_label(&mut self, run: u32) {
        if let Some(step) = &mut self.recording
            && (run as usize) < step.len
        {
            step.labels.push((run, self.label[run as usize]));
        }
    }

    /// Creates a run of `sym` right after the run `after`, or as the first
    /// run when `after == NIL`, and gives it a label.
    fn insert_after(&mut self, after: u32, sym: Symbol) -> u32 {
        assert!(self.len() < NIL as usize, "too many runs");
        let id = self.len() as u32;
        let next = if after == NIL { self.head } else { self.next[after as usize] };
        self.keep_links(after);
        self.keep_links(next);
        self.sym.push(sym);
        self.label.push(0);
        self.prev.push(after);
        self.next.push(next);
        if after == NIL {
            self.head = id;
        } else {
            self.next[after as usize] = id;
        }
        if next != NIL {
            self.prev[next as usize] = id;
        }
        self.assign_label(id);
        id
    }

    /// Labels the freshly linked run `x`, keeping labels increasing along the
    /// list.
    fn assign_label(&mut self, x: u32) {
        let (p, n) = (self.prev[x as usize], self.next[x as usize]);
        let lo: i128 = if p == NIL { -1 } else { i128::from(self.label[p as usize]) };
        let hi: i128 = if n == NIL { 1i128 << LABEL_BITS } else { i128::from(self.label[n as usize]) };
        if hi - lo >= 2 {
            self.label[x as usize] = (lo + (hi - lo) / 2) as u64;
            return;
        }
        // No label is free between the two neighbours. Following Bender et
        // al. (2002), find the smallest enclosing range of 2^i labels that is
        // sparse enough -- at most (3/2)^i runs, counting x -- and spread the
        // runs it contains evenly over it. The thresholds make the amortized
        // number of relabelled runs per insertion O(log r).
        let anchor = if p != NIL { self.label[p as usize] } else { self.label[n as usize] };
        let (mut left, mut right, mut count) = (x, x, 1u128);
        for i in 1..=LABEL_BITS {
            let size = 1u128 << i;
            let base = (anchor >> i) << i;
            let end = u128::from(base) + size;
            loop {
                let q = self.prev[left as usize];
                if q == NIL || self.label[q as usize] < base {
                    break;
                }
                left = q;
                count += 1;
            }
            loop {
                let q = self.next[right as usize];
                if q == NIL || u128::from(self.label[q as usize]) >= end {
                    break;
                }
                right = q;
                count += 1;
            }
            let threshold = 3u128.pow(i) >> i;
            if count <= threshold || i == LABEL_BITS {
                assert!(count <= size, "label space exhausted");
                let step = (size / count) as u64;
                let mut cur = left;
                let mut label = base;
                loop {
                    self.keep_label(cur);
                    self.label[cur as usize] = label;
                    if cur == right {
                        break;
                    }
                    cur = self.next[cur as usize];
                    label += step;
                }
                self.relabelled += count as u64;
                return;
            }
        }
        unreachable!("the range of all labels always accepts");
    }
}

// ---------------------------------------------------------------------------
// B+-trees over the runs
// ---------------------------------------------------------------------------

/// An entry of a tree node: a run (in a leaf) or a child (in an inner node).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry<A> {
    /// The run, or the child node.
    id: u32,
    /// The leftmost run of the subtree (the run itself, in a leaf).
    first: u32,
    /// The number of symbols of `L` in the subtree.
    w: u64,
    /// The augmentation of the subtree.
    aug: A,
}

#[derive(Debug, Clone, PartialEq)]
struct Node<A> {
    leaf: bool,
    e: Vec<Entry<A>>,
}

/// A root-to-leaf path: the nodes and, in each, the entry that was followed.
#[derive(Debug, Clone, Copy)]
struct Path {
    len: usize,
    node: [u32; MAX_HEIGHT],
    slot: [u32; MAX_HEIGHT],
}

impl Path {
    fn new() -> Self {
        Path { len: 0, node: [0; MAX_HEIGHT], slot: [0; MAX_HEIGHT] }
    }

    fn push(&mut self, node: u32, slot: usize) {
        assert!(self.len < MAX_HEIGHT, "tree higher than expected");
        self.node[self.len] = node;
        self.slot[self.len] = slot as u32;
        self.len += 1;
    }

    /// The same path, with the leaf slot moved one entry to the right.
    fn after(mut self) -> Self {
        self.slot[self.len - 1] += 1;
        self
    }
}

#[derive(Debug, Clone)]
struct Tree<A> {
    nodes: Vec<Node<A>>,
    root: u32,
    /// Maximum number of entries per node.
    fanout: usize,
    /// Total weight: the sum of `w` over the leaves.
    total: u64,
    /// What the insertion in progress changed, when it is being recorded.
    recording: Option<TreeStep<A>>,
}

/// What one insertion changed in a tree. The nodes it created are the last
/// ones of the arena; of the others, the old contents are kept the first
/// time they change.
#[derive(Debug, Clone)]
struct TreeStep<A> {
    /// The number of nodes before the insertion.
    nodes: usize,
    root: u32,
    total: u64,
    saved: Vec<(u32, Node<A>)>,
}

impl<A> TreeStep<A> {
    fn heap_bytes(&self) -> usize {
        use std::mem::size_of;
        self.saved.capacity() * size_of::<(u32, Node<A>)>()
            + self.saved.iter().map(|(_, n)| n.e.capacity() * size_of::<Entry<A>>()).sum::<usize>()
    }
}

impl<A: Augment> Tree<A> {
    fn new(fanout: usize) -> Self {
        assert!(fanout >= 4, "the fan-out must be at least 4");
        Tree {
            nodes: vec![Node { leaf: true, e: Vec::with_capacity(fanout + 1) }],
            root: 0,
            fanout,
            total: 0,
            recording: None,
        }
    }

    /// Whether two trees have the same nodes, root and weight.
    fn same(&self, other: &Tree<A>) -> bool {
        (self.fanout, self.root, self.total, &self.nodes) == (other.fanout, other.root, other.total, &other.nodes)
    }

    /// Starts recording an insertion.
    fn begin(&mut self) {
        self.recording = Some(TreeStep { nodes: self.nodes.len(), root: self.root, total: self.total, saved: vec![] });
    }

    /// Stops recording, and returns what was recorded.
    fn finish(&mut self) -> TreeStep<A> {
        self.recording.take().expect("no insertion is being recorded")
    }

    /// Puts back what a recorded insertion changed.
    fn undo(&mut self, step: TreeStep<A>) {
        for (x, node) in step.saved.into_iter().rev() {
            self.nodes[x as usize] = node;
        }
        self.nodes.truncate(step.nodes);
        self.root = step.root;
        self.total = step.total;
    }

    /// Records the nodes of `path` before they change. Every change that an
    /// operation makes to the nodes that existed before falls on the path it
    /// is given.
    fn keep(&mut self, path: &Path) {
        if let Some(step) = &mut self.recording {
            for &x in &path.node[..path.len] {
                if (x as usize) < step.nodes && !step.saved.iter().any(|&(y, _)| y == x) {
                    step.saved.push((x, self.nodes[x as usize].clone()));
                }
            }
        }
    }

    fn alloc(&mut self, leaf: bool, e: Vec<Entry<A>>) -> u32 {
        assert!(self.nodes.len() < NIL as usize, "too many tree nodes");
        self.nodes.push(Node { leaf, e });
        (self.nodes.len() - 1) as u32
    }

    /// The entry that describes node `x` in its parent.
    fn summary(&self, x: u32) -> Entry<A> {
        let node = &self.nodes[x as usize];
        let mut w = 0;
        let mut aug = A::NEUTRAL;
        for e in &node.e {
            w += e.w;
            aug = aug.combine(e.aug);
        }
        Entry { id: x, first: node.e[0].first, w, aug }
    }

    fn height(&self) -> usize {
        let mut h = 1;
        let mut x = self.root;
        while !self.nodes[x as usize].leaf {
            x = self.nodes[x as usize].e[0].id;
            h += 1;
        }
        h
    }

    fn leaf_entry(&self, path: &Path) -> Entry<A> {
        let d = path.len - 1;
        self.nodes[path.node[d] as usize].e[path.slot[d] as usize]
    }

    /// The path to the leaf entry that contains position `pos < total`, and
    /// the offset of `pos` inside that entry.
    fn find_pos(&self, mut pos: u64) -> (Path, u64) {
        debug_assert!(pos < self.total);
        let mut path = Path::new();
        let mut x = self.root;
        loop {
            let node = &self.nodes[x as usize];
            let mut s = 0;
            while pos >= node.e[s].w {
                pos -= node.e[s].w;
                s += 1;
            }
            path.push(x, s);
            if node.leaf {
                return (path, pos);
            }
            x = node.e[s].id;
        }
    }

    /// The path to slot 0 of the leftmost leaf.
    fn first_path(&self) -> Path {
        let mut path = Path::new();
        let mut x = self.root;
        loop {
            let node = &self.nodes[x as usize];
            path.push(x, 0);
            if node.leaf {
                return path;
            }
            x = node.e[0].id;
        }
    }

    /// In a tree sorted by key: the path to the leaf slot of the run with
    /// key `key`, or to the slot where such a run has to be inserted.
    fn find_key(&self, runs: &Runs, key: Key) -> Path {
        let mut path = Path::new();
        let mut x = self.root;
        loop {
            let node = &self.nodes[x as usize];
            if node.leaf {
                let s = node.e.partition_point(|e| runs.key(e.id) < key);
                path.push(x, s);
                return path;
            }
            // The last child whose smallest key is <= key, or the first child.
            let s = node.e.partition_point(|e| runs.key(e.first) <= key).max(1) - 1;
            path.push(x, s);
            x = node.e[s].id;
        }
    }

    /// In a tree sorted by key: the total weight of the runs whose key is
    /// smaller than `key`.
    fn prefix_less(&self, runs: &Runs, key: Key) -> u64 {
        let mut acc = 0;
        let mut x = self.root;
        loop {
            let node = &self.nodes[x as usize];
            if node.leaf {
                let k = node.e.partition_point(|e| runs.key(e.id) < key);
                return acc + node.e[..k].iter().map(|e| e.w).sum::<u64>();
            }
            // Children whose smallest key is < key: all but the last of them
            // lie entirely below the key.
            let k = node.e.partition_point(|e| runs.key(e.first) < key);
            if k == 0 {
                return acc;
            }
            acc += node.e[..k - 1].iter().map(|e| e.w).sum::<u64>();
            x = node.e[k - 1].id;
        }
    }

    /// Recomputes the entries above the leaf of `path`, bottom-up.
    fn refresh(&mut self, path: &Path) {
        for d in (1..path.len).rev() {
            let entry = self.summary(path.node[d]);
            self.nodes[path.node[d - 1] as usize].e[path.slot[d - 1] as usize] = entry;
        }
    }

    /// Changes the weight (and augmentation) of the leaf entry of `path`.
    fn set_leaf(&mut self, path: &Path, w: u64, aug: A) {
        self.keep(path);
        let d = path.len - 1;
        let entry = &mut self.nodes[path.node[d] as usize].e[path.slot[d] as usize];
        self.total = self.total - entry.w + w;
        entry.w = w;
        entry.aug = aug;
        self.refresh(path);
    }

    /// Inserts a leaf entry at the leaf slot of `path`, splitting nodes that
    /// overflow.
    fn insert_leaf(&mut self, path: &Path, entry: Entry<A>) {
        self.keep(path);
        let mut d = path.len - 1;
        self.nodes[path.node[d] as usize].e.insert(path.slot[d] as usize, entry);
        self.total += entry.w;
        loop {
            let x = path.node[d];
            let right = if self.nodes[x as usize].e.len() > self.fanout {
                let mid = self.nodes[x as usize].e.len() / 2;
                let mut upper = self.nodes[x as usize].e.split_off(mid);
                upper.reserve(self.fanout + 1 - upper.len());
                let leaf = self.nodes[x as usize].leaf;
                Some(self.alloc(leaf, upper))
            } else {
                None
            };
            if d == 0 {
                if let Some(y) = right {
                    let mut e = Vec::with_capacity(self.fanout + 1);
                    e.push(self.summary(x));
                    e.push(self.summary(y));
                    self.root = self.alloc(false, e);
                }
                return;
            }
            let (parent, s) = (path.node[d - 1] as usize, path.slot[d - 1] as usize);
            let left_entry = self.summary(x);
            self.nodes[parent].e[s] = left_entry;
            if let Some(y) = right {
                let right_entry = self.summary(y);
                self.nodes[parent].e.insert(s + 1, right_entry);
            }
            d -= 1;
        }
    }

    /// The augmentation of the positions `lo..hi` of the subtree of `x`
    /// (positions counted from the start of that subtree), `lo < hi`.
    fn fold_range(&self, runs: &Runs, x: u32, lo: u64, hi: u64) -> A {
        let node = &self.nodes[x as usize];
        let mut acc = A::NEUTRAL;
        let mut start = 0;
        for e in &node.e {
            if start >= hi {
                break;
            }
            let end = start + e.w;
            if end > lo {
                if lo <= start && end <= hi {
                    acc = acc.combine(e.aug);
                } else if node.leaf {
                    let overlap = end.min(hi) - start.max(lo);
                    acc = acc.combine(A::of_run(runs.sym[e.id as usize], overlap));
                } else {
                    acc = acc.combine(self.fold_range(runs, e.id, lo.saturating_sub(start), hi.min(end) - start));
                }
            }
            start = end;
        }
        acc
    }

    /// Calls `f(run, length)` on the runs of the positions `lo..hi` of the
    /// subtree of `x` (counted from the start of that subtree), cut to this
    /// range, from left to right. Returns false when there are more than
    /// `most` of them, and stops there; `most` becomes what is left of it.
    fn scan_range(&self, x: u32, lo: u64, hi: u64, most: &mut usize, f: &mut dyn FnMut(u32, u64)) -> bool {
        let node = &self.nodes[x as usize];
        let mut start = 0;
        for e in &node.e {
            if start >= hi {
                break;
            }
            let end = start + e.w;
            if end > lo {
                if !node.leaf {
                    if !self.scan_range(e.id, lo.saturating_sub(start), hi.min(end) - start, most, f) {
                        return false;
                    }
                } else if *most == 0 {
                    return false;
                } else {
                    *most -= 1;
                    f(e.id, end.min(hi) - start.max(lo));
                }
            }
            start = end;
        }
        true
    }

    /// Calls `f` on every leaf entry, from left to right.
    fn for_each_leaf(&self, x: u32, f: &mut dyn FnMut(&Entry<A>)) {
        let node = &self.nodes[x as usize];
        for e in &node.e {
            if node.leaf {
                f(e);
            } else {
                self.for_each_leaf(e.id, f);
            }
        }
    }

    fn heap_bytes(&self) -> usize {
        self.nodes.capacity() * std::mem::size_of::<Node<A>>()
            + self.nodes.iter().map(|n| n.e.capacity() * std::mem::size_of::<Entry<A>>()).sum::<usize>()
    }

    /// Checks the structural invariants of the subtree of `x` and returns its
    /// depth. `runs` is used to recompute the augmentation of the leaves.
    fn check(&self, runs: &Runs, x: u32, is_root: bool) -> usize {
        let node = &self.nodes[x as usize];
        assert!(node.e.len() <= self.fanout, "node {x} overflows");
        if is_root {
            assert!(node.leaf || node.e.len() >= 2, "inner root with a single child");
        } else {
            assert!(node.e.len() >= self.fanout.div_ceil(2), "node {x} underflows");
        }
        if node.leaf {
            for e in &node.e {
                assert!(e.w >= 1, "empty run in a leaf");
                assert_eq!(e.first, e.id);
                assert_eq!(e.aug, A::of_run(runs.sym[e.id as usize], e.w));
            }
            return 1;
        }
        let mut depth = None;
        for e in &node.e {
            let d = self.check(runs, e.id, false);
            assert_eq!(*depth.get_or_insert(d), d, "leaves at different depths");
            let s = self.summary(e.id);
            assert_eq!((e.w, e.first), (s.w, s.first), "stale summary of node {}", e.id);
            assert_eq!(e.aug, s.aug, "stale augmentation of node {}", e.id);
        }
        1 + depth.expect("inner nodes have children")
    }
}

// ---------------------------------------------------------------------------
// The structure
// ---------------------------------------------------------------------------

/// Size statistics of a [`BTreeRle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    /// Number of runs `r`.
    pub runs: u64,
    /// Height of the L-tree (1 when the root is a leaf).
    pub l_height: usize,
    /// Height of the F-tree.
    pub f_height: usize,
    /// Number of nodes in both trees.
    pub nodes: usize,
    /// Number of label assignments made by relabelling since creation.
    pub relabelled: u64,
}

/// A dynamic run-length encoded string with `O(log r)` operations.
///
/// `BTreeRle<NoAug>` (the default) is an incremental RLE structure
/// (Avnery 2026, Definition 6, Lemma 11); `BTreeRle<Majority>` also answers
/// range-majority `candidate` queries (Definition 7, Lemma 15).
///
/// See the [module documentation](self) for the layout.
#[derive(Debug, Clone)]
pub struct BTreeRle<A: Augment = NoAug> {
    runs: Runs,
    /// The runs in the order of `L`.
    l_tree: Tree<A>,
    /// The runs sorted by (symbol, order in `L`).
    f_tree: Tree<NoAug>,
    /// How many of the last insertions can be undone.
    undo_depth: usize,
    /// What those insertions changed, the most recent last.
    steps: VecDeque<Step<A>>,
}

/// What one insertion changed, so that it can be undone.
#[derive(Debug, Clone)]
struct Step<A> {
    /// The position the symbol was inserted at.
    position: u64,
    runs: RunsStep,
    l: TreeStep<A>,
    f: TreeStep<NoAug>,
}

/// Two structures are equal when they hold the same runs, with the same
/// identifiers and labels, in trees of the same shape. The undo journal is
/// not compared.
impl<A: Augment> PartialEq for BTreeRle<A> {
    fn eq(&self, other: &Self) -> bool {
        self.runs.same(&other.runs) && self.l_tree.same(&other.l_tree) && self.f_tree.same(&other.f_tree)
    }
}

impl<A: Augment> Default for BTreeRle<A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A: Augment> BTreeRle<A> {
    /// The empty string, with the default fan-out.
    pub fn new() -> Self {
        Self::with_fanout(DEFAULT_FANOUT)
    }

    /// The empty string, stored in trees with at most `fanout >= 4` entries
    /// per node. Small fan-outs make deep trees: useful for testing.
    pub fn with_fanout(fanout: usize) -> Self {
        BTreeRle {
            runs: Runs::new(),
            l_tree: Tree::new(fanout),
            f_tree: Tree::new(fanout),
            undo_depth: 0,
            steps: VecDeque::new(),
        }
    }

    /// The number of insertions that can be undone now.
    pub fn undoable(&self) -> usize {
        self.steps.len()
    }

    /// Size statistics.
    pub fn shape(&self) -> Shape {
        Shape {
            runs: self.runs.len() as u64,
            l_height: self.l_tree.height(),
            f_height: self.f_tree.height(),
            nodes: self.l_tree.nodes.len() + self.f_tree.nodes.len(),
            relabelled: self.runs.relabelled,
        }
    }

    /// The symbol at position `i < N`.
    pub fn get(&self, i: u64) -> Symbol {
        assert!(i < self.l_tree.total, "position out of range");
        let (path, _) = self.l_tree.find_pos(i);
        self.runs.sym[self.l_tree.leaf_entry(&path).id as usize]
    }

    fn leaf_entry(run: u32, sym: Symbol, w: u64) -> Entry<A> {
        Entry { id: run, first: run, w, aug: A::of_run(sym, w) }
    }

    /// Adds `run`, of length `w`, to the F-tree. Its label must be final.
    fn f_insert(&mut self, run: u32, w: u64) {
        let path = self.f_tree.find_key(&self.runs, self.runs.key(run));
        self.f_tree.insert_leaf(&path, Entry { id: run, first: run, w, aug: NoAug });
    }

    /// Sets the length of `run` to `w` in the F-tree.
    fn f_set(&mut self, run: u32, w: u64) {
        let path = self.f_tree.find_key(&self.runs, self.runs.key(run));
        debug_assert_eq!(self.f_tree.leaf_entry(&path).id, run);
        self.f_tree.set_leaf(&path, w, NoAug);
    }

    /// Lemma 8, first case: the run at the leaf of `path` grows by one symbol.
    fn grow(&mut self, path: &Path) {
        let e = self.l_tree.leaf_entry(path);
        let sym = self.runs.sym[e.id as usize];
        self.l_tree.set_leaf(path, e.w + 1, A::of_run(sym, e.w + 1));
        self.f_set(e.id, e.w + 1);
    }

    /// Lemma 8, second case: `c` is inserted at position `i`, strictly inside
    /// the run at the leaf of `path`, after its first `tau` symbols. The run
    /// keeps its first `tau` symbols; the rest becomes a new run, and the new
    /// run `c^1` sits between the two.
    fn split(&mut self, path: &Path, tau: u64, i: u64, c: Symbol) {
        let e = self.l_tree.leaf_entry(path);
        let sym = self.runs.sym[e.id as usize];
        debug_assert!(sym != c && 0 < tau && tau < e.w);
        let middle = self.runs.insert_after(e.id, c);
        let tail = self.runs.insert_after(middle, sym);

        self.l_tree.set_leaf(path, tau, A::of_run(sym, tau));
        self.l_tree.insert_leaf(&path.after(), Self::leaf_entry(middle, c, 1));
        // The insertion may have split nodes: look the new run up again.
        let (path, offset) = self.l_tree.find_pos(i);
        debug_assert!(offset == 0 && self.l_tree.leaf_entry(&path).id == middle);
        self.l_tree.insert_leaf(&path.after(), Self::leaf_entry(tail, sym, e.w - tau));

        self.f_set(e.id, tau);
        self.f_insert(tail, e.w - tau);
        self.f_insert(middle, 1);
    }

    /// Inserts `c` at position `i`: the three cases of Avnery 2026, Lemma 8.
    fn insert_now(&mut self, i: u64, c: Symbol) {
        let len = self.l_tree.total;
        assert!(i <= len, "position out of range");
        // The run that contains L[i - 1], if any.
        let mut left: Option<Path> = None;
        if i > 0 {
            let (path, offset) = self.l_tree.find_pos(i - 1);
            let e = self.l_tree.leaf_entry(&path);
            if self.runs.sym[e.id as usize] == c {
                return self.grow(&path);
            }
            if offset + 1 < e.w {
                // L[i] belongs to the same run, of another symbol.
                return self.split(&path, offset + 1, i, c);
            }
            left = Some(path);
        }
        // The run that starts at L[i], if any.
        if i < len {
            let (path, offset) = self.l_tree.find_pos(i);
            debug_assert_eq!(offset, 0);
            let e = self.l_tree.leaf_entry(&path);
            if self.runs.sym[e.id as usize] == c {
                return self.grow(&path);
            }
        }
        self.new_run(left.as_ref(), c);
    }

    /// Lemma 8, third case: a new run `c^1` right after the run at the leaf
    /// of `after`, or at the very beginning of `L`.
    fn new_run(&mut self, after: Option<&Path>, c: Symbol) {
        let (run, path) = match after {
            Some(path) => {
                let previous = self.l_tree.leaf_entry(path).id;
                (self.runs.insert_after(previous, c), path.after())
            }
            None => (self.runs.insert_after(NIL, c), self.l_tree.first_path()),
        };
        self.l_tree.insert_leaf(&path, Self::leaf_entry(run, c, 1));
        self.f_insert(run, 1);
    }

    /// Checks every invariant of the structure and panics if one is broken.
    /// Linear time: for tests.
    pub fn check_invariants(&self) {
        let runs = &self.runs;
        let r = runs.len();
        // The linked list: consistent links, increasing labels, and no two
        // neighbouring runs of the same symbol.
        let mut order = Vec::with_capacity(r);
        let (mut cur, mut prev) = (runs.head, NIL);
        while cur != NIL {
            assert!(order.len() < r, "cycle in the list of runs");
            assert_eq!(runs.prev[cur as usize], prev, "broken back link at run {cur}");
            assert!(runs.label[cur as usize] < 1 << LABEL_BITS, "label out of range");
            if prev != NIL {
                assert!(runs.label[prev as usize] < runs.label[cur as usize], "labels not increasing");
                assert_ne!(runs.sym[prev as usize], runs.sym[cur as usize], "neighbouring runs of one symbol");
            }
            order.push(cur);
            (prev, cur) = (cur, runs.next[cur as usize]);
        }
        assert_eq!(order.len(), r, "runs missing from the list");

        // The L-tree: well formed, and its leaves are the list.
        self.l_tree.check(runs, self.l_tree.root, true);
        let mut l_leaves = Vec::with_capacity(r);
        self.l_tree.for_each_leaf(self.l_tree.root, &mut |e| l_leaves.push((e.id, e.w)));
        assert_eq!(l_leaves.iter().map(|&(id, _)| id).collect::<Vec<_>>(), order, "L-tree out of order");
        assert_eq!(l_leaves.iter().map(|&(_, w)| w).sum::<u64>(), self.l_tree.total);

        // The F-tree: well formed, sorted by key, and holding the same runs
        // with the same lengths.
        self.f_tree.check(runs, self.f_tree.root, true);
        let mut f_leaves = Vec::with_capacity(r);
        self.f_tree.for_each_leaf(self.f_tree.root, &mut |e| f_leaves.push((e.id, e.w)));
        assert!(f_leaves.windows(2).all(|p| runs.key(p[0].0) < runs.key(p[1].0)), "F-tree out of order");
        assert_eq!(self.f_tree.total, self.l_tree.total);
        let (mut by_id_l, mut by_id_f) = (l_leaves, f_leaves);
        by_id_l.sort_unstable();
        by_id_f.sort_unstable();
        assert_eq!(by_id_l, by_id_f, "the two trees disagree");
    }
}

impl<A: Augment> IncrementalRle for BTreeRle<A> {
    fn len(&self) -> u64 {
        self.l_tree.total
    }

    fn rank(&self, c: Symbol, i: u64) -> u64 {
        self.lf(c, i) - self.count_smaller(c)
    }

    fn count_smaller(&self, c: Symbol) -> u64 {
        // No key is smaller than (c, 0) except those of smaller symbols.
        self.f_tree.prefix_less(&self.runs, (c, 0))
    }

    /// `C_L(c) + rank_c(L, i)` with one descent in each tree.
    ///
    /// Let `ρ` be the run that contains `L[i - 1]`. The symbols counted are
    /// those of the runs that come before `(c, ρ)` in the F-tree -- all runs
    /// of smaller symbols, and the `c`-runs to the left of `ρ` -- plus, if
    /// `ρ` is itself a run of `c`, its part inside `L[..i]`
    /// (compare Avnery 2026, Equation (2)).
    fn lf(&self, c: Symbol, i: u64) -> u64 {
        assert!(i <= self.l_tree.total, "position out of range");
        if i == 0 {
            return self.count_smaller(c);
        }
        let (path, offset) = self.l_tree.find_pos(i - 1);
        let run = self.l_tree.leaf_entry(&path).id;
        let before = self.f_tree.prefix_less(&self.runs, (c, self.runs.label[run as usize]));
        if self.runs.sym[run as usize] == c { before + offset + 1 } else { before }
    }

    /// The three cases are those of Avnery 2026, Lemma 8. When insertions
    /// are being kept for undoing, what this one changes is recorded.
    fn insert(&mut self, i: u64, c: Symbol) {
        if self.undo_depth == 0 {
            return self.insert_now(i, c);
        }
        self.runs.begin();
        self.l_tree.begin();
        self.f_tree.begin();
        self.insert_now(i, c);
        let step = Step { position: i, runs: self.runs.finish(), l: self.l_tree.finish(), f: self.f_tree.finish() };
        if self.steps.len() == self.undo_depth {
            self.steps.pop_front();
        }
        self.steps.push_back(step);
    }

    fn set_undo_depth(&mut self, depth: usize) {
        self.undo_depth = depth;
        while self.steps.len() > depth {
            self.steps.pop_front();
        }
    }

    fn undo_insert(&mut self, i: u64) {
        let step = self.steps.pop_back().expect("no insertion left to undo");
        assert_eq!(step.position, i, "the last insertion was at another position");
        self.f_tree.undo(step.f);
        self.l_tree.undo(step.l);
        self.runs.undo(step.runs);
    }

    fn runs(&self) -> u64 {
        self.runs.len() as u64
    }

    fn heap_bytes(&self) -> usize {
        use std::mem::size_of;
        let journal: usize = self
            .steps
            .iter()
            .map(|s| size_of::<Step<A>>() + s.runs.heap_bytes() + s.l.heap_bytes() + s.f.heap_bytes())
            .sum();
        self.runs.sym.capacity() * size_of::<Symbol>()
            + self.runs.label.capacity() * size_of::<u64>()
            + (self.runs.prev.capacity() + self.runs.next.capacity()) * size_of::<u32>()
            + self.l_tree.heap_bytes()
            + self.f_tree.heap_bytes()
            + journal
    }

    fn for_each_run(&self, f: &mut dyn FnMut(Symbol, u64)) {
        self.l_tree.for_each_leaf(self.l_tree.root, &mut |e| f(self.runs.sym[e.id as usize], e.w));
    }

    /// One descent in the L-tree, to its part that holds the range.
    fn runs_in(&self, a: u64, b: u64, mut most: usize, f: &mut dyn FnMut(Symbol, u64)) -> bool {
        assert!(a <= b && b <= self.l_tree.total, "range out of bounds");
        // An empty range may lie inside a run.
        a == b
            || self.l_tree.scan_range(self.l_tree.root, a, b, &mut most, &mut |run, length| {
                f(self.runs.sym[run as usize], length)
            })
    }
}

impl AugmentedRle for BTreeRle<Majority> {
    /// Combines the cancellation summaries of the `O(log r)` subtrees and of
    /// the two partial runs that make up `L[a..b]` (Avnery 2026,
    /// Algorithm B.1, on a B+-tree).
    fn candidate(&self, a: u64, b: u64) -> Option<Symbol> {
        assert!(a <= b && b <= self.l_tree.total, "range out of bounds");
        if a == b {
            return None;
        }
        let summary = self.l_tree.fold_range(&self.runs, self.l_tree.root, a, b);
        (summary.count > 0).then_some(summary.sym)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::SplitMix64;

    #[test]
    fn cancellation_summaries_follow_equation_3() {
        let s = |sym, count| Majority { sym, count };
        assert_eq!(s(1, 3).combine(s(1, 2)), s(1, 5));
        assert_eq!(s(1, 3).combine(s(2, 2)), s(1, 1));
        assert_eq!(s(1, 2).combine(s(2, 3)), s(2, 1));
        assert_eq!(s(1, 2).combine(s(2, 2)), Majority::NEUTRAL);
        assert_eq!(Majority::NEUTRAL.combine(s(4, 1)), s(4, 1));
        assert_eq!(s(4, 1).combine(Majority::NEUTRAL), s(4, 1));
        // The example after Lemma 14: a^3 d^2 b^3 d^2 c^3 is not associative.
        let runs = [s(0, 3), s(3, 2), s(1, 3), s(3, 2), s(2, 3)];
        let left_to_right = runs.iter().fold(Majority::NEUTRAL, |acc, &r| acc.combine(r));
        let right_to_left = runs.iter().rev().fold(Majority::NEUTRAL, |acc, &r| r.combine(acc));
        assert_eq!(left_to_right, s(2, 3));
        assert_eq!(right_to_left, s(0, 3));

        // "d is the unique most common symbol but no parenthesization leads
        // to d as the winning summary": try all 14 of them.
        fn bracketings(runs: &[Majority]) -> Vec<Majority> {
            if runs.len() == 1 {
                return vec![runs[0]];
            }
            let mut out = Vec::new();
            for cut in 1..runs.len() {
                for l in bracketings(&runs[..cut]) {
                    for r in bracketings(&runs[cut..]) {
                        out.push(l.combine(r));
                    }
                }
            }
            out
        }
        let outcomes = bracketings(&runs);
        assert_eq!(outcomes.len(), 14);
        assert!(outcomes.iter().all(|m| m.count == 0 || m.sym != 3), "{outcomes:?}");
        // Every outcome is a valid summary: here, a single symbol's surplus.
        assert!(outcomes.iter().all(|m| m.count <= 3));
    }

    /// Labels stay increasing, and relabelling stays cheap, under the worst
    /// insertion pattern for a naive scheme: always at the same place.
    #[test]
    fn order_maintenance_under_adversarial_insertions() {
        for pattern in 0..3 {
            let mut runs = Runs::new();
            let first = runs.insert_after(NIL, 0);
            let mut last = first;
            let n = 200_000u32;
            for k in 1..n {
                last = match pattern {
                    0 => runs.insert_after(first, k), // always right after the first run
                    1 => runs.insert_after(NIL, k),   // always at the head
                    _ => runs.insert_after(last, k),  // always at the tail
                };
            }
            let mut cur = runs.head;
            let mut count = 1;
            while runs.next[cur as usize] != NIL {
                let nxt = runs.next[cur as usize];
                assert!(runs.label[cur as usize] < runs.label[nxt as usize]);
                cur = nxt;
                count += 1;
            }
            assert_eq!(count, n);
            // O(log r) amortized relabellings per insertion; log2(n) < 18.
            assert!(runs.relabelled < 64 * 18 * u64::from(n), "relabelled {} times", runs.relabelled);
        }
    }

    #[test]
    fn order_maintenance_under_random_insertions() {
        let mut rng = SplitMix64::new(11);
        let mut runs = Runs::new();
        let mut order: Vec<u32> = vec![runs.insert_after(NIL, 0)];
        for k in 1..3000u32 {
            // Insert after a random element, or at the head.
            let at = rng.below(order.len() as u64 + 1) as usize;
            let id = if at == 0 { runs.insert_after(NIL, k) } else { runs.insert_after(order[at - 1], k) };
            order.insert(at, id);
            assert!(order.windows(2).all(|p| runs.label[p[0] as usize] < runs.label[p[1] as usize]));
        }
    }
}
