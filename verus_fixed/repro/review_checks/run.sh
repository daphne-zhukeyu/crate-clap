#!/bin/sh
# Builds observe.rs against the original and the annotated crate (debug and release), compares the outputs.
set -eu
cd "$(dirname "$0")"
for profile in dev release; do
  for k in orig annotated; do (cd $k && cargo run -q --profile $profile > ../target-$k-$profile.txt); done
  cmp target-orig-$profile.txt target-annotated-$profile.txt
  echo "$profile: $(wc -l < target-orig-$profile.txt) observations, all identical"
done
