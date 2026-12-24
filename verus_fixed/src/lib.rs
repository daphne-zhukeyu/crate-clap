// Copyright ⓒ 2015-2016 Kevin B. Knapp and [`clap-rs` contributors](https://github.com/clap-rs/clap/graphs/contributors).
// Licensed under the MIT license
// (see LICENSE or <http://opensource.org/licenses/MIT>) All files in the project carrying such
// notice may not be copied, modified, or distributed except according to those terms.

#![doc = include_str!("../README.md")]
#![doc(html_logo_url = "https://raw.githubusercontent.com/clap-rs/clap/main/assets/clap.png")]
#![cfg_attr(docsrs, feature(doc_cfg))]
// Verus expands `assume_specification` (src/trusted.rs) into an `unsafe fn`, which `forbid`
// would reject and no inner `allow` can override. Normal builds keep `forbid`; Verus builds use
// `deny` everywhere except the `trusted` module.
// Verus only: the specification of `AsRef` (`trusted.rs`) repeats std's `PointeeSized` bounds.
// `proc_macro_hygiene` is for loop invariants (an attribute on the loop); `pattern` is for the
// specifications of `str::find` and `str::replace` (`trusted.rs`), whose bound is unstable.
#![cfg_attr(verus_keep_ghost, feature(sized_hierarchy, proc_macro_hygiene, pattern))]
#![cfg_attr(not(verus_keep_ghost), forbid(unsafe_code))]
#![cfg_attr(verus_keep_ghost, deny(unsafe_code))]
#![warn(missing_docs)]
#![warn(clippy::print_stderr)]
#![warn(clippy::print_stdout)]

#[cfg(not(feature = "std"))]
compile_error!("`std` feature is currently required to build `clap`");

// Verus: the attribute macros (`verus_verify`, `verus_spec`, `proof!`) and `verus!`, which erase
// all ghost code in a normal build. The Verus driver also requires this import in the crate root.
#[allow(unused_imports)]
use vstd::prelude::*;

pub use crate::builder::ArgAction;
pub use crate::builder::Command;
pub use crate::builder::ValueHint;
pub use crate::builder::{Arg, ArgGroup};
pub use crate::parser::ArgMatches;
pub use crate::util::Id;
pub use crate::util::color::ColorChoice;

/// Command Line Argument Parser Error
///
/// See [`Command::error`] to create an error.
///
/// [`Command::error`]: crate::Command::error
pub type Error = error::Error<error::DefaultFormatter>;

pub use crate::derive::{Args, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};

#[macro_use]
#[allow(missing_docs)]
mod macros;

mod derive;

pub mod builder;
pub mod error;
pub mod parser;

mod mkeymap;
mod output;
mod util;
// Verus: the trusted base (assumed specifications and opaque types), in one place.
#[cfg(verus_keep_ghost)]
mod iter_lemmas;
#[cfg_attr(verus_keep_ghost, allow(unsafe_code))]
mod trusted;

#[verus_verify]
const INTERNAL_ERROR_MSG: &str = "Fatal internal error. Please consider filing a bug \
                                  report at https://github.com/clap-rs/clap/issues";

#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
