#![cfg_attr(not(feature = "usage"), allow(dead_code))]
use std::borrow::Cow;
use vstd::prelude::*;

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
#[verus_verify]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StyledStr(String);

// Written out instead of `#[derive(Default)]` (the same code), which Verus ignores.
#[verus_verify]
impl Default for StyledStr {
    #[verus_spec(ret => ensures ret@ == Seq::<char>::empty())]
    fn default() -> Self {
        Self(Default::default())
    }
}

verus! {

// Specification of `StyledStr`: its view (`@`, defined in `spec_impls` below as `spec_text()`) is
// the characters of the buffer, ANSI escape codes included. The field is private, so the accessor
// is `closed`.
impl StyledStr {
    /// Spec: the characters of the buffer.
    pub closed spec fn spec_text(&self) -> Seq<char> {
        self.0@
    }

    /// Spec: `s` without its first line (with its newline), if that is only whitespace.
    pub open spec fn spec_trim_start_lines(s: Seq<char>) -> Seq<char> {
        if s.contains('\n') {
            let line = s.take(s.index_of_first('\n')->0 + 1);
            if forall|i: int| 0 <= i < line.len() ==> vstd::std_specs::char::is_white_space(#[trigger] line[i]) {
                s.skip(line.len() as int)
            } else {
                s
            }
        } else {
            s
        }
    }

    /// The end of the encoding of `a` is a character boundary in that of `a + b`.
    proof fn lemma_boundary(a: Seq<char>, b: Seq<char>)
        ensures
            vstd::utf8::is_char_boundary(vstd::utf8::encode_utf8(a + b), vstd::utf8::encode_utf8(a).len() as int),
        decreases a.len(),
    {
        broadcast use vstd::utf8::encode_utf8_valid_utf8;

        if a.len() > 0 {
            let s = a + b;
            vstd::utf8::encode_utf8_first_scalar(s);
            assert(s.drop_first() =~= a.drop_first() + b);
            assert(vstd::utf8::pop_first_scalar(vstd::utf8::encode_utf8(s)) =~= vstd::utf8::encode_utf8(s.drop_first()));
            Self::lemma_boundary(a.drop_first(), b);
        }
    }

    /// The first newline, at byte `pos`, takes one byte, and its end is a character boundary.
    proof fn lemma_newline(s: Seq<char>, pos: int)
        requires
            Self::spec_newline_at(s, pos),
        ensures
            s.contains('\n'),
            0 <= s.index_of_first('\n')->0 < s.len(),
            pos == vstd::utf8::encode_utf8(s.take(s.index_of_first('\n')->0)).len(),
            pos + 1 == vstd::utf8::encode_utf8(s.take(s.index_of_first('\n')->0 + 1)).len(),
            pos + 1 <= vstd::utf8::encode_utf8(s).len(),
            vstd::utf8::is_char_boundary(vstd::utf8::encode_utf8(s), pos + 1),
    {
        let i = choose|i: int| {
            &&& 0 <= i < s.len()
            &&& #[trigger] s[i] == '\n'
            &&& forall|j: int| 0 <= j < i ==> #[trigger] s[j] != '\n'
            &&& pos == vstd::utf8::encode_utf8(s.take(i)).len()
        };
        s.index_of_first_ensures('\n');
        assert(s.index_of_first('\n') == Some(i));
        assert(s.take(i + 1) =~= s.take(i).push('\n'));
        vstd::utf8::encode_utf8_push(s.take(i), '\n');
        assert(vstd::utf8::encode_scalar('\n' as u32).len() == 1);
        assert(s =~= s.take(i + 1) + s.skip(i + 1));
        vstd::utf8::encode_utf8_concat(s.take(i + 1), s.skip(i + 1));
        Self::lemma_boundary(s.take(i + 1), s.skip(i + 1));
    }

    /// Spec: `pos` is the byte index of the first newline.
    pub open spec fn spec_newline_at(s: Seq<char>, pos: int) -> bool {
        exists|i: int| {
            &&& 0 <= i < s.len()
            &&& #[trigger] s[i] == '\n'
            &&& forall|j: int| 0 <= j < i ==> #[trigger] s[j] != '\n'
            &&& pos == vstd::utf8::encode_utf8(s.take(i)).len()
        }
    }

    /// Splitting after the first newline splits off the first line.
    proof fn lemma_split(s: Seq<char>, pos: int, leading: Seq<char>, help: Seq<char>)
        requires
            Self::spec_newline_at(s, pos),
            vstd::utf8::encode_utf8(leading) =~= vstd::utf8::encode_utf8(s).subrange(0, pos + 1),
            vstd::utf8::encode_utf8(help) =~= vstd::utf8::encode_utf8(s).subrange(
                pos + 1,
                vstd::utf8::encode_utf8(s).len() as int,
            ),
        ensures
            leading == s.take(s.index_of_first('\n')->0 + 1),
            help == s.skip(s.index_of_first('\n')->0 + 1),
    {
        Self::lemma_newline(s, pos);
        s.index_of_first_ensures('\n');
        let n = s.index_of_first('\n')->0 + 1;
        assert(s =~= s.take(n) + s.skip(n));
        vstd::utf8::encode_utf8_concat(s.take(n), s.skip(n));
        assert(vstd::utf8::encode_utf8(leading) =~= vstd::utf8::encode_utf8(s.take(n)));
        assert(vstd::utf8::encode_utf8(help) =~= vstd::utf8::encode_utf8(s.skip(n)));
        vstd::utf8::encode_utf8_decode_utf8(leading);
        vstd::utf8::encode_utf8_decode_utf8(s.take(n));
        vstd::utf8::encode_utf8_decode_utf8(help);
        vstd::utf8::encode_utf8_decode_utf8(s.skip(n));
    }

    /// Cloning gives an equal `StyledStr`.
    pub broadcast proof fn lemma_clone(a: &StyledStr, r: StyledStr)
        requires
            #[trigger] call_ensures(<StyledStr as Clone>::clone, (a,), r),
        ensures
            r == *a,
    {
    }
}

} // verus!

