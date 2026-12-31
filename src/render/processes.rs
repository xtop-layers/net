//! Network processes panel.

use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{SceneNode, Size, TableNode, TableRow, ThemeColor};
use xtop_layer_api::LayerTheme;

use super::format;
pub(crate) use super::process_list::rows;
use super::widgets::{cell, col, empty_text, fg, panel};

#[derive(Clone, Debug)]
pub(crate) struct ProcessRow {
    pub pid: u32,
    pub name: String,
    pub rx: u64,
    pub tx: u64,
    pub total: u64,
}

pub(crate) fn node(
    rows: &[ProcessRow],
    selected: Option<usize>,
    _theme: &LayerTheme,
    compact: bool,
    width: u16,
) -> SceneNode {
    if rows.is_empty() {
        return panel(
            "Network processes (0)".to_string(),
            empty_text("No per-process TCP network data in this sample"),
        );
    }
    let total: u64 = rows.iter().map(|row| row.total).sum();
    let wide = !compact && width >= 100;
    let mut columns = vec![
        col("PID", Some(Size::Fixed(7)), Align::Right),
        col("NAME", None, Align::Left),
    ];
    if wide {
        columns.push(col("RX", Some(Size::Fixed(10)), Align::Right));
        columns.push(col("TX", Some(Size::Fixed(10)), Align::Right));
    }
    columns.push(col("TOTAL", Some(Size::Fixed(10)), Align::Right));
    if wide {
        columns.push(col("SHARE", Some(Size::Fixed(6)), Align::Right));
    }
    let table_rows: Vec<TableRow> = rows
        .iter()
        .map(|row| {
            let mut cells = vec![cell(&row.pid.to_string(), None), cell(&row.name, None)];
            if wide {
                cells.push(cell(&format::bytes(row.rx), fg(ThemeColor::Indexed(2))));
                cells.push(cell(&format::bytes(row.tx), fg(ThemeColor::Indexed(4))));
            }
            cells.push(cell(&format::bytes(row.total), fg(ThemeColor::Accent)));
            if wide {
                let share = if total > 0 {
                    row.total as f64 * 100.0 / total as f64
                } else {
                    0.0
                };
                cells.push(cell(&format!("{share:.1}%"), None));
            }
            TableRow { cells }
        })
        .collect();
    panel(
        format!("Network processes ({})", rows.len()),
        SceneNode::Table(TableNode {
            columns,
            rows: table_rows,
            selected,
            style: None,
        }),
    )
}
