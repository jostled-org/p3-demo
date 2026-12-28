#!/usr/bin/env bash
# Assemble a portable page with the same data and WASM for Pages and local viewing.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=${1:-target/site/dashboard}
profile=${PROFILE:-release}
target=${CARGO_TARGET_DIR:-target}
bindgen=wasm-bindgen
if [[ -x "$target/tools/bin/wasm-bindgen" ]]; then
    bindgen="$target/tools/bin/wasm-bindgen"
fi
case $profile in
    release) flags=(--release) ;;
    debug) flags=() ;;
    *) echo 'PROFILE must be debug or release' >&2; exit 1 ;;
esac
cargo build --locked -p p3-dashboard --target wasm32-unknown-unknown "${flags[@]}"
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
"$bindgen" --target no-modules --no-typescript --out-dir "$scratch" \
    "$target/wasm32-unknown-unknown/$profile/p3_dashboard.wasm"
bash dashboard/history.sh | cargo run --locked --quiet -p p3-dashboard --example highlight > "$scratch/history.json"
mkdir -p "$out"
{
    cat <<'HTML'
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Capability history · P3</title>
<style>
HTML
    cat dashboard/www/style.css
    echo '</style></head><body><div id="loading" role="status">Loading capability history…</div>'
    echo '<script id="history" type="application/json">'
    sed 's/</\\u003c/g' "$scratch/history.json"
    echo '</script><script id="wasm" type="application/octet-stream">'
    base64 < "$scratch/p3_dashboard_bg.wasm" | tr -d '\n'
    echo '</script><script>'
    cat "$scratch/p3_dashboard.js"
    echo '</script><script type="module">'
    cat dashboard/www/start.js
    echo '</script></body></html>'
} > "$out/index.html"
