#!/usr/bin/env bash
set -euo pipefail

mkdir -p evidence/logs evidence/screenshots

cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --workspace --all-features --release
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
cargo package --workspace --allow-dirty --no-verify
if rg -n 'unsafe[[:space:]]*\{|unsafe[[:space:]]+fn' crates --glob '*.rs'; then
  echo "unsafe Rust is forbidden" >&2
  exit 1
fi
cargo audit --deny warnings

npm ci
npm run build
npm run typecheck
npm test
npm audit --omit=dev
scripts/workerd-probe.sh
npm run e2e

for svg in assets/*.svg; do
  xmllint --noout "$svg"
  rg --quiet '<animate|<animateMotion|<animateTransform' "$svg"
  rg --quiet '<title' "$svg"
  rg --quiet '<desc' "$svg"
done

[[ "$(find crates -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')" -ge 20 ]]
[[ "$(jq 'length' evidence/crate-inventory.json)" -ge 20 ]]
for crate in crates/*; do
  rg --quiet '#\[cfg\(test\)\]' "$crate/src"
  rg --quiet 'license.workspace = true' "$crate/Cargo.toml"
done
[[ "$(find docs/adr -name 'ADR-*.md' | wc -l | tr -d ' ')" -ge 25 ]]
for adr in docs/adr/ADR-*.md; do
  rg --quiet '^## Considered alternatives' "$adr"
  rg --quiet '^## Decision' "$adr"
  rg --quiet '^## Tradeoffs and consequences' "$adr"
  rg --quiet '^## Validation evidence' "$adr"
done
[[ "$(jq 'length' evidence/context-inventory.json)" -ge 10 ]]
for aggregate in AcceptedTrace ProposalSet RealizationRecord ResourceSnapshot ReceiptBook ExecutionGraph DirectoryGrant RecoveryDecision RecoveryHandoff NormalizedEvidenceSet; do
  rg --quiet "$aggregate" crates
done

benchmark_json="$(cargo run --quiet -p rr-benchmark --bin benchmark)"
[[ "$(jq -r '.passed' <<<"$benchmark_json")" == "true" ]]
[[ "$(jq -r '.calibration_sha256' <<<"$benchmark_json")" == "$(jq -r '.calibration_sha256' evidence/frontier-preregistration.json)" ]]
[[ "$(jq -r '.held_out_sha256' <<<"$benchmark_json")" == "$(jq -r '.held_out_sha256' evidence/frontier-preregistration.json)" ]]
printf '%s\n' "$benchmark_json" > evidence/frontier-result.json

rg --quiet 'demo_analysis' pkg/rr_wasm.d.ts
rg --quiet 'analyze_trace' pkg/rr_wasm.d.ts
if find src -name '*.js' -type f | rg .; then
  echo "handwritten JavaScript is forbidden" >&2
  exit 1
fi

scripts/language-inventory.sh
awk -v share="$(jq -r '.rust_share_functional_percent' evidence/language-inventory.json)" 'BEGIN{exit !(share>=80)}'

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  sha="$(git rev-parse HEAD)"
  dirty="$(git status --porcelain | wc -l | tr -d ' ')"
else
  sha="uncommitted"
  dirty="unavailable"
fi
jq -n --arg sha "$sha" --arg dirty "$dirty" --arg benchmark "$(jq -r '.held_out_sha256' evidence/frontier-result.json)" '{sha:$sha,dirty_entries:($dirty|tonumber? // $dirty),frontier_fixture_sha256:$benchmark,status:"passed"}' > evidence/validation-summary.json
shasum -a 256 evidence/screenshots/desktop.png evidence/screenshots/mobile.png dist/index.html > evidence/artifact-sha256.txt

echo "Resume Rail fixed validation passed"

