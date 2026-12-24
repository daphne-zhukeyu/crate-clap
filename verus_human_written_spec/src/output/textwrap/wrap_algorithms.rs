use super::core::display_width;
use vstd::prelude::*;

verus! {

#[derive(Debug)]
pub(crate) struct LineWrapper<'w> {
    hard_width: usize,
    line_width: usize,
    indentation: Option<&'w str>,
}

/// Spec view of `LineWrapper`: the width limit, the width used on the current line, and
/// whether the current line's indentation has been taken from its first word.
#[cfg(verus_keep_ghost)]
pub(crate) ghost struct LineWrapperView {
    pub hard_width: usize,
    pub line_width: usize,
    pub has_indentation: bool,
}

#[cfg(verus_keep_ghost)]
impl<'w> View for LineWrapper<'w> {
    type V = LineWrapperView;

    closed spec fn view(&self) -> LineWrapperView {
        LineWrapperView {
            hard_width: self.hard_width,
            line_width: self.line_width,
            has_indentation: self.indentation is Some,
        }
    }
}

impl<'w> LineWrapper<'w> {
    pub(crate) fn new(hard_width: usize) -> (r: Self)
        ensures
            // nothing written on the current line yet
            r@.hard_width == hard_width,
            r@.line_width == 0,
            !r@.has_indentation,
    {
        assert(false);
        Self {
            hard_width,
            line_width: 0,
            indentation: None,
        }
    }

    pub(crate) fn reset(&mut self)
        ensures
            // starts a new line; the width limit is kept
            final(self)@.hard_width == old(self)@.hard_width,
            final(self)@.line_width == 0,
            !final(self)@.has_indentation,
    {
        assert(false);
        self.line_width = 0;
        self.indentation = None;
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): greedy line wrapping over words (`display_width`, `trim`, slices).
    #[verifier::external_body]
    pub(crate) fn wrap(&mut self, mut words: Vec<&'w str>) -> Vec<&'w str> {
        let mut first_word = false;
        if self.indentation.is_none() {
            first_word = true;
            if let Some(word) = words.first() {
                if word.trim().is_empty() {
                    self.indentation = Some(*word);
                } else {
                    self.indentation = Some("");
                }
            }
        }

        let mut i = 0;
        while i < words.len() {
            let word = &words[i];
            let trimmed = word.trim_end();
            let word_width = display_width(trimmed);
            let trimmed_delta = word.len() - trimmed.len();
            if first_word && 0 < word_width {
                // Never try to wrap the first word
                first_word = false;
            } else if self.hard_width < self.line_width + word_width {
                if 0 < i {
                    let prev = i - 1;
                    let trimmed = words[prev].trim_end();
                    words[prev] = trimmed;
                }

                self.line_width = 0;
                words.insert(i, "\n");
                i += 1;
                if let Some(indentation) = self.indentation {
                    words.insert(i, indentation);
                    self.line_width += indentation.len();
                    i += 1;
                }
            }
            self.line_width += word_width + trimmed_delta;

            i += 1;
        }
        words
    }
}

} // verus!
