//! Route flags, default-route detection and address-family helpers.

pub(crate) fn route_flags(flags: u32) -> String {
    if flags == 0 {
        return "-".to_string();
    }
    let mut out = String::new();
    for (bit, label) in [
        (0x1, 'U'),
        (0x2, 'G'),
        (0x4, 'H'),
        (0x10, 'D'),
        (0x20, 'M'),
        (0x200, '!'),
        (0x400, 'S'),
    ] {
        if flags & bit != 0 {
            out.push(label);
        }
    }
    if out.is_empty() {
        format!("0x{flags:x}")
    } else {
        out
    }
}

pub(crate) fn is_default_route(destination: &str, prefix: Option<u8>) -> bool {
    let destination = destination.trim();
    if destination.eq_ignore_ascii_case("default") {
        return true;
    }
    let zero = matches!(destination, "0.0.0.0" | "::" | "0.0.0.0/0" | "::/0");
    zero && (prefix.is_none() || prefix == Some(0) || destination.contains("/0"))
}

pub(crate) fn route_family(destination: &str, gateway: &str) -> &'static str {
    if destination.contains(':') || gateway.contains(':') {
        "IPv6"
    } else {
        "IPv4"
    }
}
