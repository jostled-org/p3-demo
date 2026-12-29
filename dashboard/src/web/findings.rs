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

fn language_key(app: &Dashboard) -> u64 {
    match app.active_language() {
        Language::All => 1,
        Language::Rust => 2,
        Language::JavaScript => 3,
    }
}

fn language_tabs(app: &Dashboard) -> Result<Arc<Widget>, ControlError> {
    let labels = app
        .language_counts()
        .map(|counts| counts.map(|n| n.to_string()));
    let items = std::array::from_fn::<_, 3, _>(|i| {
        let count = labels.as_ref().map_or("—", |values| values[i].as_str());
        LANGUAGES[i].with_value(count)
    });
    let tabs = Choices::new(ChoiceMode::Tabs, &items, Some(language_key(app)))?;
    Ok(Arc::new(Widget::choices(2, "Language", &tabs)))
}

fn change_language(app: &mut Dashboard, event: ControlEvent) -> Result<(), ControlError> {
    let mut tabs = Choices::new(ChoiceMode::Tabs, &LANGUAGES, Some(language_key(app)))?;
    tabs.apply(event.intent, &event.text)?;
    app.language(match tabs.cursor() {
        Some(1) => Language::All,
        Some(2) => Language::Rust,
        Some(3) => Language::JavaScript,
        _ => return Err(ControlError::InvalidValue),
    });
    Ok(())
}

fn language(board: Board) -> Result<AnyView, ControlError> {
    let app = board.app;
    let tabs = RwSignal::new(app.with_untracked(language_tabs)?);
    Effect::new(move |_| match app.with(language_tabs) {
        Ok(next) => tabs.set(next),
        Err(e) => board.error.set(e.to_string()),
    });
    let action = Callback::new(move |event: ControlEvent| {
        if let Some(Err(err)) = app.try_update(|a| change_language(a, event)) {
            board.error.set(err.to_string());
        }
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
