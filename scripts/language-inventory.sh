#!/usr/bin/env bash
set -euo pipefail

rust_total="$(find crates -path '*/src/*.rs' -type f -print0 | xargs -0 wc -l | tail -n 1 | awk '{print $1}')"
rust_tests="$(find crates -path '*/src/*.rs' -type f -print0 | xargs -0 awk 'BEGIN{n=0} FNR==1{test=0} /#\[cfg\(test\)\]/{test=1} test{n++} END{print n}')"
rust_production="$((rust_total-rust_tests))"
typescript_presentation="$(find src -name '*.ts' -type f -print0 | xargs -0 wc -l | tail -n 1 | awk '{print $1}')"
typescript_tests="$(find tests -name '*.ts' -type f -print0 | xargs -0 wc -l | tail -n 1 | awk '{print $1}')"
generated_typescript="$(find pkg -name '*.js' -o -name '*.d.ts' 2>/dev/null | xargs wc -l 2>/dev/null | tail -n 1 | awk '{print $1+0}')"
generated_wasm_bytes="$(find pkg -name '*.wasm' -type f -exec wc -c {} + 2>/dev/null | tail -n 1 | awk '{print $1+0}')"
documentation="$(find docs -name '*.md' -type f -print0 | xargs -0 wc -l | tail -n 1 | awk '{print $1}')"
readme_lines="$(wc -l < README.md)"
documentation="$((documentation+readme_lines))"
functional_total="$((rust_production+typescript_presentation))"
rust_share="$(awk -v r="$rust_production" -v t="$functional_total" 'BEGIN{printf "%.2f", (r/t)*100}')"

jq -n \
  --argjson rust_production "$rust_production" \
  --argjson rust_tests "$rust_tests" \
  --argjson typescript_presentation "$typescript_presentation" \
  --argjson typescript_tests "$typescript_tests" \
  --argjson generated_typescript "$generated_typescript" \
  --argjson generated_wasm_bytes "$generated_wasm_bytes" \
  --argjson documentation "$documentation" \
  --arg rust_share "$rust_share" \
  '{rust_production:$rust_production,rust_tests:$rust_tests,typescript_presentation:$typescript_presentation,typescript_tests:$typescript_tests,handwritten_runtime_javascript:0,generated_typescript:$generated_typescript,generated_wasm_bytes:$generated_wasm_bytes,vendored_first_party:0,documentation:$documentation,rust_share_functional_percent:($rust_share|tonumber),rust_share_domain_logic_percent:100}' > evidence/language-inventory.json

cat evidence/language-inventory.json

