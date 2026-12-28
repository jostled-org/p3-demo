use super::app::Board;
use crate::{Dashboard, GridState, Language};
use leptos::prelude::*;
use panes_leptos::{Control, ControlEvent};
use panes_widgets::{ChoiceMode, Choices, ControlError, Intent, Item, Widget};
use std::sync::Arc;

const LANGUAGES: [Item<'static>; 3] = [
    Item::new(1, "All"),
    Item::new(2, "Rust"),
    Item::new(3, "JavaScript"),
];

pub(super) fn panel(board: Board) -> impl IntoView {
    let app = board.app;
    let count = move || {
        app.with(|a| match a.total() {
            Some(n) => format!("{} of {n}", a.visible().count()),
            None => "Unavailable".to_owned(),
        })
    };
    view! {
      <section class="box" id="findings">
        <div class="head between">
          <div><h2>"Findings"</h2><small id="total" aria-live="polite">{count}</small></div>
          {language(board)}
        </div>
        <div class="row columns"><span>"Capability"</span><span>"File"</span><span>"Line"</span></div>
        {grid(board)}
      </section>
    }
}

fn language(board: Board) -> Result<AnyView, ControlError> {
    let app = board.app;
    let choices = RwSignal::new(Choices::new(ChoiceMode::Tabs, &LANGUAGES, Some(1))?);
    Effect::new(move |_| {
        let key = app.with(|a| match a.active_language() {
            Language::All => 1,
            Language::Rust => 2,
            Language::JavaScript => 3,
        });
        if choices.with_untracked(|c| c.selected()) != Some(key) {
            choices.update(|c| {
                c.choose(key);
            });
        }
    });
    let tabs =
        Signal::derive(move || choices.with(|c| Arc::new(Widget::choices(2, "Language", c))));
    let action = Callback::new(move |event: ControlEvent| {
        choices.update(|c| {
            if let Err(e) = c.apply(event.intent, &event.text) {
                board.error.set(e.to_string());
            }
        });
        let language = match event.intent {
            Intent::Choose(1) => Language::All,
            Intent::Choose(2) => Language::Rust,
            Intent::Choose(3) => Language::JavaScript,
            _ => return,
        };
        app.update(|a| a.language(language));
    });
    Ok(view! {<div class="toolbar"><Control view=tabs on_action=action/></div>}.into_any())
}

fn grid(board: Board) -> Result<AnyView, ControlError> {
    let app = board.app;
    let state = StoredValue::new(GridState::default());
    let build = move || app.with(|a| state.with_value(|s| s.widget(a).map(Arc::new)));
    let rows = RwSignal::new(build()?);
    Effect::new(move |_| match build() {
        Ok(next) => rows.set(next),
        Err(e) => board.error.set(e.to_string()),
    });
    let action = Callback::new(move |event: ControlEvent| {
        let result = app.try_update(|a| state.try_update_value(|s| s.apply(a, event.intent)));
        if let Some(Err(err)) = result.flatten() {
            board.error.set(err.to_string());
        }
        if matches!(event.intent, Intent::Choose(_)) {
            reveal_source();
        }
    });
    Ok(view! {
      <div id="list">
        <Control view=rows on_action=action/>
        {move||app.with(empty)}
      </div>
    }
    .into_any())
}

fn empty(app: &Dashboard) -> Option<impl IntoView + use<>> {
    if app.selected().is_some() {
        return None;
    }
    let message = match app.total() {
        None => "The scan for this revision is unavailable.",
        Some(0) => "No capabilities matched at this revision.",
        Some(_) => "No matches for these filters. Clear the filter or choose another revision.",
    };
    Some(view! {<p class="empty">{message}</p>})
}

fn reveal_source() {
    let narrow = window()
        .match_media("(max-width:1050px)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    if let Some(node) = document().get_element_by_id("evidence").filter(|_| narrow) {
        node.scroll_into_view();
    }
}
