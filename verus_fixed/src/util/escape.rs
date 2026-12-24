#[cfg(feature = "help")]
use std::borrow::Cow;
use vstd::prelude::*;

#[verus_verify]
pub(crate) struct Escape<'s>(pub(crate) &'s str);

#[verus_verify]
impl<'s> Escape<'s> {
    #[verus_spec(ret =>
        ensures
            // empty, or with a (Unicode) whitespace character
            ret == (self.0@.len() == 0 || exists|i: int| 0 <= i < self.0@.len()
                && vstd::std_specs::char::is_white_space(#[trigger] self.0@[i])),
    )]
    pub(crate) fn needs_escaping(&self) -> bool {
        self.0.is_empty() || {
            // (`chars().any(..)` instead of `contains(char::is_whitespace)`: vstd does not specify `Pattern`)
            self.0.chars().any(verus_exec_expr! {
                |c: char| -> (r: bool) ensures r == vstd::std_specs::char::is_white_space(c) { c.is_whitespace() }
            })
        }
    }
}

#[verus_verify]
impl<'s> Escape<'s> {
    // Trusted without promises (only that it returns): Verus does not support `format!`.
    #[cfg(feature = "help")]
    #[verus_verify(external_body)]
    pub(crate) fn to_cow(&self) -> Cow<'s, str> {
        if self.needs_escaping() {
            Cow::Owned(format!("{:?}", self.0))
        } else {
            Cow::Borrowed(self.0)
        }
    }
}

impl std::fmt::Display for Escape<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.needs_escaping() {
            std::fmt::Debug::fmt(self.0, f)
        } else {
            self.0.fmt(f)
        }
    }
}
