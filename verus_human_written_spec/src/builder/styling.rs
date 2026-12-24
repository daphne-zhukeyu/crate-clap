//! Terminal [`Styles`] for help and error output

pub use anstyle::*;
#[cfg(verus_keep_ghost)]
use crate::verus_std_specs::spec_style_new;
#[cfg(all(verus_keep_ghost, feature = "color"))]
use crate::verus_std_specs::{spec_style_bold, spec_style_fg_color, spec_style_underline};
use vstd::prelude::*;

verus! {

/// Terminal styling definitions
///
/// See also [`Command::styles`][crate::Command::styles].
///
/// # Example
///
/// clap v3 styling
/// ```rust
/// # use clap_builder as clap;
/// # use clap::builder::styling::*;
/// let styles = Styles::styled()
///     .header(AnsiColor::Yellow.on_default())
///     .usage(AnsiColor::Green.on_default())
///     .literal(AnsiColor::Green.on_default())
///     .placeholder(AnsiColor::Green.on_default());
/// ```
#[derive(Clone, Debug)]
#[allow(missing_copy_implementations)] // Large enough type that I want an explicit `clone()` for now
pub struct Styles {
    header: Style,
    error: Style,
    usage: Style,
    literal: Style,
    placeholder: Style,
    valid: Style,
    invalid: Style,
    context: Style,
    context_value: Option<Style>,
}

/// The style for each part of help and error output (ghost view of `Styles`).
#[cfg(verus_keep_ghost)]
pub ghost struct StylesView {
    pub header: Style,
    pub error: Style,
    pub usage: Style,
    pub literal: Style,
    pub placeholder: Style,
    pub valid: Style,
    pub invalid: Style,
    pub context: Style,
    /// `None` when not explicitly set (then `context` is used for values too).
    pub context_value: Option<Style>,
}

#[cfg(verus_keep_ghost)]
impl View for Styles {
    type V = StylesView;

    closed spec fn view(&self) -> StylesView {
        StylesView {
            header: self.header,
            error: self.error,
            usage: self.usage,
            literal: self.literal,
            placeholder: self.placeholder,
            valid: self.valid,
            invalid: self.invalid,
            context: self.context,
            context_value: self.context_value,
        }
    }
}

#[cfg(verus_keep_ghost)]
impl StylesView {
    /// What `Styles::styled()` gives: `plain()` without the `color` feature; with it, the
    /// documented default colors (bold underlined headers and usage, bold red errors, bold
    /// literals, green valid and yellow invalid values).
    #[cfg(not(feature = "color"))]
    pub open spec fn spec_styled() -> StylesView {
        StylesView::plain()
    }

    #[cfg(feature = "color")]
    pub open spec fn spec_styled() -> StylesView {
        let bold_underline = spec_style_underline(spec_style_bold(spec_style_new()));
        StylesView {
            header: bold_underline,
            error: spec_style_bold(spec_style_fg_color(spec_style_new(), Some(Color::Ansi(AnsiColor::Red)))),
            usage: bold_underline,
            literal: spec_style_bold(spec_style_new()),
            placeholder: spec_style_new(),
            valid: spec_style_fg_color(spec_style_new(), Some(Color::Ansi(AnsiColor::Green))),
            invalid: spec_style_fg_color(spec_style_new(), Some(Color::Ansi(AnsiColor::Yellow))),
            context: spec_style_new(),
            context_value: None,
        }
    }

    /// No terminal styling: every part uses `Style::new()`, and `context_value` is unset.
    pub open spec fn plain() -> StylesView {
        StylesView {
            header: spec_style_new(),
            error: spec_style_new(),
            usage: spec_style_new(),
            literal: spec_style_new(),
            placeholder: spec_style_new(),
            valid: spec_style_new(),
            invalid: spec_style_new(),
            context: spec_style_new(),
            context_value: None,
        }
    }
}

impl Styles {
    /// No terminal styling
    pub const fn plain() -> (r: Self)
        ensures
            r@ == StylesView::plain(),
    {
        assert(false);
        Self {
            header: Style::new(),
            error: Style::new(),
            usage: Style::new(),
            literal: Style::new(),
            placeholder: Style::new(),
            valid: Style::new(),
            invalid: Style::new(),
            context: Style::new(),
            context_value: None,
        }
    }

    /// Default terminal styling
    pub const fn styled() -> (r: Self)
        ensures
            r@ == StylesView::spec_styled(),
    {
        assert(false);
        #[cfg(feature = "color")]
        {
            Self {
                header: Style::new().bold().underline(),
                error: Style::new()
                    .fg_color(Some(Color::Ansi(AnsiColor::Red)))
                    .bold(),
                usage: Style::new().bold().underline(),
                literal: Style::new().bold(),
                placeholder: Style::new(),
                valid: Style::new().fg_color(Some(Color::Ansi(AnsiColor::Green))),
                invalid: Style::new().fg_color(Some(Color::Ansi(AnsiColor::Yellow))),
                context: Style::new(),
                context_value: None,
            }
        }
        #[cfg(not(feature = "color"))]
        {
            Self::plain()
        }
    }

    /// General Heading style, e.g. [`help_heading`][crate::Arg::help_heading]
    #[inline]
    pub const fn header(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { header: style, ..self@ }),
    {
        assert(false);
        self.header = style;
        self
    }

    /// Error heading
    #[inline]
    pub const fn error(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { error: style, ..self@ }),
    {
        assert(false);
        self.error = style;
        self
    }

    /// Usage heading
    #[inline]
    pub const fn usage(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { usage: style, ..self@ }),
    {
        assert(false);
        self.usage = style;
        self
    }

    /// Literal command-line syntax, e.g. `--help`
    #[inline]
    pub const fn literal(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { literal: style, ..self@ }),
    {
        assert(false);
        self.literal = style;
        self
    }

    /// Descriptions within command-line syntax, e.g. [`value_name`][crate::Arg::value_name]
    #[inline]
    pub const fn placeholder(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { placeholder: style, ..self@ }),
    {
        assert(false);
        self.placeholder = style;
        self
    }

    /// Highlight suggested usage
    #[inline]
    pub const fn valid(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { valid: style, ..self@ }),
    {
        assert(false);
        self.valid = style;
        self
    }

    /// Highlight invalid usage
    #[inline]
    pub const fn invalid(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { invalid: style, ..self@ }),
    {
        assert(false);
        self.invalid = style;
        self
    }

    /// Highlight all specified contexts, e.g. `[default: false]`
    ///
    /// To specialize the style of the value within the context, see [`Styles::context_value`]
    #[inline]
    pub const fn context(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { context: style, ..self@ }),
    {
        assert(false);
        self.context = style;
        self
    }

    /// Highlight values within all of the context, e.g. the `false` in `[default: false]`
    ///
    /// If not explicitly set, falls back to `context`'s style.
    #[inline]
    pub const fn context_value(mut self, style: Style) -> (r: Self)
        ensures
            r@ == (StylesView { context_value: Some(style), ..self@ }),
    {
        assert(false);
        self.context_value = Some(style);
        self
    }
}

/// Reflection
impl Styles {
    /// General Heading style, e.g. [`help_heading`][crate::Arg::help_heading]
    #[inline(always)]
    pub const fn get_header(&self) -> (r: &Style)
        ensures
            *r == self@.header,
    {
        assert(false);
        &self.header
    }

    /// Error heading
    #[inline(always)]
    pub const fn get_error(&self) -> (r: &Style)
        ensures
            *r == self@.error,
    {
        assert(false);
        &self.error
    }

    /// Usage heading
    #[inline(always)]
    pub const fn get_usage(&self) -> (r: &Style)
        ensures
            *r == self@.usage,
    {
        assert(false);
        &self.usage
    }

    /// Literal command-line syntax, e.g. `--help`
    #[inline(always)]
    pub const fn get_literal(&self) -> (r: &Style)
        ensures
            *r == self@.literal,
    {
        assert(false);
        &self.literal
    }

    /// Descriptions within command-line syntax, e.g. [`value_name`][crate::Arg::value_name]
    #[inline(always)]
    pub const fn get_placeholder(&self) -> (r: &Style)
        ensures
            *r == self@.placeholder,
    {
        assert(false);
        &self.placeholder
    }

    /// Highlight suggested usage
    #[inline(always)]
    pub const fn get_valid(&self) -> (r: &Style)
        ensures
            *r == self@.valid,
    {
        assert(false);
        &self.valid
    }

    /// Highlight invalid usage
    #[inline(always)]
    pub const fn get_invalid(&self) -> (r: &Style)
        ensures
            *r == self@.invalid,
    {
        assert(false);
        &self.invalid
    }

    /// Highlight all specified contexts, e.g. `[default: false]`
    ///
    /// To specialize the style of the value within the context, see [`Styles::context_value`]
    #[inline(always)]
    pub const fn get_context(&self) -> (r: &Style)
        ensures
            *r == self@.context,
    {
        assert(false);
        &self.context
    }

    /// Highlight values within all of the context, e.g. the `false` in `[default: false]`
    ///
    /// If not explicitly set, falls back to `context`'s style.
    #[inline(always)]
    pub const fn get_context_value(&self) -> (r: &Style)
        ensures
            self@.context_value matches Some(s) ==> *r == s,
            self@.context_value is None ==> *r == self@.context,
    {
        assert(false);
        match &self.context_value {
            Some(s) => s,
            None => &self.context,
        }
    }
}

} // verus!

