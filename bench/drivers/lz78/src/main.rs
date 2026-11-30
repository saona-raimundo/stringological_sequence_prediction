//! Next-symbol prediction with the LZ78 sequential probability assignment
//! of Sagan and Weissman ("A Family of LZ78-based Universal Sequential
//! Probability Assignments", arXiv:2410.06589), using their crate
//! `lz78-rust`. This file only drives that crate: it contains no prediction
//! algorithm.
//!
//! The assignment is used online, as in the paper: before every symbol the
//! model gives a distribution for it -- the Dirichlet mixture at the node of
//! the LZ78 tree that the phrase being parsed has reached -- and then it is
//! trained on the symbol. The guess is the symbol with the largest
//! probability, the smallest such symbol in a tie.
//!
//! ```text
//! lz78-driver plain [GAMMA]          the assignment of the paper
//! lz78-driver backshift [GAMMA]      the same model, asked the way the crate's Python
//!                                    interface asks a trained model by default: at the
//!                                    root or at a leaf of the tree, the last 5 symbols
//!                                    are parsed again to find a node that has statistics
//! ```
//!
//! GAMMA is the Dirichlet parameter (default 1/2, the crate's default).
//!
//! Standard input, one sequence per line:   `SIGMA N s_0 ... s_{N-1}`
//! Standard output, two lines per sequence: `g_0 ... g_{N-1}` and `# bits B failures 0`,
//! where `g_0` is -1 and B is the log-loss of the sequence in bits, with
//! `log2(SIGMA)` charged for the first symbol.

use std::io::{self, BufRead, Write};

use lz78::spa::config::{DirichletConfigBuilder, LZ78ConfigBuilder};
use lz78::spa::dirichlet::DirichletSPATree;
use lz78::spa::lz_transform::LZ78SPA;
use lz78::spa::SPA;

/// The number of past symbols handed over as context in `backshift` mode;
/// only the last 5 are used.
const CONTEXT: usize = 16;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let backshift = match args.first().map(String::as_str) {
        Some("plain") => false,
        Some("backshift") => true,
        _ => {
            eprintln!("usage: lz78-driver plain|backshift [GAMMA] < sequences > guesses");
            std::process::exit(2);
        }
    };
    let gamma: f64 = args.get(1).map_or(0.5, |g| g.parse().expect("a number"));
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in io::stdin().lock().lines() {
        let line = line.expect("a line");
        let mut fields = line.split_whitespace().map(|f| f.parse::<u32>().expect("a number"));
        let sigma = fields.next().expect("an alphabet size");
        let n = fields.next().expect("a length") as usize;
        let x: Vec<u32> = fields.collect();
        assert_eq!(x.len(), n);

        // The configuration of the crate's Python interface (LZ78SPA.__init__).
        let mut dirichlet = DirichletConfigBuilder::new(sigma);
        dirichlet.gamma(gamma).lb_and_temp(1e-4, 1.0, true);
        let mut config = LZ78ConfigBuilder::new(dirichlet.build_enum()).build_enum();
        let mut asking = LZ78ConfigBuilder::new(dirichlet.build_enum()).backshift(5, true).build_enum();
        let mut state = config.get_new_state();
        let mut spa: LZ78SPA<DirichletSPATree> = LZ78SPA::new(&config).expect("a model");

        let mut guesses = String::with_capacity(2 * n);
        let mut bits = 0.0;
        for (t, &c) in x.iter().enumerate() {
            if t == 0 {
                guesses.push_str("-1");
                bits += f64::from(sigma).log2();
            } else {
                let distribution = if backshift {
                    // Asking moves the position in the tree: ask a copy.
                    let mut probe = state.clone();
                    let context = &x[t.saturating_sub(CONTEXT)..t];
                    spa.spa(&mut asking, &mut probe, Some(context)).expect("a distribution")
                } else {
                    spa.spa(&mut config, &mut state, None).expect("a distribution")
                };
                let mut guess = 0;
                for (a, &p) in distribution.iter().enumerate() {
                    if p > distribution[guess] {
                        guess = a;
                    }
                }
                guesses.push(' ');
                guesses.push_str(&guess.to_string());
                bits -= distribution[c as usize].log2();
            }
            spa.train_on_symbol(c, &mut config, &mut state).expect("a lesson");
        }
        writeln!(out, "{guesses}").expect("the output");
        writeln!(out, "# bits {bits} failures 0").expect("the output");
        out.flush().expect("the output");
    }
}
