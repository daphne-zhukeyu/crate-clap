#![cfg_attr(not(feature = "help"), allow(unused_variables))]

// Internal
use crate::builder::Command;
use crate::builder::StyledStr;
use crate::output::Usage;
use vstd::prelude::*;

verus! {

/// Writes the parser help to the wrapped stream.
// Not verified (pass B; external_body + ensures, trusted): renders the help (override, template or auto help), then trims and appends a newline.
#[verifier::external_body]
pub(crate) fn write_help(writer: &mut StyledStr, cmd: &Command, usage: &Usage<'_>, use_long: bool)
    ensures
        // the help ends with a newline
        final(writer)@.len() > 0,
        final(writer)@.last() == '\n',
{
    debug!("write_help");

    if let Some(h) = cmd.get_override_help() {
        writer.push_styled(h);
    } else {
        #[cfg(feature = "help")]
        {
            use super::AutoHelp;
            use super::HelpTemplate;
            if let Some(tmpl) = cmd.get_help_template() {
                HelpTemplate::new(writer, cmd, usage, use_long)
                    .write_templated_help(tmpl.as_styled_str());
            } else {
                AutoHelp::new(writer, cmd, usage, use_long).write_help();
            }
        }

        #[cfg(not(feature = "help"))]
        {
            debug!("write_help: no help, `Command::override_help` and `help` is missing");
        }
    }

    // Remove any lines from unused sections
    writer.trim_start_lines();
    // Remove any whitespace caused by book keeping
    writer.trim_end();
    // Ensure there is still a trailing newline
    writer.push_str("\n");
}

} // verus!
