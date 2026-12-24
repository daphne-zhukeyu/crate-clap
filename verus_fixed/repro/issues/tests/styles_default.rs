//! `Styles::default()` with the `color` feature (a default feature) is not `Styles::plain()`.
//! Evidence for the note on `Styles: Default` in `claude_human_spec_comparison/spec_proofs.rs`: the
//! human spec claims `plain()` for every configuration.
use clap_builder::builder::Styles;

#[test]
fn default_is_styled_not_plain() {
    let (default, plain, styled) = (Styles::default(), Styles::plain(), Styles::styled());
    assert_eq!(default.get_header(), styled.get_header());
    assert_eq!(default.get_error(), styled.get_error());
    // This crate builds clap with its default features, `color` among them.
    assert_ne!(default.get_header(), plain.get_header());
    assert_ne!(default.get_error(), plain.get_error());
}