#[verus_verify]
impl StyledStr {
    /// Create an empty buffer
    #[verus_spec(ret => ensures ret@ == Seq::<char>::empty())]
    pub const fn new() -> Self {
        Self(String::new())
    }

    /// Display using [ANSI Escape Code](https://en.wikipedia.org/wiki/ANSI_escape_code) styling
    #[cfg(feature = "color")]
    pub fn ansi(&self) -> impl std::fmt::Display + '_ {
        self.0.as_str()
    }

    /// May allow the compiler to consolidate the `Drop`s for `msg`, reducing code size compared to
    /// `styled.push_str(&msg)`
    #[verus_spec(ensures final(self)@ == old(self)@ + msg@)]
    pub(crate) fn push_string(&mut self, msg: String) {
        self.0.push_str(&msg);
    }

    /// Appends a given string slice onto the end of this `StyledStr`.
    #[verus_spec(ensures final(self)@ == old(self)@ + msg@)]
    pub fn push_str(&mut self, msg: &str) {
        self.0.push_str(msg);
    }
}

#[verus_verify]
impl StyledStr {
    #[verus_spec(ensures final(self)@ == crate::trusted::spec_trim_end(old(self)@))]
    pub(crate) fn trim_end(&mut self) {
        self.0 = self.0.trim_end().to_owned();
    }
}

#[verus_verify]
impl StyledStr {
    #[verus_spec(ensures final(self)@ == Self::spec_trim_start_lines(old(self)@))]
    pub(crate) fn trim_start_lines(&mut self) {
        proof! {
            broadcast use crate::trusted::axiom_pattern_char;
        }
        let found = self.0.find('\n');
        proof! {
            if found is None {
                assert(!self@.contains('\n'));
            }
        }
        if let Some(pos) = found {
            proof! {
                Self::lemma_newline(self@, pos as int);
            }
            let (leading, help) = self.0.split_at(pos + 1);
            proof! {
                Self::lemma_split(self@, pos as int, leading@, help@);
                crate::trusted::lemma_trim_empty(leading@);
            }
            if leading.trim().is_empty() {
                self.0 = help.to_owned();
            }
        }
    }

    #[cfg(feature = "help")]
    #[verus_spec(ensures final(self)@ == crate::trusted::spec_replace(old(self)@, "{n}"@, "\n"@))]
    pub(crate) fn replace_newline_var(&mut self) {
        proof! {
            broadcast use crate::trusted::axiom_pattern_str;
            reveal_strlit("{n}");
        }
        self.0 = self.0.replace("{n}", "\n");
    }

    #[cfg(feature = "help")]
    #[verus_spec(
        ensures
            // `initial` in front, `trailing` after every newline (also those of `initial`)
            final(self)@ == crate::trusted::spec_replace(initial@ + old(self)@, "\n"@, "\n"@ + trailing@),
    )]
    pub(crate) fn indent(&mut self, initial: &str, trailing: &str) {
        self.0.insert_str(0, initial);

        let mut line_sep = "\n".to_owned();
        line_sep.push_str(trailing);
        proof! {
            broadcast use crate::trusted::axiom_pattern_char;
            reveal_strlit("\n");
            assert("\n"@ =~= seq!['\n']);
        }
        self.0 = self.0.replace('\n', &line_sep);
    }

    #[cfg(all(not(feature = "wrap_help"), feature = "help"))]
    #[verus_spec(ensures *final(self) == *old(self))]
    pub(crate) fn wrap(&mut self, _hard_width: usize) {}

    #[cfg(feature = "help")]
    #[verus_spec(ret => ensures ret == (self@.len() == 0))]
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[cfg(feature = "help")]
    #[verus_spec(ret => ensures ret@ == self@)]
    pub(crate) fn as_styled_str(&self) -> &str {
        &self.0
    }
}

// Not verified (see VERIFICATION.md): `iter_text` returns an iterator of the external crate
// `anstream`, and the other two loop over it (`wrap` also compares addresses).
impl StyledStr {
    #[cfg(feature = "wrap_help")]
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
    pub(crate) fn display_width(&self) -> usize {
        let mut width = 0;
        for c in self.iter_text() {
            width += crate::output::display_width(c);
        }
        width
    }

