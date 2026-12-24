#!/bin/sh
# Regenerates status-std.tsv and status-default.tsv: every public function of clap_builder with
# its verification status, the evidence, and (if not verified) the reason.
# Needs: the Verus binary directory on PATH (cargo verus), and RUSTC_BOOTSTRAP for rustdoc JSON.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
work=$root/target/clap-api-status
mkdir -p "$work"
for cfg in std default; do
  if [ "$cfg" = std ]; then feats="--no-default-features --features std"; else feats=""; fi
  # public API inventory from rustdoc JSON
  (cd "$root" && RUSTC_BOOTSTRAP=1 cargo rustdoc -q -p clap_builder $feats --target-dir "$work/rustdoc-$cfg" \
      -- -Z unstable-options --output-format json 2>/dev/null)
  python3 "$here/inventory.py" "$work/rustdoc-$cfg/doc/clap_builder.json" > "$work/api-$cfg.tsv"
  # the functions Verus processed
  (cd "$root/clap_builder" && cargo verus focus $feats -- --output-json > "$work/verus-$cfg.json" 2>/dev/null)
  python3 "$here/classify.py" "$work/api-$cfg.tsv" "$work/verus-$cfg.json" "$root/clap_builder" > "$here/status-$cfg.tsv"
  echo "$cfg: $(tail -n +2 "$here/status-$cfg.tsv" | cut -f6 | sort | uniq -c | tr '\n' ' ')"
done
