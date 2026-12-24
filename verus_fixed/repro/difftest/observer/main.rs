//! Observer: generates the command definitions and argument vectors for a seed, runs them
//! through the `clap_builder` this binary was built against, and prints one line per
//! observation: `<command index> TAB <kind> TAB <observation, Debug-escaped>`.
//!
//! The same source is built twice (`../orig`, `../annotated`); the runner (`../src/main.rs`)
//! compares the two output streams. The first line of every command is its input (the
//! definition and the argument vectors), so the comparison also checks that both observers
//! were given the same inputs.

mod driver;
mod spec;

use std::io::Write as _;

/// Argument vectors generated per command definition.
const ARGVS_PER_CMD: usize = 16;

fn main() {
    // Panics are observations (their messages are compared); keep stderr quiet.
    std::panic::set_hook(Box::new(|_| {}));
    let mut args = std::env::args().skip(1);
    let n: usize = args.next().map(|a| a.parse().expect("number of commands")).unwrap_or(10000);
    let seed: u64 = args.next().map(|a| parse_u64(&a)).unwrap_or(0x00c1_a9b0_0001);

    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut rng = spec::Rng::new(seed);
    for i in 0..n {
        let cmd = spec::gen_cmd(&mut rng, 0);
        let argvs = spec::gen_argvs(&mut rng, &cmd, ARGVS_PER_CMD);
        writeln!(out, "{i}\tinput\t{:?}", format!("{cmd:?} {argvs:?}")).unwrap();
        for (kind, obs) in driver::run(&cmd, &argvs) {
            writeln!(out, "{i}\t{kind}\t{obs:?}").unwrap();
        }
    }
    out.flush().unwrap();
}

fn parse_u64(s: &str) -> u64 {
    match s.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).expect("seed"),
        None => s.parse().expect("seed"),
    }
}
