//! Terminal [`Styles`] for help and error output

pub use anstyle::*;
#[allow(unused_imports)]
use vstd::prelude::*;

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
#[verus_verify]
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

verus! {

/// Spec (Verus only): the styles of a [`Styles`], one entry per field.
#[cfg(verus_keep_ghost)]
pub ghost struct StylesView {
    /// Style of headings (set by `Styles::header`).
    pub header: Style,
    /// Style of the `error:` label (set by `Styles::error`).
    pub error: Style,
    /// Style of the `Usage:` label (set by `Styles::usage`).
    pub usage: Style,
    /// Style of literal text (set by `Styles::literal`).
    pub literal: Style,
    /// Style of placeholders such as `<VALUE>` (set by `Styles::placeholder`).
    pub placeholder: Style,
    /// Style of suggested valid values (set by `Styles::valid`).
    pub valid: Style,
    /// Style of invalid values (set by `Styles::invalid`).
    pub invalid: Style,
    /// Style of error context labels (set by `Styles::context`).
    pub context: Style,
    /// Style of error context values, if set apart from `context` (set by
    /// `Styles::context_value`).
    pub context_value: Option<Style>,
}

impl Styles {
    /// Spec: the view of these `Styles` (`styles@`).
    pub closed spec fn spec_view(&self) -> StylesView {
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

    /// Spec: the default terminal styling (`Styles::styled()`): bold underlined headings and
    /// usage, a bold red error label, bold literals, green valid and yellow invalid values.
    #[cfg(feature = "color")]
    pub open spec fn spec_styled() -> StylesView {
        let plain = Self::spec_style_new();
        let heading = Self::spec_style_underline(Self::spec_style_bold(plain));
        StylesView {
            header: heading,
            error: Self::spec_style_bold(
                Self::spec_style_fg_color(plain, Some(Color::Ansi(AnsiColor::Red))),
            ),
            usage: heading,
            literal: Self::spec_style_bold(plain),
            placeholder: plain,
            valid: Self::spec_style_fg_color(plain, Some(Color::Ansi(AnsiColor::Green))),
            invalid: Self::spec_style_fg_color(plain, Some(Color::Ansi(AnsiColor::Yellow))),
            context: plain,
            context_value: None,
        }
    }

    /// Spec: without the `color` feature there is no default styling.
    #[cfg(not(feature = "color"))]
    pub open spec fn spec_styled() -> StylesView {
        Self::spec_plain()
    }

    /// Spec: no terminal styling (`Styles::plain()`).
    pub open spec fn spec_plain() -> StylesView {
        let plain = Self::spec_style_new();
        StylesView {
            header: plain,
            error: plain,
            usage: plain,
            literal: plain,
            placeholder: plain,
            valid: plain,
            invalid: plain,
            context: plain,
            context_value: None,
        }
    }
}

} // verus!

#[verus_verify]
impl Styles {
    /// No terminal styling
    #[verus_spec(ret =>
        ensures
            ret@ == (StylesView {
                header: Styles::spec_style_new(),
                error: Styles::spec_style_new(),
                usage: Styles::spec_style_new(),
                literal: Styles::spec_style_new(),
                placeholder: Styles::spec_style_new(),
                valid: Styles::spec_style_new(),
                invalid: Styles::spec_style_new(),
                context: Styles::spec_style_new(),
                context_value: None,
            }),
    )]
    pub const fn plain() -> Self {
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
    #[verus_spec(ret => ensures ret@ == Styles::spec_styled())]
    pub const fn styled() -> Self {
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
}

#[verus_verify]
impl Styles {
    /// General Heading style, e.g. [`help_heading`][crate::Arg::help_heading]
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { header: style, ..self@ }))]
    pub const fn header(mut self, style: Style) -> Self {
        self.header = style;
        self
    }

    /// Error heading
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { error: style, ..self@ }))]
    pub const fn error(mut self, style: Style) -> Self {
        self.error = style;
        self
    }

    /// Usage heading
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { usage: style, ..self@ }))]
    pub const fn usage(mut self, style: Style) -> Self {
        self.usage = style;
        self
    }

    /// Literal command-line syntax, e.g. `--help`
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { literal: style, ..self@ }))]
    pub const fn literal(mut self, style: Style) -> Self {
        self.literal = style;
        self
    }

    /// Descriptions within command-line syntax, e.g. [`value_name`][crate::Arg::value_name]
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { placeholder: style, ..self@ }))]
    pub const fn placeholder(mut self, style: Style) -> Self {
        self.placeholder = style;
        self
    }

    /// Highlight suggested usage
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { valid: style, ..self@ }))]
    pub const fn valid(mut self, style: Style) -> Self {
        self.valid = style;
        self
    }

    /// Highlight invalid usage
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { invalid: style, ..self@ }))]
    pub const fn invalid(mut self, style: Style) -> Self {
        self.invalid = style;
        self
    }

    /// Highlight all specified contexts, e.g. `[default: false]`
    ///
    /// To specialize the style of the value within the context, see [`Styles::context_value`]
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { context: style, ..self@ }))]
    pub const fn context(mut self, style: Style) -> Self {
        self.context = style;
        self
    }

    /// Highlight values within all of the context, e.g. the `false` in `[default: false]`
    ///
    /// If not explicitly set, falls back to `context`'s style.
    #[inline]
    #[verus_spec(ret => ensures ret@ == (StylesView { context_value: Some(style), ..self@ }))]
    pub const fn context_value(mut self, style: Style) -> Self {
        self.context_value = Some(style);
        self
    }
}

