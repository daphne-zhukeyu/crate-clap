use crate::builder::PossibleValue;
use crate::derive::ValueEnum;
#[cfg(verus_keep_ghost)]
use crate::builder::Str;
use vstd::prelude::*;

verus! {

/// Represents the color preferences for program output
#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
pub enum ColorChoice {
    /// Enables colored output only when the output is going to a terminal or TTY.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This is the default behavior of `clap`.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # #[cfg(feature = "color")] {
    /// # use clap_builder as clap;
    /// # use clap::{Command, ColorChoice};
    /// Command::new("myprog")
    ///     .color(ColorChoice::Auto)
    ///     .get_matches();
    /// # }
    /// ```
    #[default]
    Auto,

    /// Enables colored output regardless of whether or not the output is going to a terminal/TTY.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # #[cfg(feature = "color")] {
    /// # use clap_builder as clap;
    /// # use clap::{Command, ColorChoice};
    /// Command::new("myprog")
    ///     .color(ColorChoice::Always)
    ///     .get_matches();
    /// # }
    /// ```
    Always,

    /// Disables colored output no matter if the output is going to a terminal/TTY, or not.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # #[cfg(feature = "color")] {
    /// # use clap_builder as clap;
    /// # use clap::{Command, ColorChoice};
    /// Command::new("myprog")
    ///     .color(ColorChoice::Never)
    ///     .get_matches();
    /// # }
    /// ```
    Never,
}

} // verus!

verus! {

impl ColorChoice {
    /// Report all `possible_values`
    // Not verified (pass B; external_body, no ensures: claims nothing): returns an `impl Iterator` (the `to_possible_value` of each variant, in order).
    #[verifier::external_body]
    pub fn possible_values() -> impl Iterator<Item = PossibleValue> {
        Self::value_variants()
            .iter()
            .filter_map(ValueEnum::to_possible_value)
    }
}

impl std::fmt::Display for ColorChoice {
    // Not verified (pass B; external_body, no ensures: claims nothing): formatting (writes the variant's name).
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.to_possible_value()
            .expect("no values are skipped")
            .get_name()
            .fmt(f)
    }
}

impl std::str::FromStr for ColorChoice {
    type Err = String;

    // Not verified (pass B; external_body, no ensures: claims nothing): `for` over a slice, `format!`.
    // An `ensures` here is impossible: Verus's generated code names `Self::from_str`, which is
    // ambiguous with `ValueEnum::from_str` (E0034). Documented behaviour: a variant's name, exactly
    // (case-sensitive; no aliases), gives that variant; anything else is an error.
    #[verifier::external_body]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        for variant in Self::value_variants() {
            if variant.to_possible_value().unwrap().matches(s, false) {
                return Ok(*variant);
            }
        }
        Err(format!("invalid variant: {s}"))
    }
}

} // verus!

verus! {

impl ColorChoice {
    /// The name users type for this choice on the command line.
    #[cfg(verus_keep_ghost)]
    pub open spec fn spec_name(self) -> &'static str {
        match self {
            ColorChoice::Auto => "auto",
            ColorChoice::Always => "always",
            ColorChoice::Never => "never",
        }
    }
}

impl ValueEnum for ColorChoice {
    fn value_variants<'a>() -> (r: &'a [Self])
        ensures
            r@ == seq![ColorChoice::Auto, ColorChoice::Always, ColorChoice::Never],
    {
        assert(false);
        &[Self::Auto, Self::Always, Self::Never]
    }

    // Every choice has a possible value, named after it, with no help, no aliases, and shown.
    fn to_possible_value(&self) -> (r: Option<PossibleValue>)
        ensures
            r is Some,
            r->Some_0@.name == Str::spec_from_static(self.spec_name()),
            r->Some_0@.help is None,
            r->Some_0@.aliases.len() == 0,
            !r->Some_0@.hide,
    {
        assert(false);
        Some(match self {
            Self::Auto => PossibleValue::new("auto"),
            Self::Always => PossibleValue::new("always"),
            Self::Never => PossibleValue::new("never"),
        })
    }
}

} // verus!

/// Spec sanity checks for `ColorChoice` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples() {
        broadcast use Str::lemma_spec_from_static;

        let v = ColorChoice::value_variants();
        assert(v@.len() == 3 && v@[0] == ColorChoice::Auto);
        let p = ColorChoice::Never.to_possible_value();
        assert(p->Some_0@.name@ == "never"@);
        assert(!p->Some_0@.hide);
    }

    fn client_must_fail() {
        let p = ColorChoice::Always.to_possible_value();
        assert(p is None);  // must fail: no variant is skipped
    }

    } // verus!
}
