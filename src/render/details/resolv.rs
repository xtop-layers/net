//! Read `/etc/resolv.conf` from the layer process for resolver metadata.

use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub(crate) struct ResolvInfo {
    pub readable: bool,
    pub source: String,
    pub search: Vec<String>,
    pub options: Vec<String>,
}

pub(crate) fn load() -> ResolvInfo {
    let path = Path::new("/etc/resolv.conf");
    let target = fs::read_link(path)
        .ok()
        .map(|target| target.display().to_string());
    let source = match &target {
        Some(target) => format!("{} -> {}", path.display(), target),
        None => path.display().to_string(),
    };
    match fs::read_to_string(path) {
        Ok(text) => {
            let mut info = parse(&text);
            info.source = source;
            info
        }
        Err(_) => ResolvInfo {
            readable: false,
            source,
            ..Default::default()
        },
    }
}

pub(crate) fn parse(text: &str) -> ResolvInfo {
    let mut info = ResolvInfo {
        readable: true,
        ..Default::default()
    };
    for line in text.lines() {
        let line = line.split(['#', ';']).next().unwrap_or("").trim();
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("search" | "domain") => {
                info.search.extend(parts.map(ToString::to_string));
            }
            Some("options") => {
                info.options.extend(parts.map(ToString::to_string));
            }
            _ => {}
        }
    }
    info.search.sort();
    info.search.dedup();
    info.options.sort();
    info.options.dedup();
    info
}
