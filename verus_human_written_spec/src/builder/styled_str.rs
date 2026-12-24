#![cfg_attr(not(feature = "usage"), allow(dead_code))]
use std::borrow::Cow;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;
#[cfg(all(verus_keep_ghost, feature = "help"))]
use crate::verus_std_specs::seq_replace;
use vstd::prelude::*;

verus! {

/// Terminal-styling container
///
/// Styling may be encoded as [ANSI Escape Code](https://en.wikipedia.org/wiki/ANSI_escape_code)
///
/// # Examples
///
/// ```rust
/// # use clap_builder as clap;
/// // `cstr!` converts tags to ANSI codes
/// let after_help: &'static str = color_print::cstr!(
/// r#"<bold><underline>Examples</underline></bold>
///
///   <dim>$</dim> <bold>mybin --input file.toml</bold>
/// "#);
///
/// let cmd = clap::Command::new("mybin")
///     .after_help(after_help)  // The `&str` gets converted into a `StyledStr`
///     // ...
/// #   ;
/// ```
#[derive(Clone, Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StyledStr(String);

/// The buffer's characters, ANSI escape codes included.
#[cfg(verus_keep_ghost)]
impl View for StyledStr {
    type V = Seq<char>;

    closed spec fn view(&self) -> Seq<char> {
        self.0@
    }
}

impl StyledStr {
    /// Create an empty buffer
    pub const fn new() -> (r: Self)
        ensures
            r@ == Seq::<char>::empty(),
    {
        assert(false);
        Self(String::new())
    }

    /// Display using [ANSI Escape Code](https://en.wikipedia.org/wiki/ANSI_escape_code) styling
    #[cfg(feature = "color")]
    // Not verified (pass B; external_body, no ensures: claims nothing): returns an `impl Display`
    // that prints the text with its ANSI escape codes.
    #[verifier::external_body]
    pub fn ansi(&self) -> impl std::fmt::Display + '_ {
        self.0.as_str()
    }

    /// May allow the compiler to consolidate the `Drop`s for `msg`, reducing code size compared to
    /// `styled.push_str(&msg)`
    pub(crate) fn push_string(&mut self, msg: String)
        ensures
            final(self)@ == old(self)@ + msg@,
    {
        assert(false);
        self.0.push_str(&msg);
    }

    /// Appends a given string slice onto the end of this `StyledStr`.
    pub fn push_str(&mut self, msg: &str)
        ensures
            final(self)@ == old(self)@ + msg@,
    {
        assert(false);
        self.0.push_str(msg);
    }

    // Not verified (pass B; external_body + ensures, trusted): `str::find`, `split_at` and `trim` have no specs.
    #[verifier::external_body]
    pub(crate) fn trim_start_lines(&mut self)
        ensures
            // if the text up to and including the first newline is only whitespace, it is removed;
            // otherwise nothing changes
            ({
                let s = old(self)@;
                if exists|p: int| 0 <= p < s.len() && s[p] == '\n' {
                    let p = choose|p: int| 0 <= p < s.len() && s[p] == '\n' && forall|q: int| 0 <= q < p ==> s[q] != '\n';
                    if forall|q: int| 0 <= q <= p ==> vstd::std_specs::char::is_white_space(#[trigger] s[q]) {
                        final(self)@ == s.subrange(p + 1, s.len() as int)
                    } else {
                        final(self)@ == s
                    }
                } else {
                    final(self)@ == s
                }
            }),
    {
        if let Some(pos) = self.0.find('\n') {
            let (leading, help) = self.0.split_at(pos + 1);
            if leading.trim().is_empty() {
                self.0 = help.to_owned();
            }
        }
    }

    // Not verified (pass B; external_body + ensures, trusted): `str::trim_end` has no spec.
    #[verifier::external_body]
    pub(crate) fn trim_end(&mut self)
        ensures
            final(self)@ == crate::verus_std_specs::seq_trim_end(old(self)@),
    {
        self.0 = self.0.trim_end().to_owned();
    }

    #[cfg(feature = "help")]
    // Trusted body: `str::replace` has no spec.
    #[verifier::external_body]
    pub(crate) fn replace_newline_var(&mut self)
        ensures
            // every `{n}` becomes a newline
            final(self)@ == seq_replace(old(self)@, "{n}"@, "\n"@),
    {
        self.0 = self.0.replace("{n}", "\n");
    }

    #[cfg(feature = "help")]
    // Trusted body: `String::insert_str` and `str::replace` have no specs.
    #[verifier::external_body]
    pub(crate) fn indent(&mut self, initial: &str, trailing: &str)
        ensures
            // `initial` before the first line, `trailing` after every newline (including newlines
            // in `initial`)
            final(self)@ == seq_replace(initial@ + old(self)@, "\n"@, "\n"@ + trailing@),
    {
        self.0.insert_str(0, initial);

        let mut line_sep = "\n".to_owned();
        line_sep.push_str(trailing);
        self.0 = self.0.replace('\n', &line_sep);
    }

    #[cfg(all(not(feature = "wrap_help"), feature = "help"))]
    pub(crate) fn wrap(&mut self, _hard_width: usize)
        ensures
            // without `wrap_help`, text is not wrapped
            final(self)@ == old(self)@,
    {
        assert(false);
    }

    #[cfg(feature = "wrap_help")]
    // Not verified (pass B; external_body, no ensures: claims nothing): word wrapping (raw-pointer
    // offsets, `split_inclusive`, the textwrap helpers); the layout it produces is not documented.
    #[verifier::external_body]
    pub(crate) fn wrap(&mut self, hard_width: usize) {
        let mut new = String::with_capacity(self.0.len());

        let mut last = 0;
        let mut wrapper = crate::output::textwrap::wrap_algorithms::LineWrapper::new(hard_width);
        for content in self.iter_text() {
            // Preserve styling
            let current = content.as_ptr() as usize - self.0.as_str().as_ptr() as usize;
            if last != current {
                new.push_str(&self.0.as_str()[last..current]);
            }
            last = current + content.len();

            for (i, line) in content.split_inclusive('\n').enumerate() {
                if 0 < i {
                    // reset char count on newline, skipping the start as we might have carried
                    // over from a prior block of styled text
                    wrapper.reset();
                }
                let line = crate::output::textwrap::word_separators::find_words_ascii_space(line)
                    .collect::<Vec<_>>();
                new.extend(wrapper.wrap(line));
            }
        }
        if last != self.0.len() {
            new.push_str(&self.0.as_str()[last..]);
        }
        new = new.trim_end().to_owned();

        self.0 = new;
    }

    #[inline(never)]
    #[cfg(feature = "help")]
    // Not verified (pass B; external_body, no ensures: claims nothing): sums `display_width` over
    // the text without ANSI codes (`iter_text`); the width model is in `output/textwrap/core.rs`.
    #[verifier::external_body]
    pub(crate) fn display_width(&self) -> usize {
        let mut width = 0;
        for c in self.iter_text() {
            width += crate::output::display_width(c);
        }
        width
    }

    #[cfg(feature = "help")]
    pub(crate) fn is_empty(&self) -> (r: bool)
        ensures
            r == (self@.len() == 0),
    {
        assert(false);
        self.0.is_empty()
    }

    #[cfg(feature = "help")]
    pub(crate) fn as_styled_str(&self) -> (r: &str)
        ensures
            // the text, with any ANSI escape codes
            r@ == self@,
    {
        assert(false);
        &self.0
    }

    #[cfg(feature = "color")]
    // Not verified (pass B; external_body, no ensures: claims nothing): returns an `impl Iterator`
    // over the text pieces between ANSI codes (`anstream::adapter::strip_str`).
    #[verifier::external_body]
    pub(crate) fn iter_text(&self) -> impl Iterator<Item = &str> {
        anstream::adapter::strip_str(&self.0)
    }

    #[cfg(not(feature = "color"))]
    // Not verified (pass B; external_body, no ensures: claims nothing): returns an `impl Iterator` over an array.
    #[verifier::external_body]
    pub(crate) fn iter_text(&self) -> impl Iterator<Item = &str> {
        [self.0.as_str()].into_iter()
    }

    pub(crate) fn push_styled(&mut self, other: &Self)
        ensures
            final(self)@ == old(self)@ + other@,
    {
        assert(false);
        self.0.push_str(&other.0);
    }

    // Not verified (external): Verus rejects the signature: the `std::io::Write` trait (`dyn std::io::Write` parameter) is not declared to Verus. writes to a `dyn std::io::Write`.
    #[verifier::external]
    pub(crate) fn write_to(&self, buffer: &mut dyn std::io::Write) -> std::io::Result<()> {
        ok!(buffer.write_all(self.0.as_bytes()));

        Ok(())
    }

    /// The `StyledStr` holding exactly `s`.
    #[cfg(verus_keep_ghost)]
    pub closed spec fn spec_from_string(s: String) -> Self {
        Self(s)
    }

    /// `spec_from_string(s)` has the characters of `s`.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_spec_from_string(s: String)
        ensures
            #[trigger] Self::spec_from_string(s)@ == s@,
    {
        assert(false);
    }
}

