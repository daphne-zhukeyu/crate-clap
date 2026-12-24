//! Differential test runner: builds the two observers (debug profile, so `debug_assert!`s and
//! clap's debug-build checks run, as in the unit tests), runs both with the same arguments and
//! compares their output streams command by command.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{ChildStdout, Command, Stdio};

const ARGVS_PER_CMD: usize = 16; // must match observer/main.rs

struct Stream {
    reader: BufReader<ChildStdout>,
    pending: Option<String>,
}

impl Stream {
    fn next_line(&mut self) -> Option<String> {
        if let Some(l) = self.pending.take() {
            return Some(l);
        }
        let mut s = String::new();
        match self.reader.read_line(&mut s).expect("read observer output") {
            0 => None,
            _ => {
                if s.ends_with('\n') {
                    s.pop();
                }
                Some(s)
            }
        }
    }

    /// All lines of command `i`.
    fn group(&mut self, i: usize) -> Vec<String> {
        let prefix = format!("{i}\t");
        let mut v = Vec::new();
        while let Some(l) = self.next_line() {
            if l.starts_with(&prefix) {
                v.push(l);
            } else {
                self.pending = Some(l);
                break;
            }
        }
        v
    }
}

fn shorten(s: &str) -> String {
    const MAX: usize = 600;
    if s.len() <= MAX {
        s.to_string()
    } else {
        let mut end = MAX;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        format!("{}... ({} bytes)", &s[..end], s.len())
    }
}

fn main() {
    let mut default_config = false;
    let mut rest = Vec::new();
    for a in std::env::args().skip(1) {
        if a == "--default-config" {
            default_config = true;
        } else {
            rest.push(a);
        }
    }
    let n: usize = rest.first().map(|s| s.parse().expect("number of commands")).unwrap_or(10000);
    let seed = rest.get(1).cloned().unwrap_or_else(|| "0x00c1a9b00001".to_string());
    let config = if default_config { "default features" } else { "--no-default-features --features std" };

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = root.join("target").join(if default_config { "observers-default" } else { "observers-std" });
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    for pkg in ["orig", "annotated"] {
        let mut c = Command::new(&cargo);
        c.args(["build", "--quiet", "--manifest-path"]).arg(root.join(pkg).join("Cargo.toml"));
        c.arg("--target-dir").arg(&target);
        if default_config {
            c.args(["--features", "default-config"]);
        }
        let status = c.status().expect("run cargo build");
        assert!(status.success(), "building the {pkg} observer failed");
    }

    let spawn = |pkg: &str| {
        Command::new(target.join("debug").join(format!("observe-{pkg}")))
            .args([n.to_string(), seed.clone()])
            .stdout(Stdio::piped())
            .spawn()
            .expect("start observer")
    };
    let mut child_a = spawn("orig");
    let mut child_b = spawn("annotated");
    let mut a = Stream { reader: BufReader::new(child_a.stdout.take().unwrap()), pending: None };
    let mut b = Stream { reader: BufReader::new(child_b.stdout.take().unwrap()), pending: None };

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut mismatched = 0usize;
    for i in 0..n {
        let ga = a.group(i);
        let gb = b.group(i);
        assert!(!ga.is_empty() && !gb.is_empty(), "an observer stopped early, at command {i}");
        for l in &ga {
            let kind = l.split('\t').nth(1).unwrap_or("?");
            *counts.entry(kind.to_string()).or_default() += 1;
        }
        if ga != gb {
            mismatched += 1;
            if mismatched <= 5 {
                eprintln!("MISMATCH in command #{i}");
                eprintln!("  input: {}", shorten(&ga[0]));
                match ga.iter().zip(gb.iter()).find(|(x, y)| x != y) {
                    Some((x, y)) => {
                        // show the region around the first difference
                        let d = x.bytes().zip(y.bytes()).take_while(|(p, q)| p == q).count();
                        let mut from = d.saturating_sub(200);
                        while !x.is_char_boundary(from) {
                            from -= 1;
                        }
                        let kind = x.split('\t').nth(1).unwrap_or("?");
                        eprintln!("  {kind}, first difference at byte {d}:");
                        eprintln!("  original:  ...{}\n  annotated: ...{}", shorten(&x[from..]), shorten(&y[from..]));
                    }
                    None => eprintln!("  observation counts differ: {} vs {}", ga.len(), gb.len()),
                }
            }
        }
    }
    assert!(a.next_line().is_none() && b.next_line().is_none(), "an observer printed more than expected");
    let (sa, sb) = (child_a.wait().unwrap(), child_b.wait().unwrap());
    assert!(sa.success() && sb.success(), "an observer failed: {sa} / {sb}");

    let total: usize = counts.values().sum();
    println!("difftest ({config}, seed {seed}):");
    println!("  {n} generated command definitions, {} argument vectors", n * ARGVS_PER_CMD);
    for (k, v) in &counts {
        println!("  {k:<10} {v:>9} observations");
    }
    println!("  {:<10} {total:>9} observations compared", "total");
    if mismatched == 0 {
        println!("result: all observations identical");
    } else {
        println!("result: {mismatched} command definitions with differing observations");
        std::process::exit(1);
    }
}
