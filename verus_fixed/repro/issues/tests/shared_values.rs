//! `ArgMatches::remove_one` on a cloned `ArgMatches` gives a *clone* of the parsed value, not the
//! value: the values are in `Arc`s that the clone shares (`AnyValue::downcast_into`, `unwrap_or_else(
//! |arc| (*arc).clone())`). Evidence for the notes on `AnyValue::downcast_into`,
//! `unwrap_downcast_into`, `ArgMatches::remove_one` and `Extensions::remove` in
//! `claude_human_spec_comparison/spec_proofs.rs`; std's `Clone` contract asks for no more than a
//! "duplicate", so this is not a bug in clap.
use clap_builder::builder::ValueParser;
use clap_builder::{Arg, Command};

/// A value that counts how often it was cloned.
#[derive(Debug, PartialEq)]
struct CountsClones(u32);

impl Clone for CountsClones {
    fn clone(&self) -> Self {
        Self(self.0 + 1)
    }
}

fn parse(_: &str) -> Result<CountsClones, std::convert::Infallible> {
    Ok(CountsClones(0))
}

#[test]
fn remove_one_on_shared_matches_gives_a_clone() {
    let mut m = Command::new("prog")
        .arg(Arg::new("x").value_parser(ValueParser::new(parse)))
        .get_matches_from(["prog", "value"]);
    let mut shared = m.clone();
    assert_eq!(m.get_one::<CountsClones>("x"), Some(&CountsClones(0)));
    assert_eq!(shared.get_one::<CountsClones>("x"), Some(&CountsClones(0)));
    // `shared` still shares the value with `m`: a clone. `m` is then the only owner: the value.
    assert_eq!(shared.remove_one::<CountsClones>("x"), Some(CountsClones(1)));
    assert_eq!(m.remove_one::<CountsClones>("x"), Some(CountsClones(0)));
}
