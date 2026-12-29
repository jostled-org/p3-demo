use crate::{Dashboard, Finding};
use leptos::prelude::*;

pub(super) fn panel(app: RwSignal<Dashboard>) -> impl IntoView {
    view! {
        <section class="box" id="evidence" aria-label="Selected source evidence">
           {move||app.with(evidence)}
        </section>
    }
}

fn evidence(a: &Dashboard) -> AnyView {
    let f = match a.selected() {
        Some(f) => f,
        None => {
            return view! {<p class="empty">"Select a finding to inspect its source."</p>}
                .into_any();
        }
    };
    let link = format!(
        "https://github.com/jostled-org/p3-demo/blob/{}/{}#L{}",
        a.current().hash,
        f.path,
        f.line
    );
    let path = format!("{}#L{}", f.path, f.line);
    let index = a
        .categories
        .iter()
        .position(|c| c == &f.cap)
        .unwrap_or_default();
    let lines = f
        .lines
        .iter()
        .enumerate()
        .map(|(i, text)| line(text, f.first + i, f))
        .collect_view();
    view!{
      <div style=format!("--series:var(--series-{})",index%8)>
        <div class="head between"><code id="path">{path}</code><a href=link target="_blank" rel="noopener">"Source ↗"</a></div>
        <pre id="source"><code>{lines}</code></pre>
        <div class="context">
          <div class="between"><b class="key mono">{f.cap.to_string()}</b><span id="origin">{format!("Pedant origin · {}",f.origin)}</span></div>
          <p>{explain(f)}</p>
        </div>
      </div>
    }.into_any()
}

fn line(text: &str, n: usize, f: &Finding) -> AnyView {
    let hit = n == f.line;
    let content=match (hit,text.split_once(f.evidence.as_ref())){
        (true,Some((before,after)))=>view!{<span>{before.to_owned()}<mark>{f.evidence.to_string()}</mark>{after.to_owned()}</span>}.into_any(),
        _=>styled_line(text, f.roles.get(n-f.first)),
    };
    view! {<span class="line" class:hit=hit data-n=n>{content}</span>}.into_any()
}

fn styled_line(text: &str, tokens: Option<&crate::data::TokenLine>) -> AnyView {
    let tokens = match tokens {
        Some(value) => value,
        None => return text.to_owned().into_any(),
    };
    let mut start = 0;
    let mut spans = Vec::with_capacity(tokens.len());
    for (end, role) in tokens {
        let part = match text.get(start..*end) {
            Some(value) => value,
            None => return text.to_owned().into_any(),
        };
        let color = format!("var(--{role},var(--fg))");
        spans.push(view! {<span style:color=color>{part.to_owned()}</span>});
        start = *end;
    }
    (spans, text.get(start..).unwrap_or_default().to_owned()).into_any()
}

fn explain(f: &Finding) -> String {
    if f.cap.as_ref() == "network" && f.origin.as_ref() == "string_literal" {
        return "This URL formats a GitHub link. The string alone provides no evidence of a network request.".to_owned();
    }
    let context = match f.evidence.as_ref() {
        "fs::write" => "The CSS generator writes the HTML to the requested output file.",
        "fs::create_dir_all" => {
            "The CSS generator prepares the output directory before writing HTML."
        }
        "std::env::var_os" => "The layout saver reads HOME to locate the snapshot file.",
        "std::fs::create_dir_all" if f.path.ends_with("persist.rs") => {
            "Saving the layout creates its parent directory if needed."
        }
        "std::fs::File::create" => "Saving the layout creates or truncates the snapshot file.",
        "std::fs::File::open" if f.path.ends_with("persist.rs") => {
            "Restoring the layout opens the snapshot file to read the stored panel arrangement."
        }
        "performance.now" if f.path.ends_with("app.js") => {
            "The browser records the start time of a panel animation."
        }
        "std::time::Instant" => {
            "This import makes the clock type available for layout transitions."
        }
        "Instant::now" => "The renderer records the start of a layout transition.",
        _ => "Review the surrounding code to determine how this API is used.",
    };
    format!("{} — {context}", f.evidence)
}
