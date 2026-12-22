use serde::Serialize;
use std::net::IpAddr;

#[derive(Debug, Clone, Serialize)]
pub struct NetInterface {
    pub name: String,
    pub ip: String,
    pub is_virtual: bool,
    pub priority: i32,
}

fn is_virtual_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    const KEYWORDS: &[&str] = &[
        "vethernet",
        "wsl",
        "hyper-v",
        "virtualbox",
        "vbox",
        "vmware",
        "vmnet",
        "docker",
        "tailscale",
        "wireguard",
        "zerotier",
        "hamachi",
        "radmin",
        "openvpn",
        "wintun",
        "tap-",
        "tun",
        "vpn",
        "bluetooth",
        "loopback",
        "npcap",
        "isatap",
        "teredo",
    ];
    KEYWORDS.iter().any(|k| lower.contains(k))
}

fn score_interface(name: &str, octets: [u8; 4], is_virtual: bool) -> i32 {
    let mut score = 0;
    let lower = name.to_lowercase();

    if is_virtual {
        score -= 100;
    }
    if lower.contains("wi-fi") || lower.contains("wifi") || lower.contains("wlan") || lower.contains("беспровод") {
        score += 40;
    } else if lower.contains("ethernet") || lower.contains("lan") {
        score += 30;
    }

    match octets {
        [192, 168, _, _] => score += 50,
        [10, _, _, _] => score += 35,
        [172, b, _, _] if (16..=31).contains(&b) => score += 20,
        _ => score += 5,
    }

    score
}

pub fn list_interfaces() -> Vec<NetInterface> {
    let mut out = Vec::new();

    if let Ok(ifaces) = local_ip_address::list_afinet_netifas() {
        for (name, ip) in ifaces {
            if let IpAddr::V4(v4) = ip {
                let octets = v4.octets();
                if v4.is_loopback() || v4.is_unspecified() || v4.is_link_local() || octets[0] == 169 && octets[1] == 254 {
                    continue;
                }
                let is_virtual = is_virtual_name(&name);
                let priority = score_interface(&name, octets, is_virtual);
                out.push(NetInterface {
                    name,
                    ip: v4.to_string(),
                    is_virtual,
                    priority,
                });
            }
        }
    }

    // Deduplicate by IP keeping highest priority entry
    out.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.ip.cmp(&b.ip)));
    let mut seen = std::collections::HashSet::new();
    out.retain(|item| seen.insert(item.ip.clone()));

    out
}

pub fn pick_default_ip(interfaces: &[NetInterface]) -> String {
    interfaces
        .first()
        .map(|i| i.ip.clone())
        .unwrap_or_else(|| "127.0.0.1".to_string())
}
