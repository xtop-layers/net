use crate::render::format;

use super::super::args::Options;
use super::super::sample::{self, ProcessSample};

pub(crate) fn processes(options: &Options) -> Result<String, String> {
    let limit = options.limit.unwrap_or(10);
    let sort = options.sort.as_deref().unwrap_or("total");
    let rows = sample::processes(limit, sort)?;
    if options.json {
        let payload = serde_json::json!({ "processes": rows, "limit": limit, "sort": sort });
        return Ok(format!(
            "{}\n",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        ));
    }
    Ok(render_text(&rows, sort))
}

fn render_text(rows: &[ProcessSample], sort: &str) -> String {
    if rows.is_empty() {
        return "No processes with TCP network usage found.\n".to_string();
    }
    let mut headers = vec!["PID", "NAME", "RX", "TX", "TOTAL", "SOCKETS"];
    let mut table_rows: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            vec![
                row.pid.to_string(),
                row.name.clone(),
                format::bytes(row.rx_bytes),
                format::bytes(row.tx_bytes),
                format::bytes(row.total_bytes),
                row.tcp_sockets.to_string(),
            ]
        })
        .collect();
    headers.push("");
    table_rows = table_rows
        .into_iter()
        .map(|mut row| {
            row.push(String::new());
            row
        })
        .collect();
    let widths: Vec<usize> = headers
        .iter()
        .enumerate()
        .map(|(index, header)| {
            table_rows
                .iter()
                .map(|row| row[index].chars().count())
                .chain(std::iter::once(header.chars().count()))
                .max()
                .unwrap_or(0)
        })
        .collect();
    let mut out = format!("sorted by {sort}\n");
    out.push_str(&format_row(
        &headers.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        &widths,
    ));
    for row in &table_rows {
        out.push_str(&format_row(row, &widths));
    }
    out
}

fn format_row(row: &[String], widths: &[usize]) -> String {
    let cells: Vec<String> = row
        .iter()
        .zip(widths)
        .map(|(cell, width)| format!("{cell:<width$}"))
        .collect();
    format!("{}\n", cells.join("  ").trim_end())
}
