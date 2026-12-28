#!/usr/bin/env bash
set -euo pipefail
bash dashboard/history.sh c2478f1 | jq -e '
  . as $data | .history as $history |
  ($history|length)==32 and
  ($history[15].hash|startswith("b3addd4")) and
  ($history[14].scan.rows|length)==5 and
  ($history[15].scan.introduced==["file_write"]) and
  ($history[15].scan.rows|length)==10 and
  (all($history[]; .scan.verdicts==[])) and
  (all(.sites[]; (.lines[.line-.first]|length)>0)) and
  ([$history[-1].scan.rows[] | $data.sites[.] | select(.path|endswith(".js")) | .evidence] == ["performance.now"])
'
