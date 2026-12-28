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
check '#revision' b3addd4
check '#summary' 'Pedant first detected file_write'
check '#evidence' create_dir_all
check '#findings' file_write
click '#previous'
check '#revision' ac292fa
check '#findings' '5 of 5'
click '#latest'
check '#revision' "$(git rev-parse --short=7 HEAD | cut -c1-7)"
click '#reset'
check '#findings' '1 of 10'
click 'button[data-cap=process_exec]'
check '#findings' '4 of 10'
click '#theme option[value=github_light]'
post "element/$(element '#split')/value" '{"text":"\ue014"}' >/dev/null
curl -fsS "$base/element/$(element '#split')/attribute/aria-valuenow" | jq -e '.value == "50"' >/dev/null
click '[role=tab]:nth-child(3)'
check '#findings' '0 of 10'
check '#evidence' 'Select a finding'
click '#clear'
click '[role=tab]:nth-child(3)'
check '#findings' '1 of 10'
check '#evidence' 'performance.now'
click '#clear'
post "element/$(element .pl-chart)/value" '{"text":"\ue011"}' >/dev/null
check '#findings' '0 of 0'
check '#baseline' 'First revision'
click '#about'
check '#info' 'pedant 0.34.0'
check '#info' 'Known limitations'
check '#info' 'CSS generator'
check '#info a[href="https://github.com/jostled-org/pedant/issues/90"]' '#90'
click '#info button'
click '#reset'
click '#previous'
check '#findings' '0 of 5'
check '#evidence' 'Select a finding'
click '#next'
check '#findings' '1 of 10'
check '#evidence' create_dir_all
click '#clear'
click '#list .pl-row:nth-child(2) button'
check '#evidence' 'File::create'
post window/rect '{"width":390,"height":880}' >/dev/null
check '#evidence' 'File::create'
click 'button[data-cap=file_write]'
check '#findings' '1 of 10'
check '#evidence' create_dir_all
echo 'Dashboard browser checks passed'
