use crate::Dashboard;
use panes_widgets::{ControlError, Direction, Grid, Intent, Row, Widget};

pub struct GridState {
    widths: [f32; 3],
    cursor: Option<(u64, usize)>,
}

impl Default for GridState {
    fn default() -> Self {
        Self {
            widths: [170., 255., 55.],
            cursor: None,
        }
    }
}

impl GridState {
    fn with_rows<T>(
        &self,
        app: &Dashboard,
        render: impl FnOnce(Grid<'_>) -> Result<T, ControlError>,
    ) -> Result<T, ControlError> {
        let entries: Box<[_]> = app
            .visible()
            .map(|(id, f)| (id, f, f.line.to_string()))
            .collect();
        let cells: Box<[_]> = entries
            .iter()
            .map(|(_, f, n)| [f.cap.as_ref(), f.path.as_ref(), n.as_str()])
            .collect();
        let rows: Box<[_]> = entries
            .iter()
            .zip(cells.iter())
            .map(|((id, _, _), values)| Row::new(*id as u64, values))
            .collect();
        let mut grid = Grid::new(&rows, &self.widths)?;
        grid.scroll(0, rows.len() as f32, 1.);
        if let Some(key) = app.selected_id() {
            grid.select(key as u64);
            grid.focus(key as u64);
        }
        if let Some((_, col)) = self.cursor.filter(|(key, _)| grid.focus(*key)) {
            for _ in 0..col {
                grid.navigate(Direction::Right);
            }
        }
        render(grid)
    }

    pub fn widget(&self, app: &Dashboard) -> Result<Widget, ControlError> {
        self.with_rows(app, |grid| Ok(Widget::grid(1, "Source matches", &grid)))
    }

    pub fn apply(&mut self, app: &mut Dashboard, intent: Intent) -> Result<(), ControlError> {
        let (cursor, widths) = self.with_rows(app, |mut grid| {
            grid.apply(intent)?;
            if let Intent::Choose(id) = intent {
                grid.focus(id);
            }
            let widths = grid
                .widths()
                .try_into()
                .map_err(|_| ControlError::InvalidColumn)?;
            Ok((grid.focused_cell(), widths))
        })?;
        self.cursor = cursor;
        self.widths = widths;
        if let Intent::Choose(id) = intent {
            app.select(id as usize);
        }
        Ok(())
    }
}
