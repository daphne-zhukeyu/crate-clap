#[cfg(feature = "help")]
use std::borrow::Cow;

#[cfg(verus_keep_ghost)]
use vstd::std_specs::char::is_white_space;
use vstd::prelude::*;

verus! {

pub(crate) struct Escape<'s>(pub(crate) &'s str);

impl<'s> Escape<'s> {
    // Trusted body: `str::contains` with a `char` predicate has no spec.
    #[verifier::external_body]
    pub(crate) fn needs_escaping(&self) -> (r: bool)
        ensures
            // empty, or contains a (Unicode) whitespace character
            r == (self.0@.len() == 0 || exists|i: int|
                0 <= i < self.0@.len() && #[trigger] is_white_space(self.0@[i])),
    {
        self.0.is_empty() || self.0.contains(char::is_whitespace)
    }

    #[cfg(feature = "help")]
    // Not verified (pass B; external_body, no ensures: claims nothing): `format!` (quoting with
    // `{:?}`) has no spec. Returns the string quoted when `needs_escaping`, else borrowed.
    #[verifier::external_body]
    pub(crate) fn to_cow(&self) -> Cow<'s, str> {
        if self.needs_escaping() {
            Cow::Owned(format!("{:?}", self.0))
        } else {
            Cow::Borrowed(self.0)
        }
    }
}

} // verus!

verus! {

impl std::fmt::Display for Escape<'_> {
    // Not verified (pass B; external_body, no ensures: claims nothing): formatting (the string, quoted with `{:?}` when `needs_escaping`).
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.needs_escaping() {
            std::fmt::Debug::fmt(self.0, f)
        } else {
            self.0.fmt(f)
        }
    }
}

} // verus!
