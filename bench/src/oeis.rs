//! The OEIS as a benchmark: the sequences of the On-Line Encyclopedia of
//! Integer Sequences that take few distinct values, read from the entries
//! of the official data repository (https://github.com/oeis/oeisdata).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use strpred::Symbol;

/// One sequence of the encyclopedia.
pub struct Entry {
    /// The A-number.
    pub id: String,
    /// The name (the `%N` line).
    pub name: String,
    /// The keywords (the `%K` line).
    pub keywords: Vec<String>,
    /// The terms shown in the entry (the `%S`, `%T` and `%U` lines), as
    /// symbols numbered in order of first appearance.
    pub terms: Vec<Symbol>,
    /// The number of distinct values among the terms.
    pub alphabet: u32,
}

/// Reads one `.seq` file; `None` if it has no terms.
pub fn parse(path: &Path) -> Option<Entry> {
    let text = fs::read_to_string(path).ok()?;
    let mut entry =
        Entry { id: String::new(), name: String::new(), keywords: Vec::new(), terms: Vec::new(), alphabet: 0 };
    let mut values: BTreeMap<String, Symbol> = BTreeMap::new();
    for line in text.lines() {
        // "%S A010060 0,1,1,0,..."
        let mut fields = line.splitn(3, ' ');
        let (Some(tag), Some(id), Some(rest)) = (fields.next(), fields.next(), fields.next()) else { continue };
        match tag {
            "%S" | "%T" | "%U" => {
                entry.id = id.to_owned();
                for term in rest.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                    let next = values.len() as Symbol;
                    entry.terms.push(*values.entry(term.to_owned()).or_insert(next));
                }
            }
            "%N" => entry.name = rest.to_owned(),
            "%K" => entry.keywords = rest.split(',').map(|k| k.trim().to_owned()).collect(),
            _ => {}
        }
    }
    entry.alphabet = values.len() as u32;
    (!entry.terms.is_empty()).then_some(entry)
}

/// All entries under `root` (the `seq` directory of the repository), in
/// order of A-number.
pub fn entries(root: &Path) -> Vec<Entry> {
    let mut files = Vec::new();
    let mut directories: Vec<_> = fs::read_dir(root).expect("the seq directory").flatten().map(|d| d.path()).collect();
    directories.sort();
    for directory in directories {
        if let Ok(listing) = fs::read_dir(&directory) {
            files.extend(listing.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "seq")));
        }
    }
    files.sort();
    files.iter().filter_map(|path| parse(path)).collect()
}

/// A rough description of what a sequence is, from its keywords and its
/// name; the first that applies.
pub fn category(entry: &Entry) -> &'static str {
    let name = entry.name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    let keyword = |k: &str| entry.keywords.iter().any(|x| x == k);
    if keyword("cons") || keyword("cofr") {
        "digits or partial quotients of a constant (keywords cons, cofr)"
    } else if keyword("tabl") || keyword("tabf") {
        "triangle read by rows (keywords tabl, tabf)"
    } else if has(&["period ", "periodic", "repeat "]) {
        "periodic, by its name"
    } else if has(&[
        "morphism",
        "thue-morse",
        "automatic",
        "fixed point",
        "paperfolding",
        "paper-folding",
        "rudin-shapiro",
        "sturmian",
        "fibonacci word",
        "kolakoski",
        "substitution",
        "trajectory of",
    ]) {
        "morphic or automatic, by its name"
    } else if has(&["expansion of"]) {
        "coefficients of a series (\"expansion of\")"
    } else if has(&["characteristic function", "indicator"]) {
        "characteristic function, by its name"
    } else if has(&[" mod ", "modulo", "parity"]) {
        "reduction modulo m, by its name"
    } else {
        "other"
    }
}
