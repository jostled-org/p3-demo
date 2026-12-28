#!/usr/bin/env bash
# Build a snapshot from tracked source blobs. Never check out or run historical code.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
repo=$PWD
head=$(git rev-parse --verify --end-of-options "${1:-HEAD}^{commit}")
analyzer=$(pedant --version)
[[ $analyzer == 'pedant 0.34.0' ]] || { echo "Expected pedant 0.34.0, found $analyzer" >&2; exit 1; }
[[ $(git rev-parse --is-shallow-repository) == false ]] || { echo "Full history required" >&2; exit 1; }
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
roots=(src demo-presets/src egui-demo/src wasm-demo/src wasm-demo/www/app.js dashboard/src)
git log --first-parent --reverse --format='%H %as %s' "$head" > "$scratch/revisions"

scan_revision() (
    set -euo pipefail
    cd "$scratch/$rev"
    git -C "$repo" ls-tree -rz "$rev" -- "${roots[@]}" > tree
    local files=() file record mode type blob
    while IFS= read -r -d '' record; do
        read -r mode type blob <<< "${record%%$'\t'*}"
        file=${record#*$'\t'}
        [[ $mode == 100* && $type == blob && $file =~ ^[a-zA-Z0-9_./-]+\.(rs|js)$ ]] || continue
        mkdir -p "$(dirname "$file")"
        git -C "$repo" cat-file blob "$blob" > "$file"
        files+=("$file")
    done < tree
    (("${#files[@]}" > 0))
    pedant capabilities "${files[@]}" > profile
    local result=0
    pedant gate --format json "${files[@]}" > gate.json || result=$?
    ((result <= 1))
    jq -e '.had_error==false and .analysis_tier=="syntactic" and (.gate_verdicts|type=="array")' gate.json >/dev/null
    echo '{}' > diff.json
    if [[ -n $previous ]]; then
        result=0
        pedant diff "../$previous/profile" profile > diff.json || result=$?
        ((result <= 1))
        jq -e '.new_capabilities and .dropped_capabilities' diff.json >/dev/null
    fi
    jq -r '.findings[].location.file' profile | sort -u | while read -r file; do
        [[ $file != /* && $file != *..* && -f $file ]]
        jq -nc --rawfile code "$file" --arg file "$file" '{($file):($code|split("\n"))}'
    done | jq -s add > sources
    jq -c --slurpfile code sources --slurpfile diff diff.json --slurpfile gate gate.json '
      {verdicts:[$gate[0].gate_verdicts[]|.severity+" · "+.rule+" · "+.rationale],
       introduced:($diff[0].new_capabilities // []),dropped:($diff[0].dropped_capabilities // []),
       rows:[.findings[] | .location.line as $line | .location.file as $path |
          ([$line-5,1]|max) as $first | $code[0][$path] as $lines |
          if $line<1 or $line>($lines|length) then error("invalid source location") else
          {cap:.capability,path:$path,line:$line,first:$first,origin,evidence,
           lines:($lines[($first-1):($line+3)]|map(.[0:500]))} end]}' profile
)

previous=''
while read -r rev date title; do
    mkdir "$scratch/$rev"
    # A historical gap breaks the comparison chain. A failed head prevents publication.
    set +e
    scan_revision > "$scratch/scan"
    status=$?
    set -e
    if ((status)); then
        echo "Scan unavailable for $rev" >&2
        [[ $rev != "$head" ]] || exit "$status"
        echo null > "$scratch/scan"
        previous=''
    else
        previous=$rev
    fi
    jq -c --arg hash "$rev" --arg date "$date" --arg title "$title" \
        '{hash:$hash,date:$date,title:$title,scan:.}' "$scratch/scan" >> "$scratch/log"
done < "$scratch/revisions"

jq -cs --arg analyzer "$analyzer" '
    ([.[].scan.rows[]?]|unique) as $sites |
    {schema:1,analyzer:$analyzer,sites:$sites,
     history:map(if .scan then .scan.rows|=map(. as $site|$sites|index($site)) else . end)}' "$scratch/log"
