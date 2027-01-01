use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{Size, TableColumn, TableRow, ThemeColor};

use crate::extra::ConnectionRow;

use super::super::super::widgets::{cell, col, fg};

pub(super) fn columns() -> Vec<TableColumn> {
    vec![
        col("PROTO", Some(Size::Fixed(5)), Align::Left),
        col("LOCAL", None, Align::Left),
        col("REMOTE", None, Align::Left),
        col("STATE", Some(Size::Fixed(12)), Align::Left),
        col("UID", Some(Size::Fixed(6)), Align::Right),
    ]
}

pub(super) fn rows(data: &[ConnectionRow]) -> Vec<TableRow> {
    let mut sorted: Vec<_> = data.iter().collect();
    sorted.sort_by_key(|row| {
        let rank = if row.state.eq_ignore_ascii_case("listen") {
            0
        } else if row.state.eq_ignore_ascii_case("established") {
            1
        } else {
            2
        };
        (rank, row.protocol.clone(), row.local.clone())
    });
    sorted
        .into_iter()
        .take(40)
        .map(|row| {
            let style = if row.state.eq_ignore_ascii_case("listen") {
                fg(ThemeColor::Accent)
            } else {
                None
            };
            TableRow {
                cells: vec![
                    cell(&row.protocol, style.clone()),
                    cell(&row.local, style.clone()),
                    cell(&row.remote, style.clone()),
                    cell(&row.state, style),
                    cell(
                        &row.uid
                            .map(|uid| uid.to_string())
                            .unwrap_or_else(|| "-".into()),
                        None,
                    ),
                ],
            }
        })
        .collect()
}