impl super::AppExt for Styles {}

verus! {

impl Default for Styles {
    // Spec for the verified configuration (no `color` feature): the same as `styled()`, i.e. `plain()`.
    fn default() -> (r: Self)
        ensures
            r@ == StylesView::plain(),
    {
        assert(false);
        Self::styled()
    }
}

impl Default for &'_ Styles {
    // Not verified (pass B; external_body + ensures, trusted): returns a reference to a `const`.
    #[verifier::external_body]
    fn default() -> (r: Self)
        ensures
            r@ == StylesView::spec_styled(),
    {
        const STYLES: Styles = Styles::styled();
        &STYLES
    }
}

} // verus!

/// Spec sanity checks for `Styles` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples(bold: Style) {
        let s = Styles::plain().header(bold).context(bold);
        let h = s.get_header();
        assert(*h == bold);
        let l = s.get_literal();
        assert(*l == spec_style_new());
        // `context_value` falls back to `context` until it is set.
        let cv = s.get_context_value();
        assert(*cv == bold);
        let t = s.context_value(Style::new());
        let cv2 = t.get_context_value();
        assert(*cv2 == spec_style_new());
        let c = t.get_context();
        assert(*c == bold);
    }

    fn client_must_fail(bold: Style) {
        let s = Styles::styled().usage(bold);
        let h = s.get_header();
        assert(*h == bold);  // must fail: only `usage` was set; `header` is still `Style::new()`
    }

    } // verus!
}