impl Default for &'_ StyledStr {
    // Not verified (pass B; external_body + ensures, trusted): returns a reference to a `static`.
    #[verifier::external_body]
    fn default() -> (r: Self)
        ensures
            r@ == Seq::<char>::empty(),
    {
        static DEFAULT: StyledStr = StyledStr::new();
        &DEFAULT
    }
}

/// `StyledStr::from(s)` holds `s` itself.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<String> for StyledStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: String) -> Self {
        Self::spec_from_string(name)
    }
}

impl From<String> for StyledStr {
    fn from(name: String) -> Self {
        assert(false);
        Self(name)
    }
}

/// `StyledStr::from(&s)` has the characters of `s` (stated on the impl below; the copy is a new `String`).
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a String> for StyledStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: &'a String) -> Self {
        arbitrary()
    }
}

impl From<&'_ String> for StyledStr {
    fn from(name: &'_ String) -> (r: Self)
        ensures
            r@ == name@,
    {
        assert(false);
        let mut styled = Self::new();
        styled.push_str(name);
        styled
    }
}

/// `StyledStr::from(s)` has the characters of `s` (stated on the impl below).
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<&'static str> for StyledStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: &'static str) -> Self {
        arbitrary()
    }
}

impl From<&'static str> for StyledStr {
    fn from(name: &'static str) -> (r: Self)
        ensures
            r@ == name@,
    {
        assert(false);
        let mut styled = Self::new();
        styled.push_str(name);
        styled
    }
}

