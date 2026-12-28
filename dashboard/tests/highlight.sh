#!/usr/bin/env bash
set -euo pipefail
bash dashboard/history.sh c2478f1 | cargo run --locked --quiet -p p3-dashboard --example highlight | jq -e '
  all(.sites[]; (.roles|length)==(.lines|length)) and
  any(.sites[].roles[][]; .[1]=="syn-keyword-fn") and
  any(.sites[]|select(.path|endswith(".js"))|.roles[][]; .[1]|startswith("syn-"))
'
