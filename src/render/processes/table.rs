use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{SceneNode, Size, TableNode, TableRow, ThemeColor};

use super::super::format;
use super::super::widgets::{cell, col, fg};
use super::ProcessRow;

pub(super) fn build(
    rows: &[ProcessRow],
    selected: Option<usize>,
    compact: bool,
    width: u16,
) -> SceneNode {
    let wide = !compact && width >= 110;
    let medium = !compact && width >= 84;
    let mut columns = vec![
        col("PID", Some(Size::Fixed(7)), Align::Right),
        col("NAME", None, Align::Left),
    ];
    if wide {
        columns.push(col("RX/s", Some(Size::Fixed(10)), Align::Right));
        columns.push(col("TX/s", Some(Size::Fixed(10)), Align::Right));
        columns.push(col("RX", Some(Size::Fixed(10)), Align::Right));
        columns.push(col("TX", Some(Size::Fixed(10)), Align::Right));
    } else if medium {
        columns.push(col("RX/s", Some(Size::Fixed(10)), Align::Right));
        columns.push(col("TX/s", Some(Size::Fixed(10)), Align::Right));
    }
    columns.push(col("TOTAL", Some(Size::Fixed(10)), Align::Right));
    if wide || medium {
        columns.push(col("SHARE", Some(Size::Fixed(6)), Align::Right));
    }
    let table_rows: Vec<TableRow> = rows
        .iter()
        .map(|row| {
            let mut cells = vec![cell(&row.pid.to_string(), None), cell(&row.name, None)];
            if wide || medium {
                cells.push(cell(&format::rate(row.rx_rate), fg(ThemeColor::Indexed(2))));
                cells.push(cell(&format::rate(row.tx_rate), fg(ThemeColor::Indexed(4))));
            }
            if wide {
                cells.push(cell(&format::bytes(row.rx), fg(ThemeColor::Indexed(2))));
                cells.push(cell(&format::bytes(row.tx), fg(ThemeColor::Indexed(4))));
            }
            cells.push(cell(&format::bytes(row.total), fg(ThemeColor::Accent)));
            if wide || medium {
                cells.push(cell(&format!("{:.1}%", row.share), None));
            }
            TableRow { cells }
        })
        .collect();
    SceneNode::Table(TableNode {
        columns,
        rows: table_rows,
        selected,
        style: None,
    })
}