/// `StyledStr::from(&s)` has the characters of `s` (stated on the impl below).
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a &'static str> for StyledStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: &'a &'static str) -> Self {
        arbitrary()
    }
}

impl From<&'_ &'static str> for StyledStr {
    fn from(name: &'_ &'static str) -> (r: Self)
        ensures
            r@ == (*name)@,
    {
        assert(false);
        Self::from(*name)
    }
}

} // verus!

verus! {

impl From<Cow<'static, str>> for StyledStr {
    // Not verified (pass B; external_body, no ensures: claims nothing): `Cow` variants can't be matched in specs (D3).
    #[verifier::external_body]
    fn from(cow: Cow<'static, str>) -> Self {
        match cow {
            Cow::Borrowed(s) => Self::from(s),
            Cow::Owned(s) => Self::from(s),
        }
    }
}

} // verus!

verus! {

impl std::fmt::Write for StyledStr {
    #[inline]
    fn write_str(&mut self, s: &str) -> (r: Result<(), std::fmt::Error>)
        ensures
            r is Ok,
            final(self)@ == old(self)@ + s@,
    {
        assert(false);
        self.0.push_str(s);
        Ok(())
    }

    #[inline]
    fn write_char(&mut self, c: char) -> (r: Result<(), std::fmt::Error>)
        ensures
            r is Ok,
            final(self)@ == old(self)@.push(c),
    {
        assert(false);
        self.0.push(c);
        Ok(())
    }
}

} // verus!

verus! {

/// Color-unaware printing. Never uses coloring.
impl std::fmt::Display for StyledStr {
    // Not verified (pass B; external_body, no ensures: claims nothing): formatting (writes the text without ANSI codes).
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for part in self.iter_text() {
            part.fmt(f)?;
        }

        Ok(())
    }
}

} // verus!

/// Spec sanity checks for `StyledStr` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples() {
        let hello: &'static str = "hello";
        let world: &'static str = " world";
        let mut s = StyledStr::new();
        assert(s@ == Seq::<char>::empty());
        s.push_str(hello);
        assert(s@ == hello@);
        let t = StyledStr::from(world);
        s.push_styled(&t);
        assert(s@ == hello@ + world@);
        let u = StyledStr::from(&hello);
        assert(u@ == hello@);
    }

    fn client_must_fail() {
        let hello: &'static str = "hello";
        let mut s = StyledStr::from(hello);
        s.push_str(hello);
        assert(s@ == hello@);  // must fail: pushing appends, so `s@ == hello@ + hello@`
    }

    } // verus!
}

#[cfg(test)]
#[cfg(feature = "wrap_help")]
mod wrap_tests {
    use super::*;

    use snapbox::assert_data_eq;
    use snapbox::str;

    #[test]
    #[cfg(feature = "wrap_help")]
    fn wrap_unstyled() {
        let style = anstyle::Style::new();
        let input = format!(
            "{style}12345{style:#} {style}12345{style:#} {style}12345{style:#} {style}12345{style:#}"
        );
        let mut actual = StyledStr::new();
        actual.push_string(input);
        actual.wrap(20);
        assert_data_eq!(
            actual.ansi().to_string(),
            str![[r#"
12345 12345 12345
12345
"#]]
        );
    }

    #[test]
    #[cfg(feature = "wrap_help")]
    fn wrap_styled() {
        let style = anstyle::Style::new().bold();
        let input = format!(
            "{style}12345{style:#} {style}12345{style:#} {style}12345{style:#} {style}12345{style:#}"
        );
        let mut actual = StyledStr::new();
        actual.push_string(input);
        actual.wrap(20);
        assert_data_eq!(
            actual.ansi().to_string(),
            str![[r#"
[1m12345[0m [1m12345[0m [1m12345[0m [1m
12345[0m
"#]]
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_cow_borrowed() {
        let cow = Cow::Borrowed("hello");
        let styled = StyledStr::from(cow);
        assert_eq!(styled, StyledStr::from("hello"));
    }

    #[test]
    fn from_cow_owned() {
        let cow = Cow::Owned("world".to_owned());
        let styled = StyledStr::from(cow);
        assert_eq!(styled, StyledStr::from("world"));
    }
}
