use std::str::FromStr;
use vstd::prelude::*;

/// Provide shell with hint on how to complete an argument.
///
/// See [`Arg::value_hint`][crate::Arg::value_hint] to set this on an argument.
///
/// See the `clap_complete` crate for completion script generation.
///
/// Overview of which hints are supported by which shell:
///
/// | Hint                   | zsh | fish[^1] | dynamic |
/// | ---------------------- | --- | ---------|---------|
/// | `AnyPath`              | Yes | Yes      | Yes     |
/// | `FilePath`             | Yes | Yes      | Yes     |
/// | `DirPath`              | Yes | Yes      | Yes     |
/// | `ExecutablePath`       | Yes | Partial  | Yes     |
/// | `CommandName`          | Yes | Yes      | No      |
/// | `CommandString`        | Yes | Partial  | No      |
/// | `CommandWithArguments` | Yes |          | No      |
/// | `Username`             | Yes | Yes      | No      |
/// | `Hostname`             | Yes | Yes      | No      |
/// | `Url`                  | Yes |          | No      |
/// | `EmailAddress`         | Yes |          | No      |
///
/// [^1]: fish completions currently only support named arguments (e.g. -o or --opt), not
///       positional arguments.
#[verus_verify]
#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
#[non_exhaustive]
pub enum ValueHint {
    /// Default value if hint is not specified. Follows shell default behavior, which is usually
    /// auto-completing filenames.
    Unknown,
    /// None of the hints below apply. Disables shell completion for this argument.
    Other,
    /// Any existing path.
    AnyPath,
    /// Path to a file.
    FilePath,
    /// Path to a directory.
    DirPath,
    /// Path to an executable file.
    ExecutablePath,
    /// Name of a command, without arguments. May be relative to PATH, or full path to executable.
    CommandName,
    /// A single string containing a command and its arguments.
    CommandString,
    /// Capture the remaining arguments as a command name and arguments for that command. This is
    /// common when writing shell wrappers that execute another command, for example `sudo` or `env`.
    ///
    /// This hint is special, the argument must be a positional argument and have
    /// [`.num_args(1..)`] and Command must use [`Command::trailing_var_arg(true)`]. The result is that the
    /// command line `my_app ls -la /` will be parsed as `["ls", "-la", "/"]` and clap won't try to
    /// parse the `-la` argument itself.
    ///
    /// [`Command::trailing_var_arg(true)`]: crate::Command::trailing_var_arg
    /// [`.num_args(1..)`]: crate::Arg::num_args()
    CommandWithArguments,
    /// Name of a local operating system user.
    Username,
    /// Host name of a computer.
    /// Shells usually parse `/etc/hosts` and `.ssh/known_hosts` to complete hostnames.
    Hostname,
    /// Complete web address.
    Url,
    /// Email address.
    EmailAddress,
}

// Written out instead of `#[derive(Default)]` (the same code), which Verus ignores.
#[verus_verify]
impl Default for ValueHint {
    #[verus_spec(ret => ensures ret is Unknown)]
    fn default() -> Self {
        Self::Unknown
    }
}

#[cfg(feature = "unstable-ext")]
impl crate::builder::ArgExt for ValueHint {}

#[cfg(verus_keep_ghost)]
use crate::trusted::spec_to_ascii_lowercase;

verus! {

impl ValueHint {
    /// Spec: the name that `from_str` knows the hint by.
    pub closed spec fn spec_name(self) -> Seq<char> {
        match self {
            ValueHint::Unknown => "unknown"@,
            ValueHint::Other => "other"@,
            ValueHint::AnyPath => "anypath"@,
            ValueHint::FilePath => "filepath"@,
            ValueHint::DirPath => "dirpath"@,
            ValueHint::ExecutablePath => "executablepath"@,
            ValueHint::CommandName => "commandname"@,
            ValueHint::CommandString => "commandstring"@,
            ValueHint::CommandWithArguments => "commandwitharguments"@,
            ValueHint::Username => "username"@,
            ValueHint::Hostname => "hostname"@,
            ValueHint::Url => "url"@,
            ValueHint::EmailAddress => "emailaddress"@,
        }
    }
}

} // verus!

#[verus_verify]
impl FromStr for ValueHint {
    type Err = String;
    #[verus_spec(ret =>
        ensures
            // the hint of that name, ignoring ASCII case
            ret matches Ok(h) ==> h.spec_name() == spec_to_ascii_lowercase(s@),
            ret is Err ==> forall|h: ValueHint| #[trigger] h.spec_name() != spec_to_ascii_lowercase(s@),
    )]
    fn from_str(s: &str) -> Result<Self, <Self as FromStr>::Err> {
        // (comparisons instead of a `match`: Verus does not support string patterns)
        let lower = s.to_ascii_lowercase();
        let lower = lower.as_str();
        Ok(if lower == "unknown" {
            Self::Unknown
        } else if lower == "other" {
            Self::Other
        } else if lower == "anypath" {
            Self::AnyPath
        } else if lower == "filepath" {
            Self::FilePath
        } else if lower == "dirpath" {
            Self::DirPath
        } else if lower == "executablepath" {
            Self::ExecutablePath
        } else if lower == "commandname" {
            Self::CommandName
        } else if lower == "commandstring" {
            Self::CommandString
        } else if lower == "commandwitharguments" {
            Self::CommandWithArguments
        } else if lower == "username" {
            Self::Username
        } else if lower == "hostname" {
            Self::Hostname
        } else if lower == "url" {
            Self::Url
        } else if lower == "emailaddress" {
            Self::EmailAddress
        } else {
            return Err(format!("unknown ValueHint: `{s}`"));
        })
    }
}
