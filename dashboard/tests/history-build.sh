#!/usr/bin/env bash
set -euo pipefail
bash dashboard/history.sh 9e62411 | jq -e '
  . as $data | .history as $history |
  def findings($i): [$history[$i].scan.rows[] | $data.sites[.]];
  .analyzer=="pedant 0.36.0" and ($history|length)==33 and
  all($history[]; .scan!=null) and
  ($history[3].hash|startswith("ac2e879")) and
  ($history[3].scan.introduced==["file_write"]) and
  ([findings(3)[] | select(.cap=="file_write" and .origin=="code_site") | .evidence] ==
    ["fs::create_dir_all","fs::write"]) and
  ($history[15].hash|startswith("b3addd4")) and
  ($history[14].scan.rows|length)==5 and
  ($history[15].scan.introduced|sort)==["env_access","file_read"] and
  (findings(15)|length)==9 and
  any(findings(15)[]; .cap=="file_write" and .evidence=="std::fs::File::create") and
  any(findings(15)[]; .cap=="env_access" and .evidence=="std::env::var_os") and
  all(.sites[]; .cap!="process_exec" and (.lines[.line-.first]|length)>0) and
  ([findings(-1)[] | select(.path|endswith(".js")) | .evidence] == ["performance.now"]) and
  ([findings(-1)[] | select(.cap=="network") | .origin] == ["string_literal","string_literal"]) and
  ($history[-1].scan.introduced==[]) and
  all($history[:-1][]; .scan.verdicts==[]) and
  any($history[-1].scan.verdicts[]; startswith("info · env-access-network ·"))
'
