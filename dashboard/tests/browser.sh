#!/usr/bin/env bash
# Run against a built page and a local ChromeDriver.
set -euo pipefail
base="http://127.0.0.1:${CHROMEDRIVER_PORT:-9515}"
file=$(realpath "${1:-target/site/dashboard/index.html}")
post() { curl -fsS -H 'Content-Type: application/json' -d "$2" "$base/$1"; }
session=$(post session '{"capabilities":{"alwaysMatch":{"browserName":"chrome","goog:chromeOptions":{"args":["--headless","--disable-background-networking","--window-size=1440,1160"]}}}}' | jq -er .value.sessionId)
base=$base/session/$session
trap 'curl -s -X DELETE "$base" >/dev/null' EXIT

element() {
    post element "$(jq -nc --arg s "$1" '{using:"css selector",value:$s}')" | jq -er '.value[]'
}
click() {
    local id
    id=$(element "$1")
    post "element/$id/click" '{}' >/dev/null
}
check() {
    local id
    id=$(element "$1")
    curl -fsS "$base/element/$id/text" | jq -e --arg t "$2" '.value|contains($t)' >/dev/null || {
        echo "Expected $1 to contain $2" >&2
        exit 1
    }
}
post timeouts '{"implicit":3000}' >/dev/null
post url "$(jq -nc --arg file "$file" '{url:("file://"+$file)}')" >/dev/null
check '#revision' ac2e879
check '#summary' 'CSS generator'
check '#source mark' 'fs::write'
check '#path' 'generate_css_demo.rs#L655'
check '#total' '4 of 4'
check 'button[data-cap=file_write] .new' 'NEW'
check '[role=tab]:nth-child(2) .pl-pair' '4'
check '[role=tab]:nth-child(3) .pl-pair' '0'
click '#previous'
check '#revision' fca3bd1
check '#total' '2 of 2'
click '#latest'
check '#revision' "$(git rev-parse --short=7 HEAD | cut -c1-7)"
check 'button[data-cap=network]' 'URL'
click 'button[data-cap=network]'
check '#evidence' 'string_literal'
check '#evidence' 'GitHub link'
click 'footer summary'
check 'footer details' 'env-access-network'
check 'footer details' 'URL'
click 'button[data-cap=env_access]'
check '#source mark' 'std::env::var_os'
click '#theme option[value=github_light]'
post "element/$(element '#split')/value" '{"text":"\ue014"}' >/dev/null
curl -fsS "$base/element/$(element '#split')/attribute/aria-valuenow" | jq -e '.value == "50"' >/dev/null
click '[role=tab]:nth-child(3)'
check '#total' '0 of '
check '#evidence' 'Select a finding'
click '#clear'
check '[role=tab]:nth-child(3) .pl-pair' '1'
post "element/$(element '[role=tab]:first-child')/value" '{"text":"\ue010"}' >/dev/null
check '#total' '1 of '
check '#evidence' 'performance.now'
click '#clear'
post "element/$(element .pl-chart)/value" '{"text":"\ue011"}' >/dev/null
check '#total' '0 of 0'
check '#baseline' 'First revision'
click '#about'
check '#info' 'pedant 0.36.0'
check '#info' 'CSS generator'
check '#info a[href="https://github.com/jostled-org/pedant/issues/90"]' '#90'
click '#info button'
click '#reset'
check '#total' '2 of 4'
check '[role=tab]:nth-child(2) .pl-pair' '2'
click '#previous'
check '#total' '0 of 2'
check '#evidence' 'Select a finding'
click '#next'
check '#total' '2 of 4'
check '#source mark' 'fs::create_dir_all'
click '#list .pl-row:nth-child(2) button'
check '#source mark' 'fs::write'
post window/rect '{"width":390,"height":880}' >/dev/null
check '#source mark' 'fs::write'
click '#clear'
check '#total' '4 of 4'
click '#reset'
check '#source mark' 'fs::write'
echo 'Dashboard browser checks passed'
