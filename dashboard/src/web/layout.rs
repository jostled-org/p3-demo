use super::{app::Board, evidence, findings, timeline};
use leptos::{html, prelude::*};
use panes::{Layout, PaneError, ResolvedLayout, fixed, grow};
use panes_leptos::{AdaptiveCssPanels, Measure, ResolvedPanels, Viewport};
use std::sync::Arc;
use web_sys::{KeyboardEvent, PointerEvent};

pub(super) fn panels(board: Board) -> Result<AnyView, PaneError> {
    let narrow = Layout::build_col_gap(16., |c| {
        c.panel_with("history", fixed(286.));
        c.panel("categories");
    })?;
    let timeline_id = narrow.tree().panels_by_kind("history").first().copied();
    let wide = Layout::build_row_gap(16., |c| {
        c.panel_with("history", grow(2.2));
        c.panel_with("categories", grow(1.).min_width(300.));
    })?;
    let panel = move |id| match Some(id) == timeline_id {
        true => timeline::history(board).into_any(),
        false => timeline::categories(board.app).into_any(),
    };
    Ok(view! {
      <div class="top">
        <AdaptiveCssPanels breakpoints=[(0,narrow),(781,wide)] scope=1 panel=panel/>
      </div>
      {lower(board)?}
    }
    .into_any())
}

fn resolve(width: f32, height: f32, share: i32) -> Result<ResolvedLayout, PaneError> {
    let wide = window()
        .match_media("(min-width:1051px)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    let weights = [
        ("findings", grow(share as f32)),
        ("divider", fixed(16.)),
        ("source", grow((100 - share) as f32)),
    ];
    let layout = match wide {
        true => Layout::row_with(weights)?,
        false => Layout::col_with([
            ("findings", fixed(342.)),
            ("divider", fixed(16.)),
            ("source", grow(1.)),
        ])?,
    };
    layout.resolve(width, height)
}

fn lower(board: Board) -> Result<AnyView, PaneError> {
    let initial = resolve(1150., 445., 48)?;
    let left = initial
        .panels()
        .find(|p| p.kind == "findings")
        .map(|p| p.id);
    let divider = initial.panels().find(|p| p.kind == "divider").map(|p| p.id);
    let frame = RwSignal::new(Arc::new(initial));
    let size = RwSignal::new(Viewport::default());
    let share = RwSignal::new(48);
    let root = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        let v = size.get();
        if v.width <= 0. || v.height <= 0. {
            return;
        }
        match resolve(v.width, v.height, share.get()) {
            Ok(layout) => frame.set(Arc::new(layout)),
            Err(e) => board.error.set(e.to_string()),
        }
    });
    let panel = move |id| match Some(id) {
        key if key == left => findings::panel(board).into_any(),
        key if key == divider => splitter(share, root).into_any(),
        _ => evidence::panel(board.app).into_any(),
    };
    Ok(view!{
      <div class="lower" node_ref=root>
        <Measure on_resize=Callback::new(move|v|size.set(v))><ResolvedPanels frame=frame panel=panel/></Measure>
      </div>
    }.into_any())
}

fn splitter(share: RwSignal<i32>, root: NodeRef<html::Div>) -> impl IntoView {
    let handle = NodeRef::<html::Div>::new();
    let start = move |event: PointerEvent| {
        if let Some(node) = handle.get_untracked() {
            let _ = node.set_pointer_capture(event.pointer_id());
        }
    };
    let drag = move |event: PointerEvent| {
        let active = handle
            .get_untracked()
            .is_some_and(|n| n.has_pointer_capture(event.pointer_id()));
        if !active {
            return;
        }
        if let Some(node) = root.get_untracked() {
            let bounds = node.get_bounding_client_rect();
            let value = 100. * (f64::from(event.client_x()) - bounds.left()) / bounds.width();
            share.set((value.round() as i32).clamp(38, 62));
        }
    };
    let key = move |e: KeyboardEvent| {
        let current = share.get_untracked();
        let value = match e.key().as_str() {
            "ArrowLeft" => current - 2,
            "ArrowRight" => current + 2,
            "Home" => 38,
            "End" => 62,
            "Enter" => 48,
            _ => return,
        };
        e.prevent_default();
        share.set(value.clamp(38, 62));
    };
    view! {<div id="split" node_ref=handle tabindex="0" role="separator" aria-label="Findings pane width"
    aria-orientation="vertical" aria-valuemin="38" aria-valuemax="62" aria-valuenow=move||share.get()
    on:pointerdown=start on:pointermove=drag on:dblclick=move|_|share.set(48) on:keydown=key></div>}
}
