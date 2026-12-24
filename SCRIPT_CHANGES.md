# Changes to the scripts

The three scripts come from [Shawn-Zhai/rngs](https://github.com/Shawn-Zhai/rngs) (`rand_chacha/`, commit 7698233).
Two had to be adapted to `clap_builder`. The unmodified versions are kept next to them.

| script | changed? | original |
|---|---|---|
| `code_change_detection/detect_changes.py` | no, byte-identical | – |
| `claude_human_spec_comparison/compare_specs.py` | yes | `compare_specs.upstream.py` |
| `spec_amendment_diff/spec_diff.py` | yes, a small change | `spec_diff.upstream.py` |

```sh
diff -u claude_human_spec_comparison/compare_specs.upstream.py claude_human_spec_comparison/compare_specs.py
diff -u spec_amendment_diff/spec_diff.upstream.py spec_amendment_diff/spec_diff.py
```

## Why

`rand_chacha` writes its contracts inside `verus! { .. }`. `clap_builder` keeps its functions as ordinary Rust and
puts the contracts in attributes: `#[verus_spec(ret => requires .. ensures ..)]`. The original scripts do not read
those. `compare_specs.py` compared nothing here, and `spec_diff.py` found 5 changed specification items instead of 381.

## `compare_specs.py`

**Needed to run at all**

- Contracts are also read from `#[verus_verify]` and `#[verus_spec(..)]` attributes. `external` and `external_body`
  functions count as trusted.
- Verus runs as `cargo verus focus` in a scratch copy of the workspace. The original calls plain `verus`, which cannot
  build a crate with dependencies.
- `--features` also switches the default features off. Without it, the default features are used, as cargo does.

**Needed to compare the right things**

- A trait impl's contract that is given through vstd's `..SpecImpl` traits (`FromSpecImpl`, `PartialEqSpecImpl`, ...) is
  written out as an `ensures`.
- Functions are matched by type, trait with its arguments, and name: `From<&str> for Id` and `From<Str> for Id` are
  different functions.
- A ghost type of the human spec with the same name as one of the crate's (both have an `ArgView`) is kept as a type of its own.
- Only the human definitions that a compared contract reaches are copied. One that does not compile next to the
  verified crate is left out, and the report lists it.
- The scratch copy also opens private modules and types (visibility only).

**Needed for the solver**

- The obligations are spread over 32 modules that Verus checks in parallel.
- A clause `ret@ == V { f: e, ..base }` is also stated field by field, an equivalent form.

**New markers in `spec_proofs.rs`**

- `// @given <obligation> <condition>` adds a second version of the obligation with that extra precondition. If only that
  one is proved, the report says "needs a precondition", not "proved".
- `// @hide <obligation> <spec fn>` hides a definition, and `// @rlimit <obligation> <n>` gives the solver more resources.
- The attributes `#[verifier::rlimit]` and `#[verifier::spinoff_prover]` are now allowed in the proofs file. `assume`, `admit`,
  `external_body`, axioms and the like are still rejected.

**What to check in review**

- "Needs a precondition" does not make the script fail if the obligation has a `@note`. The original treats noted failures the same way.
- The `..SpecImpl` handling writes contracts that the comparison then relies on.
- The matching decides which functions are compared at all.

## `spec_diff.py`

- Contracts are also read from `#[verus_spec(..)]` attributes, also inside `cfg_attr(verus_keep_ghost, ..)`.
- In function bodies, `proof! { .. }`, `proof_decl! { .. }` and `verus_spec` attributes on loops count as proof code.

## Running the scripts

All commands start in the top folder of this repository. `spec_diff.py` runs directly, and overwrites its report and diff:

```sh
python3 spec_amendment_diff/spec_diff.py verus verus_fixed
```

The other two build the crates. `clap_builder` takes its edition, licence and lints from clap's workspace, which is not
part of this repository, so they need a checkout of clap 4.6.10 around it, and the folder of the Verus release on the
`PATH`. The names below matter: the programs in `verus_fixed/repro/` refer to them. `target/` is ignored by git.

```sh
mkdir -p target
git clone --depth 1 --branch v4.6.10 https://github.com/clap-rs/clap target/clap-v4.6.10-orig
cp -r target/clap-v4.6.10-orig target/clap-fixed
rm -r target/clap-fixed/clap_builder
cp -r verus_fixed target/clap-fixed/clap_builder
mv target/clap-fixed/clap_builder/repro target/clap-fixed/repro
(cd target/clap-fixed && cargo verus focus -p clap_builder --no-default-features --features std)
(cd target/clap-fixed && cargo verus focus -p clap_builder)

python3 code_change_detection/detect_changes.py target/clap-v4.6.10-orig/clap_builder target/clap-fixed/clap_builder \
    --config "--no-default-features --features std" --config= --report target/changes_report.md
python3 claude_human_spec_comparison/compare_specs.py target/clap-fixed/clap_builder verus_human_written_spec \
    --features std --report target/spec_comparison_std.md
python3 claude_human_spec_comparison/compare_specs.py target/clap-fixed/clap_builder verus_human_written_spec \
    --report target/spec_comparison_default.md
```

## Paths in the documents

The work was done in other folders. Links and paths in the documents and reports were rewritten to this layout:

| original folder | here |
|---|---|
| `clap-verus-fixed/clap_builder/` (step 3) | `verus_fixed/` |
| `clap/clap_builder/` (step 2, "STEP2" in the documents) | `verus/` |
| `clap-upstream/clap_builder/` | the top folder (`src/`, `Cargo.toml`) |
| `human-spec-ref/clap_builder/` | `verus_human_written_spec/` |
| `repro/`, `AMENDMENTS.md` | `verus_fixed/repro/`, `verus_fixed/AMENDMENTS.md` |

Not rewritten: the review notes in `code_change_detection/` (as reviewed; `repro/` there means `verus_fixed/repro/`), comments in
the crates' source, and the tables in `repro/api_status/` (`clap_builder/` there is the crate that contains the table).
