//! `Arg::from(&arg)` clones, and cloning a custom value parser runs its own `Clone`: the copy need
//! not have "every field the same". Evidence for the note on `Arg: From<&Arg>` in
//! `claude_human_spec_comparison/spec_proofs.rs`; std's `Clone` contract asks for no more than a
//! "duplicate", so this is not a bug in clap.
use clap_builder::builder::TypedValueParser;
use clap_builder::{Arg, Command};

/// A parser that counts how often it was cloned and returns that count as the parsed value.
struct CountsClones(u32);

impl Clone for CountsClones {
    fn clone(&self) -> Self {
        Self(self.0 + 1)
    }
}

impl TypedValueParser for CountsClones {
    type Value = u32;

    fn parse_ref(
        &self,
        _: &Command,
        _: Option<&Arg>,
        _: &std::ffi::OsStr,
    ) -> Result<u32, clap_builder::Error> {
        Ok(self.0)
    }
}

fn parsed(arg: Arg) -> u32 {
    let m = Command::new("prog")
        .arg(arg)
        .get_matches_from(["prog", "value"]);
    *m.get_one::<u32>("x").expect("given")
}

#[test]
fn from_ref_can_change_the_value_parser() {
    let arg = Arg::new("x").value_parser(CountsClones(0));
    let copy = Arg::from(&arg);
    assert_eq!(parsed(copy), parsed(arg) + 1);
}
