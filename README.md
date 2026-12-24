# Verifying clap_builder with Verus

[`clap_builder`](https://github.com/clap-rs/clap/tree/v4.6.10/clap_builder) 4.6.10, the implementation behind the Rust
command-line parser `clap`, with specifications and proofs for [Verus](https://github.com/verus-lang/verus).

The purpose is to find out how well an AI agent (Claude Code) can specify and verify a real crate, and to check its work.
A human wrote a reference specification independently. Claude first verified the crate without it, then
extended its own specification until it gave what the human one asks for. Scripts and a human reviewer check
that the code still does the same, and that the two specifications agree.

Start with [VERIFICATION.md](VERIFICATION.md): what is proved, what is trusted, what is not verified, and why.

## Folders and workflow

| step | what happens | where |
|---|---|---|
| – | the original crate, 4.6.10 | `src/`, `Cargo.toml` |
| 1 | a human writes specifications for the public functions, with placeholder bodies (`assert(false)`, `external_body`) | `verus_human_written_spec/` |
| 2 | Claude writes its own specification and proof | `verus/` |
| 3 | Claude amends them, given the human specification | `verus_fixed/`; every changed contract is in [AMENDMENTS.md](verus_fixed/AMENDMENTS.md) |
| 4 | a script lists every change to executable code and every trust marker; the human reviews each. Functions that Claude calls unverifiable are tried again if there is a workaround | `code_change_detection/` ([report](code_change_detection/changes_report.md), [unverified functions](code_change_detection/UNVERIFIED_PUBLIC.md)) |
| 5 | if a real change of behaviour is found: revert it and fix the proof | not needed: the review approved every change |
| 6 | a script checks whether the human specification and Claude's imply each other | `claude_human_spec_comparison/` ([report](claude_human_spec_comparison/spec_comparison.md)) |
| 7 | the human analyses the gaps | [GAPS.md](GAPS.md) is Claude's analysis for this step, with the decision on each of the 16 cases |
| 8 | if a specification turns out to be wrong: prove the right one | not needed: where the evidence is against the human specification, `verus_fixed/` already states what the code does |
| 9 | Claude summarizes what changed between `verus/` and `verus_fixed/`, from a line-by-line diff | `spec_amendment_diff/` ([summary](spec_amendment_diff/amendment_summary.md)) |

[ISSUES.md](ISSUES.md) lists the problems found in clap itself. [SCRIPT_CHANGES.md](SCRIPT_CHANGES.md) lists the changes to the scripts.

## Versions

| | |
|---|---|
| crate | `clap_builder` 4.6.10, tag `v4.6.10` (commit 54fac10c7b2287eed9eff478105f86dc69aaf0a4) |
| Verus | 0.2026.12.06.d8ac11a |
| vstd | 0.0.0-2026-12-06-0432 |
| Rust | 1.100.1 for Verus, 1.98.1 for normal builds and tests |
| Claude, step 2 | Claude Opus 5.5 in Claude Code; effort *max* for the main part, *medium* for the setup and the last part |
| Claude, steps 3 to 9 | Claude Opus 5.6 in Claude Code; effort *medium* |

## Results

Two configurations were checked: `--no-default-features --features std` ("std") and the default features ("default").

| `verus_fixed/` | std | default |
|---|---|---|
| Verus | 989 verified, 0 errors | 1032 verified, 0 errors |
| public functions | 776 | 795 |
| verified, with a specification | 495 | 502 |
| verified, only for absence of panics and overflow | 73 | 80 |
| trusted | 2 | 2 |
| not verified | 206 | 211 |

For comparison, `verus/` (step 2) has 521 and 533 verified items, and 388 and 398 verified public functions. The Verus counts include
lemmas and internal functions.

**Trusted base** of `verus_fixed/`, by kind. "Trusted base" in VERIFICATION.md gives the reason for each.

| kind | count |
|---|---|
| assumed contracts (`assume_specification`), nearly all for std and `anstyle` | 38 |
| external types: 10 opaque, 4 with their real fields | 14 |
| external traits | 13 |
| axioms | 9 |
| `external_body` functions | 9 |
| assumed external trait impls (`assume_external_impl`) | 8 |

The contracts also use 14 uninterpreted functions, which only name a result. Verus, the Rust compiler and vstd are trusted too.

**Comparison with the human specification**, in functions:

| direction | configuration | proved | needs a precondition | not proved | not compared |
|---|---|---|---|---|---|
| Claude ⇒ human | std | 644 | 33 | 10 | 42 |
| Claude ⇒ human | default | 666 | 39 | 11 | 43 |
| human ⇒ Claude | std | 493 | – | 188 | 48 |
| human ⇒ Claude | default | 475 | – | 235 | 49 |

*Claude ⇒ human* asks whether Claude's contract gives everything the human one asks for. "Needs a precondition" means that it does
once a precondition is added that the human one lacks. Each of these cases, and each one not proved, has an explanation in the report.
*Human ⇒ Claude* fails mostly where Claude's contract promises more, or models a type differently.

**Review of the code changes:** 380 of 380 findings are approved by the human reviewer (127 changed, 30 added and 19 removed
items, 204 trust markers).

**Tests:** the crate's unit tests and doctests pass, and a differential test against the original (191,588 observations per
configuration) finds no difference.

## Limitations

- **Much of the crate is not verified.** Parsing the command line, `Command::build`, help, usage and error rendering, and
  the iterators over matches are outside Verus. "Not verified" in VERIFICATION.md lists every public function, with the reason.
- **Optional features are not verified.** Verus rejects the crate with `env`, `unstable-ext` or `string`, so contracts
  behind them (such as `Arg::env`) are not checked. The other optional features were not tried.
- **Two of the three scripts were modified for this crate**, by Claude, whose work they check. SCRIPT_CHANGES.md says what changed and
  what to look at; the originals are next to them.
- **Some preconditions are left to the caller.** The functions of `ArgMatches` assume a consistent value, which the
  unverified parser builds. Functions that take an iterator say which items they store only if it follows vstd's laws.
- The crates do not build in this layout, because they take settings from clap's workspace. See below.

## How to reproduce

You need git, Python 3.11 or later, Rust 1.98.1, and the Verus release 0.2026.12.06.d8ac11a with the Rust toolchain it asks for
(1.100.1). Put the folder of the Verus release (with `cargo-verus`) on the `PATH`.

Set up a clap checkout around the verified crate, from the top folder of this repository. Keep the names; the test programs refer to them:

```sh
mkdir -p target
git clone --depth 1 --branch v4.6.10 https://github.com/clap-rs/clap target/clap-v4.6.10-orig
cp -r target/clap-v4.6.10-orig target/clap-fixed
rm -r target/clap-fixed/clap_builder
cp -r verus_fixed target/clap-fixed/clap_builder
mv target/clap-fixed/clap_builder/repro target/clap-fixed/repro
```

Verify the crate, and compare it with the human specification and with the original:

```sh
(cd target/clap-fixed && cargo verus focus -p clap_builder --no-default-features --features std)
(cd target/clap-fixed && cargo verus focus -p clap_builder)

python3 claude_human_spec_comparison/compare_specs.py target/clap-fixed/clap_builder verus_human_written_spec \
    --features std --report target/spec_comparison_std.md
python3 claude_human_spec_comparison/compare_specs.py target/clap-fixed/clap_builder verus_human_written_spec \
    --report target/spec_comparison_default.md
python3 code_change_detection/detect_changes.py target/clap-v4.6.10-orig/clap_builder target/clap-fixed/clap_builder \
    --config "--no-default-features --features std" --config= --report target/changes_report.md
```

This one runs without the setup, and overwrites its report:

```sh
python3 spec_amendment_diff/spec_diff.py verus verus_fixed
```

"Reproducing" in VERIFICATION.md has the rest: tests, differential test, issue reproducers. For step 2, repeat the last four lines of
the setup with `verus` and `clap-step2` in place of `verus_fixed` and `clap-fixed`.

## Licence and attribution

clap is copyright its contributors, and licensed under MIT OR Apache-2.0 ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
`src/` is its unmodified `clap_builder` 4.6.10. `verus/`, `verus_fixed/` and `verus_human_written_spec/` are modified copies under the
same licence. This is not an official clap project.

The scripts and the layout of this repository come from [Shawn-Zhai/rngs](https://github.com/Shawn-Zhai/rngs) (`rand_chacha/`).
