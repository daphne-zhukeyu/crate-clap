use crate::builder::StyledStr;
use crate::util::color::ColorChoice;
#[allow(unused_imports)]
use vstd::prelude::*;

#[verus_verify]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stream {
    Stdout,
    Stderr,
}

#[verus_verify]
#[derive(Clone, Debug)]
pub(crate) struct Colorizer {
    stream: Stream,
    #[allow(unused)]
    color_when: ColorChoice,
    content: StyledStr,
}

verus! {

impl Colorizer {
    /// Spec: the stream it prints to.
    pub(crate) closed spec fn spec_stream(&self) -> Stream {
        self.stream
    }

    /// Spec: when it uses colors.
    pub(crate) closed spec fn spec_color_when(&self) -> ColorChoice {
        self.color_when
    }

    /// Spec: what it prints.
    pub(crate) closed spec fn spec_content(&self) -> StyledStr {
        self.content
    }
}

} // verus!

#[verus_verify]
impl Colorizer {
    #[verus_spec(ret =>
        ensures
            ret.spec_stream() == stream,
            ret.spec_color_when() == color_when,
            ret.spec_content()@ == Seq::<char>::empty(),
    )]
    pub(crate) fn new(stream: Stream, color_when: ColorChoice) -> Self {
        Self {
            stream,
            color_when,
            content: Default::default(),
        }
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_stream() == self.spec_stream(),
            ret.spec_color_when() == self.spec_color_when(),
            ret.spec_content() == content,
    )]
    pub(crate) fn with_content(mut self, content: StyledStr) -> Self {
        self.content = content;
        self
    }
}

/// Printing methods.
impl Colorizer {
    #[cfg(feature = "color")]
    pub(crate) fn print(&self) -> std::io::Result<()> {
        let color_when = match self.color_when {
            ColorChoice::Always => anstream::ColorChoice::Always,
            ColorChoice::Auto => anstream::ColorChoice::Auto,
            ColorChoice::Never => anstream::ColorChoice::Never,
        };

        let mut stdout;
        let mut stderr;
        let writer: &mut dyn std::io::Write = match self.stream {
            Stream::Stderr => {
                stderr = anstream::AutoStream::new(std::io::stderr().lock(), color_when);
                &mut stderr
            }
            Stream::Stdout => {
                stdout = anstream::AutoStream::new(std::io::stdout().lock(), color_when);
                &mut stdout
            }
        };

        self.content.write_to(writer)
    }

    #[cfg(not(feature = "color"))]
    pub(crate) fn print(&self) -> std::io::Result<()> {
        // [e]println can't be used here because it panics
        // if something went wrong. We don't want that.
        match self.stream {
            Stream::Stdout => {
                let stdout = std::io::stdout();
                let mut stdout = stdout.lock();
                self.content.write_to(&mut stdout)
            }
            Stream::Stderr => {
                let stderr = std::io::stderr();
                let mut stderr = stderr.lock();
                self.content.write_to(&mut stderr)
            }
        }
    }
}

/// Color-unaware printing. Never uses coloring.
impl std::fmt::Display for Colorizer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.content.fmt(f)
    }
}

// The derived `PartialEq` compares the variants (for Verus only).
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::cmp::PartialEqSpecImpl;

    verus! {

    impl PartialEqSpecImpl for Stream {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Stream) -> bool {
            *self == *other
        }
    }

    } // verus!
}
