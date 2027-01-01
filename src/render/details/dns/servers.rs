use std::collections::HashMap;
use std::net::IpAddr;

pub(super) struct Groups {
    pub v4: Vec<String>,
    pub v6: Vec<String>,
    pub private: usize,
    pub duplicates: usize,
}

pub(super) fn classify(servers: &[String]) -> Groups {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for server in servers {
        *counts.entry(server.as_str()).or_default() += 1;
    }
    let mut unique: Vec<&str> = Vec::new();
    for server in servers {
        if !unique.contains(&server.as_str()) {
            unique.push(server.as_str());
        }
    }
    let mut groups = Groups {
        v4: Vec::new(),
        v6: Vec::new(),
        private: 0,
        duplicates: 0,
    };
    for server in unique {
        let duplicate = counts.get(server).copied().unwrap_or(0) > 1;
        if duplicate {
            groups.duplicates += 1;
        }
        match server.parse::<IpAddr>() {
            Ok(ip) => {
                let private = is_private(ip);
                if private {
                    groups.private += 1;
                }
                let mut marks = Vec::new();
                if duplicate {
                    marks.push("dup");
                }
                if private {
                    marks.push("priv");
                }
                let label = if marks.is_empty() {
                    server.to_string()
                } else {
                    format!("{server}({})", marks.join(","))
                };
                if ip.is_ipv4() {
                    groups.v4.push(label);
                } else {
                    groups.v6.push(label);
                }
            }
            Err(_) => groups.v4.push(format!("{server}(invalid)")),
        }
    }
    groups
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        IpAddr::V6(ip) => {
            ip.is_loopback()
                || (ip.segments()[0] & 0xfe00) == 0xfc00
                || (ip.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}
