use super::layout;
use crate::{Dashboard, Dataset, theme};
use leptos::{mount::mount_to_body, prelude::*};
use palette_core::{Registry, ResolvedPalette};
use panes_leptos::{Modal, STYLES};
use std::sync::Arc;
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy)]
pub(super) struct Board {
    pub app: RwSignal<Dashboard>,
    pub palette: RwSignal<Arc<ResolvedPalette>>,
    pub error: RwSignal<String>,
}

#[wasm_bindgen]
pub fn start(json: &str) -> Result<(), JsValue> {
    let data = Dataset::parse(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let palette = theme("tokyonight").map_err(|e| JsValue::from_str(&e.to_string()))?;
    mount_to_body(move || {
        let board = Board {
            app: RwSignal::new(Dashboard::new(data)),
            palette: RwSignal::new(Arc::new(palette)),
            error: RwSignal::new(String::new()),
        };
        dashboard(board)
    });
    Ok(())
}

fn dashboard(board: Board) -> impl IntoView {
    let css = move || board.palette.with(|p| p.to_css());
    let analyzer = board.app.with_untracked(|a| a.analyzer().to_string());
    let summaries = move || {
        board.app.with(|a| match a.total() {
            None => "Scan unavailable for this revision.".to_owned(),
            Some(_) if Some(a.index()) == a.first_write() => {
                "Pedant first detected file writes when the CSS generator gained HTML output."
                    .to_owned()
            }
            Some(n) => format!(
                "{} · {n} findings in p3-demo · revision {} of {}",
                a.current().date,
                a.index() + 1,
                a.revisions().len()
            ),
        })
    };
    view! {
      <style>{STYLES}</style><style>{css}</style>
      {navigation(board)}
      <main class="wrap">
        <div class="intro between">
          <div><h1>"Capability history"</h1><p class="muted" id="summary" aria-live="polite">{summaries}</p></div>
          {actions(board.app)}
        </div>
        <div role="alert">{move||board.error.get()}</div>
        <ErrorBoundary fallback=|errors|view!{<p role="alert">{move||errors.get().into_iter().map(|(_,e)|e.to_string()).collect_view()}</p>}>
          {layout::panels(board)}
        </ErrorBoundary>
      </main>
      <footer class="wrap between muted">
        <div>{analyzer}" · Syntactic analysis · "{move||board.app.with(verdicts)}</div>
        <div class="flex"><a href="https://jostled-org.github.io/p3-demo/wasm/">"Layout explorer ↗"</a>" · "<a href="https://jostled-org.github.io/p3-demo/">"Theme showcase ↗"</a></div>
      </footer>
    }
}

fn verdicts(app: &Dashboard) -> AnyView {
    match &app.current().scan {
        None => "Gate unavailable".into_any(),
        Some(scan) if scan.verdicts.is_empty() => "0 gate verdicts".into_any(),
        Some(scan) => view! {<details><summary>{match scan.verdicts.len() {
            1 => "1 gate verdict".to_owned(),
            n => format!("{n} gate verdicts"),
        }}</summary>
        {scan.verdicts.iter().map(|v|view!{<p>{v.to_string()}</p>}).collect_view()}
        {app.urls_only().then(||view!{<p>"All network findings here are URL strings. They count toward the gate, but Pedant’s diff requires stronger evidence to mark network access as new."</p>})}
        </details>}
        .into_any(),
    }
}

fn navigation(board: Board) -> impl IntoView {
    let open = RwSignal::new(false);
    let options = Registry::new()
        .list()
        .map(|t| {
            let selected = t.id.as_ref() == "tokyonight";
            view! {<option value=t.id.to_string() selected=selected>{t.name.to_string()}</option>}
        })
        .collect_view();
    let change = move |e| match theme(&event_target_value(&e)) {
        Ok(p) => board.palette.set(Arc::new(p)),
        Err(err) => board.error.set(err.to_string()),
    };
    view! {
      <header><nav class="wrap" aria-label="Project">
        <div class="flex">
          <div class="brand"><svg width="26" height="26" viewBox="0 0 26 26" aria-hidden="true">
            <rect width="12" height="26" rx="3" fill="var(--accent)"/>
            <rect x="15" width="11" height="11" rx="3" fill="var(--read)"/>
            <rect x="15" y="14" width="11" height="12" rx="3" fill="var(--env)"/>
          </svg>"P3"</div>
          <span class="repo mono">"jostled-org / "<b>"p3-demo"</b></span>
          <span class="branch muted">"· main"</span>
        </div>
        <div class="flex">
          <button id="about" on:click=move|_|open.set(true)>"About this data"</button>
          <select id="theme" aria-label="Color theme" on:change=change>{options}</select>
        </div>
      </nav></header>
      {about(board.app,open)}
    }
}

fn about(app: RwSignal<Dashboard>, open: RwSignal<bool>) -> impl IntoView {
    let scope=app.with_untracked(|a| format!("{} scanned {} revisions of p3-demo through {}. Each bar represents one commit in first-parent order.",a.analyzer(),a.revisions().len(),&a.revisions()[a.revisions().len()-1].hash[..7]));
    view! {
      <Modal open=open title="About this data".to_owned() on_dismiss=Callback::new(move|()|open.set(false))>
        <div id="info">
          <div class="between"><h2>"About this data"</h2><button class="outline" on:click=move|_|open.set(false)>"Close"</button></div>
          <p>{scope}</p>
          <p>"The scan covers Rust application sources and the browser’s app.js. Tests, dependencies and generated bindings are excluded. A source match alone cannot confirm runtime behavior."</p>
          <p>"The chart counts findings. “New” means Pedant’s diff added a capability since the parent scan. URL strings alone can appear in a gate verdict without adding a network capability. Missing scans break comparisons."</p>
          <h3>"Why the first write moved"</h3>
          <p>"The CSS generator calls "<code>"fs::write"</code>" through an imported module. Pedant now follows that import, so the first match appears ten days before layout saving. "<a href="https://github.com/jostled-org/pedant/issues/90">"Pedant fix #90 ↗"</a></p>
          <a href="https://github.com/jostled-org/pedant">"Pedant ↗"</a>
          <a href="https://github.com/jostled-org/panes">"Panes ↗"</a>
          <a href="https://github.com/jostled-org/palette-core">"Palette-core ↗"</a>
        </div>
      </Modal>
    }
}

fn actions(app: RwSignal<Dashboard>) -> impl IntoView {
    let first = move || app.with(|a| a.index() == 0);
    let last = move || app.with(|a| a.index() + 1 == a.revisions().len());
    view! {
      <div class="actions">
        <button class="outline" id="previous" aria-label="Previous revision" disabled=first
          on:click=move|_|app.update(|a|a.go(a.index().saturating_sub(1)))>"←"</button>
        <button class="outline" id="next" aria-label="Next revision" disabled=last
          on:click=move|_|app.update(|a|a.go(a.index()+1))>"→"</button>
        <button class="outline" id="latest" disabled=last
          on:click=move|_|app.update(|a|a.go(a.revisions().len()-1))>"Latest"</button>
        <button id="reset" disabled=move||app.with(|a|a.first_write().is_none())
          on:click=move|_|app.update(Dashboard::trace)>"Trace file writes"</button>
      </div>
    }
}
