//! Client-side checks of clap_builder's Verus specifications (see Cargo.toml).
#![allow(unused_imports, dead_code, unused_variables)]

use vstd::prelude::*;

mod action;
mod arg;
mod arg_group;
mod command;
mod id;
mod matches;
mod possible_value;
mod range;
mod resettable;
mod str;
mod styling;
