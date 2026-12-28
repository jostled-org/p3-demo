use p3_dashboard::{Dashboard, Dataset, Language};
use serde_json::{Value, json};

fn fixture() -> Value {
    let site = |line| {
        json!({
            "path":"src/save.rs", "line":line,"first":line,"lines":["save()"],
            "cap":"file_write","origin":"import","evidence":"save"
        })
    };
    let revision = |i, rows: Value| {
        json!({
            "hash":format!("{i:040x}"),"title":"save","date":"2026-03-22",
            "scan":{"rows":rows,"verdicts":[]}
        })
    };
    json!({
        "schema":1, "analyzer":"pedant 0.34.0",
        "sites":[site(5),site(7),{
            "path":"wasm-demo/www/app.js","line":2,"first":2,"lines":["performance.now()"],
            "cap":"system_time","origin":"code_site","evidence":"performance.now"
        }],
        "history":[revision(1,json!([2])),revision(2,json!([0,2])),revision(3,json!([2,1]))]
    })
}

fn load(data: Value) -> Result<Dashboard, p3_dashboard::DatasetError> {
    Dataset::parse(&data.to_string()).map(Dashboard::new)
}

#[test]
fn starts_at_the_first_write_and_follows_evidence_across_line_moves() {
    let mut app = load(fixture()).unwrap();
    assert_eq!(app.index(), 1);
    assert_eq!(app.selected().unwrap().line, 5);
    assert_eq!(app.delta("file_write"), Some(1));
    app.go(2);
    assert_eq!(app.selected().unwrap().line, 7);
    assert_eq!(app.delta("file_write"), Some(0));
}

#[test]
fn filters_intersect_and_empty_selections_never_leave_stale_source() {
    let mut app = load(fixture()).unwrap();
    app.trace();
    app.go(0);
    assert_eq!(app.visible().count(), 0);
    assert!(app.selected().is_none());
    assert_eq!(app.delta("file_write"), None);
    app.go(1);
    app.language(Language::JavaScript);
    assert!(app.selected().is_none());
    app.toggle("file_write");
    assert_eq!(app.selected().unwrap().cap.as_ref(), "system_time");
    app.clear();
    assert_eq!(app.visible().count(), 2);
    app.go(999);
    assert_eq!(app.index(), 1);
}

#[test]
fn a_failed_scan_has_no_count_and_breaks_comparisons() {
    let mut data = fixture();
    data["history"][1]["scan"] = Value::Null;
    let mut app = load(data).unwrap();
    app.go(1);
    assert!(app.total().is_none());
    assert!(app.selected().is_none());
    app.go(2);
    assert_eq!(app.delta("file_write"), None);
}

#[test]
fn malformed_or_empty_artifacts_are_rejected() {
    for (pointer, value) in [
        ("/schema", json!(2)),
        ("/history", json!([])),
        ("/history/0/scan/rows", json!([9])),
        ("/sites/0/path", json!("../env")),
        ("/sites/1/first", json!(20)),
        ("/history/0/hash", json!("bad")),
    ] {
        let mut data = fixture();
        *data.pointer_mut(pointer).unwrap() = value;
        assert!(Dataset::parse(&data.to_string()).is_err(), "{pointer}");
    }
}

#[test]
fn chart_tracks_real_counts_and_grid_tracks_selection() {
    use p3_dashboard::{GridState, chart, theme};
    use panes_charts::{Item, Value};
    use panes_widgets::Intent;
    let mut app = load(fixture()).unwrap();
    let palette = theme("tokyonight").unwrap();
    let scene = chart(&app, &palette, 620., 175.).unwrap();
    assert_eq!(
        scene.find(Item::Sample(0, 1.)).unwrap().value,
        Value::Known(1.)
    );
    let mut grid = GridState::default();
    assert_eq!(grid.widget(&app).unwrap().rows().count(), 2);
    grid.apply(&mut app, Intent::Choose(2)).unwrap();
    assert_eq!(
        app.selected().unwrap().path.as_ref(),
        "wasm-demo/www/app.js"
    );
    app.trace();
    assert_eq!(grid.widget(&app).unwrap().rows().count(), 1);
}

#[test]
fn chart_uses_whole_revision_labels() {
    let app = load(fixture()).unwrap();
    let palette = p3_dashboard::theme("github_light").unwrap();
    let scene = p3_dashboard::chart(&app, &palette, 640., 180.).unwrap();
    let labels: Vec<_> = scene
        .ticks
        .iter()
        .filter(|tick| tick.label.starts_with('#'))
        .map(|tick| tick.label.as_ref())
        .collect();
    assert_eq!(labels, ["#1", "#2", "#3"]);
}
