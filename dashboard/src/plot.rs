use crate::Dashboard;
use palette_core::{PaletteError, ResolvedPalette, contrast::ContrastLevel};
use panes::Rect;
use panes_charts::{
    Axis, Chart, ChartError, DefaultLabels, Kind, Sample, Scene, Series, Shape, Stack, Theme,
};

pub fn theme(id: &str) -> Result<ResolvedPalette, PaletteError> {
    Ok(palette_core::load_preset(id)?.resolve_with_contrast(ContrastLevel::AaNormal))
}

pub fn chart_theme(p: &ResolvedPalette) -> Theme {
    let ansi = &p.terminal;
    Theme {
        background: p.base.background.into(),
        text: p.base.foreground.into(),
        grid: p.base.background_highlight.into(),
        emphasis: p.base.foreground.into(),
        alert: p.semantic.error.into(),
        series: [
            p.semantic.success.into(),
            ansi.blue.into(),
            ansi.magenta.into(),
            ansi.yellow.into(),
            ansi.cyan.into(),
            ansi.red.into(),
            ansi.green.into(),
            p.semantic.info.into(),
        ],
    }
}

fn samples(app: &Dashboard, cap: &str) -> Box<[Sample]> {
    (0..app.revisions().len())
        .map(|i| match app.count(i, cap) {
            Some(n) => Sample::new(i as f64, n as f64),
            None => Sample::gap(i as f64),
        })
        .collect()
}

pub fn chart(app: &Dashboard, p: &ResolvedPalette, w: f32, h: f32) -> Result<Scene, ChartError> {
    let history: Box<[_]> = app.categories.iter().map(|cap| samples(app, cap)).collect();
    let series: Box<[_]> = app
        .categories
        .iter()
        .zip(history.iter())
        .enumerate()
        .rev()
        .map(|(i, (cap, s))| Series::new(i as u64, cap, s))
        .collect();
    let mut chart = Chart::new(
        "Commit order",
        Kind::Stacked {
            style: Stack::Bars,
            percent: false,
        },
        &series,
    );
    let revisions: Box<[_]> = (1..=app.revisions().len())
        .map(|i| format!("#{i}"))
        .collect();
    let labels: Box<[_]> = revisions.iter().map(String::as_str).collect();
    chart.axis = Axis::Categories(&labels);
    chart.legend = false;
    chart.theme = chart_theme(p);
    for (i, cap) in app.categories.iter().take(8).enumerate() {
        if app.filter().is_some_and(|f| f != cap.as_ref()) {
            chart.theme.series[i] = std::array::from_fn(|j| {
                chart.theme.series[i][j] / 3 + chart.theme.background[j] / 3 * 2
            });
        }
    }
    let mut scene = chart.resolve(Rect { x: 0., y: 0., w, h }, &DefaultLabels)?;
    emphasize_revision(&mut scene, app.index());
    Ok(scene)
}

fn emphasize_revision(scene: &mut Scene, index: usize) {
    let x = scene.project(index as f64, 0.).x;
    let background = scene.theme.background;
    for mark in &mut scene.marks {
        if matches!(mark.shape, Shape::Box(rect) if x < rect.x || x > rect.x + rect.w) {
            mark.color = std::array::from_fn(|j| {
                ((u16::from(mark.color[j]) * 2 + u16::from(background[j])) / 3) as u8
            });
        }
    }
    scene.marks.push(panes_charts::Mark {
        clip: scene.bounds,
        shape: Shape::Dot(panes_charts::Point::new(x, scene.plot.y - 6.), 3.),
        color: scene.theme.text,
    });
}
