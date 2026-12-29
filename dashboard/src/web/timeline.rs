use super::app::Board;
use crate::{Dashboard, Language, chart};
use leptos::prelude::*;
use panes_charts::{ChartError, Input, Item, Scene};
use panes_leptos::{ChartEvent, ChartView, Surface, Viewport};
use std::sync::Arc;
use web_sys::KeyboardEvent;

pub(super) fn history(board: Board) -> impl IntoView {
    let app = board.app;
    let details = move || {
        app.with(|a| {
            format!(
                "{} · {} / {}",
                a.current().date,
                a.index() + 1,
                a.revisions().len()
            )
        })
    };
    let title = move || app.with(|a| a.current().title.to_string());
    let commit = move || {
        app.with(|a| {
            format!(
                "https://github.com/jostled-org/p3-demo/commit/{}",
                a.current().hash
            )
        })
    };
    view! {
      <section class="box" aria-labelledby="timeline-title">
        <div class="between head">
          <h2 id="timeline-title">"Findings by revision"</h2>
          <div class="flex"><span class="hint">{details}</span>
          <code id="revision">{move||app.with(|a|a.current().hash[..7].to_owned())}</code></div>
        </div>
        {timeline(board)}
        <div class="between footer">
          <span id="subject" title=title>{title}</span>
          <a id="commit" href=commit target="_blank" rel="noopener">"Commit ↗"</a>
        </div>
      </section>
    }
}

fn resolve(board: Board, size: Viewport) -> Result<Arc<Scene>, ChartError> {
    board
        .app
        .with(|app| {
            board
                .palette
                .with(|p| chart(app, p, size.width, size.height))
        })
        .map(Arc::new)
}

fn timeline(board: Board) -> Result<AnyView, ChartError> {
    let size = RwSignal::new(Viewport {
        width: 680.,
        height: 180.,
        density: 1.,
    });
    let scene = RwSignal::new(resolve(board, size.get_untracked())?);
    let hover = RwSignal::new(String::new());
    let resize = Callback::new(move |v| size.set(v));
    let key = move |event: KeyboardEvent| navigate(board.app, event);
    let inspect = Callback::new(move |e| match e {
        ChartEvent::Inspect {
            item: Item::Sample(_, x),
            input: Input::Pointer(_) | Input::Touch(_),
            ..
        } => board.app.update(|app| app.go(x as usize)),
        ChartEvent::Inspect { description, .. } => hover.set(description.into()),
        ChartEvent::Failure(msg) => board.error.set(msg),
        _ => hover.set(String::new()),
    });
    Effect::new(move |_| match resolve(board, size.get()) {
        Ok(next) => scene.set(next),
        Err(e) => board.error.set(e.to_string()),
    });
    Ok(view! {
      <div class="chart" on:keydown=key on:pointerleave=move|_|hover.set(String::new())>
        <ChartView scene=scene on_resize=resize surface=Surface::Svg on_event=inspect/>
      </div>
      <div class="readout muted">{move||match hover.get(){
          s if s.is_empty()=>"Commit order · select a bar or use the arrow keys".to_owned(),
          s=>s,
      }}</div>
    }
    .into_any())
}

fn navigate(app: RwSignal<Dashboard>, event: KeyboardEvent) {
    let index = app.with_untracked(|a| match event.key().as_str() {
        "ArrowLeft" => Some(a.index().saturating_sub(1)),
        "ArrowRight" => Some(a.index() + 1),
        "Home" => Some(0),
        "End" => Some(a.revisions().len() - 1),
        _ => None,
    });
    if let Some(i) = index {
        event.prevent_default();
        app.update(|a| a.go(i));
    }
}

fn baseline(a: &Dashboard) -> String {
    let previous = a.index().checked_sub(1).map(|i| &a.revisions()[i]);
    match (previous, a.total()) {
        (None, _) => "First revision · no comparison".into(),
        (Some(p), Some(n)) if p.scan.is_some() => format!(
            "Change since {} · {} → {n} findings",
            &p.hash[..7],
            p.scan.as_ref().map_or(0, |s| s.rows.len())
        ),
        _ => "Comparison unavailable".into(),
    }
}

pub(super) fn categories(app: RwSignal<Dashboard>) -> impl IntoView {
    let rows = app.with_untracked(|a| {
        a.categories
            .iter()
            .enumerate()
            .map(|(i, cap)| category(app, i, Arc::from(cap.as_ref())))
            .collect_view()
    });
    view! {
      <section class="box" id="breakdown">
        <div class="between head"><h2>"Capabilities"</h2>
           <button id="clear" hidden=move||app.with(|a|a.filter().is_none() && a.active_language()==Language::All)
             on:click=move|_|app.update(Dashboard::clear)>"Clear filter"</button>
        </div>
        <div id="categories">
          <div class="categories"><span>"Category"</span><span>"Hits"</span><span>"Δ"</span></div>
          {rows}
        </div>
        <div class="footer muted" id="baseline">{move||app.with(baseline)}</div>
      </section>
    }
}

fn category(app: RwSignal<Dashboard>, i: usize, name: Arc<str>) -> impl IntoView {
    let cap = StoredValue::new(name);
    let active = move || app.with(|a| a.filter() == Some(&cap.get_value()));
    let urls = move || cap.get_value().as_ref() == "network" && app.with(Dashboard::urls_only);
    let new = move || {
        app.with(|a| {
            a.current().scan.as_ref().is_some_and(|s| {
                s.introduced
                    .iter()
                    .any(|c| c.as_ref() == cap.get_value().as_ref())
            })
        })
    };
    let hits = move || {
        app.with(|a| {
            a.count(a.index(), &cap.get_value())
                .map_or_else(|| "—".to_owned(), |n| n.to_string())
        })
    };
    let delta = move || {
        app.with(|a| match a.delta(&cap.get_value()) {
            None | Some(0) => "—".to_owned(),
            Some(n) => format!("{n:+}"),
        })
    };
    view! {
      <button class="categories" data-cap=cap.get_value().to_string() style=format!("--series:var(--series-{})",i%8)
        aria-pressed=move||active().to_string() on:click=move|_|app.update(|a|a.toggle(&cap.get_value()))>
        <span class="key mono">{cap.get_value().to_string()}
          <span class="new" hidden=move||!new()>"New"</span>
          <span class="literal" hidden=move||!urls()>"URLs only"</span>
        </span>
        <span>{hits}</span><span class="delta">{delta}</span>
      </button>
    }
}