    #[cfg(feature = "color")]
    pub(crate) fn iter_text(&self) -> impl Iterator<Item = &str> {
        anstream::adapter::strip_str(&self.0)
    }

    #[cfg(not(feature = "color"))]
    pub(crate) fn iter_text(&self) -> impl Iterator<Item = &str> {
        [self.0.as_str()].into_iter()
    }
}

#[verus_verify]
impl StyledStr {
    #[verus_spec(ensures final(self)@ == old(self)@ + other@)]
    pub(crate) fn push_styled(&mut self, other: &Self) {
        self.0.push_str(&other.0);
    }
}

// Not verified: writes to a `dyn std::io::Write`.
impl StyledStr {
    pub(crate) fn write_to(&self, buffer: &mut dyn std::io::Write) -> std::io::Result<()> {
        ok!(buffer.write_all(self.0.as_bytes()));

        Ok(())
    }
}

#[verus_verify]
impl Default for &'_ StyledStr {
    #[verus_spec(ret => ensures ret@ == Seq::<char>::empty())]
    fn default() -> Self {
        #[cfg_attr(verus_keep_ghost, verus_spec(ensures DEFAULT@ == Seq::<char>::empty()))]
        static DEFAULT: StyledStr = StyledStr::new();
        &DEFAULT
    }
}

verus! {

// `StyledStr::from(s)` holds exactly the `String` `s`. Here, not in `spec_impls`, because the field
// is private: the body is `closed`, and closed bodies are visible only in this module.
#[cfg(verus_keep_ghost)]
impl vstd::std_specs::convert::FromSpecImpl<String> for StyledStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    closed spec fn from_spec(v: String) -> StyledStr {
        StyledStr(v)
    }
}

} // verus!

#[verus_verify]
impl From<String> for StyledStr {
    #[verus_spec(ret => ensures ret@ == name@)]
    fn from(name: String) -> Self {
        Self(name)
    }
}

#[verus_verify]
impl From<&'_ String> for StyledStr {
    #[verus_spec(ret => ensures ret@ == name@)]
    fn from(name: &'_ String) -> Self {
        let mut styled = Self::new();
        styled.push_str(name);
        styled
    }
}

#[verus_verify]
impl From<&'static str> for StyledStr {
    #[verus_spec(ret => ensures ret@ == name@)]
    fn from(name: &'static str) -> Self {
        let mut styled = Self::new();
        styled.push_str(name);
        styled
    }
}

#[verus_verify]
impl From<&'_ &'static str> for StyledStr {
    #[verus_spec(ret => ensures ret@ == (*name)@)]
    fn from(name: &'_ &'static str) -> Self {
        Self::from(*name)
    }
}

impl From<Cow<'static, str>> for StyledStr {
    fn from(cow: Cow<'static, str>) -> Self {
        match cow {
            Cow::Borrowed(s) => Self::from(s),
            Cow::Owned(s) => Self::from(s),
        }
    }
}

#[verus_verify]
impl std::fmt::Write for StyledStr {
    #[inline]
    #[verus_spec(ret => ensures ret is Ok, final(self)@ == old(self)@ + s@)]
    fn write_str(&mut self, s: &str) -> Result<(), std::fmt::Error> {
        self.0.push_str(s);
        Ok(())
    }

    #[inline]
    #[verus_spec(ret => ensures ret is Ok, final(self)@ == old(self)@.push(c))]
    fn write_char(&mut self, c: char) -> Result<(), std::fmt::Error> {
        self.0.push(c);
        Ok(())
    }
}

/// Color-unaware printing. Never uses coloring.
impl std::fmt::Display for StyledStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for part in self.iter_text() {
            part.fmt(f)?;
        }

        Ok(())
    }
}

// Specifications of traits implemented above: these impls exist only for Verus, so the module is
// excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::cmp::PartialEqSpecImpl;
    use vstd::std_specs::convert::FromSpecImpl;

    verus! {

    impl View for StyledStr {
        type V = Seq<char>;

        open spec fn view(&self) -> Seq<char> {
            self.spec_text()
        }
    }

    // Writing to a buffer only appends to it.
    impl crate::trusted::FmtWriteSpecImpl for StyledStr {
        open spec fn obeys_append_spec() -> bool {
            true
        }

        open spec fn spec_written(&self) -> Seq<char> {
            self@
        }
    }

    // Two buffers are equal when their characters are.
    impl PartialEqSpecImpl for StyledStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &StyledStr) -> bool {
            self@ == other@
        }
    }

    // A `StyledStr` is not determined by its characters in a spec (the `String` inside is not), so
    // the `From` impls below state their result in their own `ensures` (`ret@ == name@`).
    impl FromSpecImpl<&String> for StyledStr {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: &String) -> StyledStr {
            arbitrary()
        }
    }

    impl FromSpecImpl<&'static str> for StyledStr {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: &'static str) -> StyledStr {
            arbitrary()
        }
    }

    impl FromSpecImpl<&&'static str> for StyledStr {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: &&'static str) -> StyledStr {
            arbitrary()
        }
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
