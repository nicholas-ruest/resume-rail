#!/usr/bin/env bash
set -euo pipefail

log_file="${TMPDIR:-/tmp}/resume-rail-workerd.log"
pid_file="${TMPDIR:-/tmp}/resume-rail-workerd.pid"

stop_runtime() {
  if [[ -f "$pid_file" ]]; then
    kill "$(<"$pid_file")" 2>/dev/null || true
    wait "$(<"$pid_file")" 2>/dev/null || true
    rm -f "$pid_file"
  fi
}
trap stop_runtime EXIT

start_runtime() {
  npx workerd serve workerd.capnp >"$log_file" 2>&1 &
  echo "$!" >"$pid_file"
  for _ in {1..40}; do
    if curl --fail --silent http://127.0.0.1:8787/index.html >/dev/null; then
      return 0
    fi
    sleep 0.1
  done
  cat "$log_file"
  return 1
}

start_runtime
status="$(curl --silent --output /dev/null --write-out '%{http_code}' http://127.0.0.1:8787/missing-asset)"
[[ "$status" == "404" ]]
stop_runtime
start_runtime
curl --fail --silent http://127.0.0.1:8787/index.html | rg --quiet "Resume Rail"
echo "workerd success, explicit 404, and restart recovery passed"

