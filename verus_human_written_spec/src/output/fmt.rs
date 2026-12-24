use crate::builder::StyledStr;
use crate::util::color::ColorChoice;
use vstd::prelude::*;

verus! {

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stream {
    Stdout,
    Stderr,
}


#[derive(Clone, Debug)]
pub(crate) struct Colorizer {
    stream: Stream,
    #[allow(unused)]
    color_when: ColorChoice,
    content: StyledStr,
}

/// Ghost view of `Colorizer`: the target stream, when to color, and the text.
#[cfg(verus_keep_ghost)]
pub(crate) ghost struct ColorizerView {
    pub(crate) stream: Stream,
    pub(crate) color_when: ColorChoice,
    pub(crate) content: StyledStr,
}

#[cfg(verus_keep_ghost)]
impl View for Colorizer {
    type V = ColorizerView;

    closed spec fn view(&self) -> ColorizerView {
        ColorizerView { stream: self.stream, color_when: self.color_when, content: self.content }
    }
}

impl Colorizer {
    pub(crate) fn new(stream: Stream, color_when: ColorChoice) -> (r: Self)
        ensures
            r@.stream == stream,
            r@.color_when == color_when,
            r@.content@.len() == 0,
    {
        assert(false);
        Self {
            stream,
            color_when,
            content: Default::default(),
        }
    }

    pub(crate) fn with_content(mut self, content: StyledStr) -> (r: Self)
        ensures
            r@ == (ColorizerView { content, ..self@ }),
    {
        assert(false);
        self.content = content;
        self
    }
}

} // verus!

verus! {

/// Printing methods.
impl Colorizer {
    #[cfg(feature = "color")]
    // Not verified (pass B; external_body, no ensures: claims nothing): terminal output (`anstream`/`std::io` writes) and `fmt::Formatter` formatting are not modelled.
    #[verifier::external_body]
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
    // Not verified (pass B; external_body, no ensures: claims nothing): terminal output (`anstream`/`std::io` writes) and `fmt::Formatter` formatting are not modelled.
    #[verifier::external_body]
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
    // Not verified (pass B; external_body, no ensures: claims nothing): terminal output (`anstream`/`std::io` writes) and `fmt::Formatter` formatting are not modelled.
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.content.fmt(f)
    }
}

} // verus!

/// Client checks for the `Colorizer` specs.
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples(s: StyledStr) {
        let c = Colorizer::new(Stream::Stdout, ColorChoice::Never);
        assert(c@.stream == Stream::Stdout);
        assert(c@.content@.len() == 0);
        let c2 = c.with_content(s);
        assert(c2@.content == s);
        assert(c2@.color_when == ColorChoice::Never);
    }

    fn client_must_fail() {
        let c = Colorizer::new(Stream::Stderr, ColorChoice::Never);
        assert(c@.stream == Stream::Stdout);  // must fail: the stream given was Stderr
    }

    } // verus!
}