/// Reflection
#[verus_verify]
impl Styles {
    /// General Heading style, e.g. [`help_heading`][crate::Arg::help_heading]
    #[inline(always)]
    #[verus_spec(ret => ensures *ret == self@.header)]
    pub const fn get_header(&self) -> &Style {
        &self.header
    }

    /// Error heading
    #[inline(always)]
    #[verus_spec(ret => ensures *ret == self@.error)]
    pub const fn get_error(&self) -> &Style {
        &self.error
    }

    /// Usage heading
    #[inline(always)]
    #[verus_spec(ret => ensures *ret == self@.usage)]
    pub const fn get_usage(&self) -> &Style {
        &self.usage
    }

    /// Literal command-line syntax, e.g. `--help`
    #[inline(always)]
    #[verus_spec(ret => ensures *ret == self@.literal)]
    pub const fn get_literal(&self) -> &Style {
        &self.literal
    }

    /// Descriptions within command-line syntax, e.g. [`value_name`][crate::Arg::value_name]
    #[inline(always)]
    #[verus_spec(ret => ensures *ret == self@.placeholder)]
    pub const fn get_placeholder(&self) -> &Style {
        &self.placeholder
    }

    /// Highlight suggested usage
    #[inline(always)]
    #[verus_spec(ret => ensures *ret == self@.valid)]
    pub const fn get_valid(&self) -> &Style {
        &self.valid
    }

    /// Highlight invalid usage
    #[inline(always)]
    #[verus_spec(ret => ensures *ret == self@.invalid)]
    pub const fn get_invalid(&self) -> &Style {
        &self.invalid
    }

    /// Highlight all specified contexts, e.g. `[default: false]`
    ///
    /// To specialize the style of the value within the context, see [`Styles::context_value`]
    #[inline(always)]
    #[verus_spec(ret => ensures *ret == self@.context)]
    pub const fn get_context(&self) -> &Style {
        &self.context
    }

    /// Highlight values within all of the context, e.g. the `false` in `[default: false]`
    ///
    /// If not explicitly set, falls back to `context`'s style.
    #[inline(always)]
    #[verus_spec(ret =>
        ensures
            *ret == match self@.context_value {
                Some(s) => s,
                None => self@.context,
            },
    )]
    pub const fn get_context_value(&self) -> &Style {
        match &self.context_value {
            Some(s) => s,
            None => &self.context,
        }
    }
}

impl super::AppExt for Styles {}

#[verus_verify]
impl Default for Styles {
    #[verus_spec(ret => ensures ret@ == Styles::spec_styled())]
    fn default() -> Self {
        Self::styled()
    }
}

#[verus_verify]
impl Default for &'_ Styles {
    #[verus_spec(ret => ensures ret@ == Styles::spec_styled())]
    fn default() -> Self {
        #[verus_spec(ensures STYLES@ == Styles::spec_styled())]
        const STYLES: Styles = Styles::styled();
        &STYLES
    }
}

// Specifications of traits implemented above: these impls exist only for Verus, so the module is
// excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;

    verus! {

    impl View for Styles {
        type V = StylesView;

        open spec fn view(&self) -> StylesView {
            self.spec_view()
        }
    }

    } // verus!
}
