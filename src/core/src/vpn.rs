//! VPN: turn a WireGuard file into the two files systemd-networkd reads.
//!
//! The kernel and systemd do the work, so no program is added. A file from a
//! provider is not trusted: every value is read as what it should be and written
//! again, and a file that wants to run commands is refused.

use std::fmt::Write as _;
use std::net::IpAddr;

/// The folder of the files.
pub const FOLDER: &str = "/etc/systemd/network";

/// How our files begin.
const FILE: &str = "50-beonux-";

/// How the name of every VPN device begins.
const DEVICE: &str = "vpn-";

/// Marks the packets of the VPN itself, which must not go through it.
const MARK: u32 = 0x8eef;

/// One computer at the other end.
#[derive(Debug, Default, PartialEq)]
struct Peer {
    key: String,
    shared: Option<String>,
    allowed: Vec<String>,
    endpoint: Option<String>,
    alive: Option<u16>,
}

/// What a WireGuard file says.
#[derive(Debug, Default, PartialEq)]
pub struct Tunnel {
    key: String,
    addresses: Vec<String>,
    servers: Vec<String>,
    size: Option<u16>,
    port: Option<u16>,
    peers: Vec<Peer>,
}

/// A key is 32 bytes in base64.
fn key(text: &str) -> Result<String, String> {
    let body = text.strip_suffix('=').unwrap_or_default();
    let letter = |c: char| c.is_ascii_alphanumeric() || c == '+' || c == '/';
    if body.len() == 43 && body.chars().all(letter) {
        return Ok(text.to_owned());
    }
    Err("A key in it is damaged.".to_owned())
}

fn number(text: &str) -> Result<u16, String> {
    let wrong = |_| format!("“{text}” is not a number that fits.");
    text.parse().map_err(wrong)
}

/// One address with the length of its network. Without a length it is the address alone.
fn network(text: &str) -> Option<String> {
    let (address, length) = text
        .split_once('/')
        .map_or((text, None), |(a, l)| (a, Some(l)));
    let address: IpAddr = address.parse().ok()?;
    let most = if address.is_ipv4() { 32 } else { 128 };
    let length = length.map_or(Some(most), |l| l.parse::<u8>().ok())?;
    (length <= most).then(|| format!("{address}/{length}"))
}

/// Addresses with commas between them, each with the length of its network.
fn networks(text: &str) -> Result<Vec<String>, String> {
    let parts = text.split(',').map(str::trim).filter(|p| !p.is_empty());
    let wrong = |part| format!("“{part}” is not an address.");
    parts.map(|p| network(p).ok_or_else(|| wrong(p))).collect()
}

/// The servers that know the names of computers. Names of networks may stand here too, and are left out.
fn servers(text: &str) -> Vec<String> {
    let all = text
        .split(',')
        .filter_map(|s| s.trim().parse::<IpAddr>().ok());
    all.map(|a| a.to_string()).collect()
}

/// Keep a value that was read. A later one takes its place.
fn keep<T>(place: &mut T, read: Result<T, String>) -> Result<(), String> {
    *place = read?;
    Ok(())
}

/// Add to a list what was read. The same name may stand in a file several times.
fn add(list: &mut Vec<String>, read: Result<Vec<String>, String>) -> Result<(), String> {
    list.extend(read?);
    Ok(())
}

/// Whether this is a name, or an address of the newer kind in its brackets.
fn is_host(text: &str) -> bool {
    let letter = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    match text.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        Some(address) => address.parse::<std::net::Ipv6Addr>().is_ok(),
        None => !text.is_empty() && text.chars().all(letter),
    }
}

/// A name or an address, and a port.
fn endpoint(text: &str) -> Result<String, String> {
    let wrong = || format!("“{text}” is not the address of a server.");
    let (host, port) = text.rsplit_once(':').ok_or_else(wrong)?;
    let port = port.parse::<u16>().ok().filter(|p| *p > 0);
    port.filter(|_| is_host(host))
        .map(|p| format!("{host}:{p}"))
        .ok_or_else(wrong)
}

impl Tunnel {
    fn own(&mut self, name: &str, value: &str) -> Result<(), String> {
        match name {
            "privatekey" => keep(&mut self.key, key(value)),
            "address" => add(&mut self.addresses, networks(value)),
            "dns" => add(&mut self.servers, Ok(servers(value))),
            "mtu" => keep(&mut self.size, number(value).map(Some)),
            "listenport" => keep(&mut self.port, number(value).map(Some)),
            "preup" | "postup" | "predown" | "postdown" => {
                Err("It wants to run commands on this computer, so it is refused.".into())
            }
            _ => Ok(()),
        }
    }

    /// Whether nothing is missing that a tunnel needs.
    fn is_complete(&self) -> bool {
        let own = !self.key.is_empty() && !self.addresses.is_empty();
        own && !self.peers.is_empty() && self.peers.iter().all(|p| !p.key.is_empty())
    }
}

impl Peer {
    fn own(&mut self, name: &str, value: &str) -> Result<(), String> {
        match name {
            "publickey" => keep(&mut self.key, key(value)),
            "presharedkey" => keep(&mut self.shared, key(value).map(Some)),
            "allowedips" => add(&mut self.allowed, networks(value)),
            "endpoint" => keep(&mut self.endpoint, endpoint(value).map(Some)),
            "persistentkeepalive" if value != "off" => {
                keep(&mut self.alive, number(value).map(Some))
            }
            _ => Ok(()),
        }
    }
}

/// Read a WireGuard file.
pub fn read(text: &str) -> Result<Tunnel, String> {
    let mut tunnel = Tunnel::default();
    let mut section = String::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            section = line.to_lowercase();
            if section == "[peer]" {
                tunnel.peers.push(Peer::default());
            }
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let (name, value) = (name.trim().to_lowercase(), value.trim());
        match (section.as_str(), tunnel.peers.last_mut()) {
            ("[interface]", _) => tunnel.own(&name, value)?,
            ("[peer]", Some(peer)) => peer.own(&name, value)?,
            _ => {}
        }
    }
    if tunnel.is_complete() {
        return Ok(tunnel);
    }
    Err("This is not a complete WireGuard file.".to_owned())
}

/// The name of the device for a VPN. A device has at most 15 letters.
pub fn device(name: &str) -> Result<String, String> {
    let letters = name.to_lowercase();
    let letters = letters.chars().filter(char::is_ascii_alphanumeric);
    let short: String = letters.take(15 - DEVICE.len()).collect();
    if short.is_empty() {
        return Err("Give it a name with letters or numbers.".to_owned());
    }
    Ok(format!("{DEVICE}{short}"))
}

/// Whether this is the name of one of our devices. Root asks before it touches a file.
pub fn ours(device: &str) -> bool {
    let rest = device.strip_prefix(DEVICE).unwrap_or_default();
    let letter = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    !rest.is_empty() && device.len() <= 15 && rest.chars().all(letter)
}

/// The paths of the two files of a device: the one with the keys, and the one anybody may read.
pub fn files(device: &str) -> [String; 2] {
    ["netdev", "network"].map(|kind| format!("{FOLDER}/{FILE}{device}.{kind}"))
}

/// The device a file in [`FOLDER`] is about, if it is one of ours.
pub fn device_of(file: &str) -> Option<&str> {
    let device = file.strip_prefix(FILE)?.strip_suffix(".network")?;
    ours(device).then_some(device)
}

/// The name a person gave, from the file anybody may read.
pub fn title(network: &str) -> Option<&str> {
    network
        .lines()
        .find_map(|line| line.strip_prefix("# Name: "))
}

impl Tunnel {
    /// The file that makes the device. It holds the keys.
    pub fn netdev(&self, device: &str) -> String {
        // The routes are in a table of their own, which the packets of the VPN itself skip.
        let mut out = format!(
            "[NetDev]\nName={device}\nKind=wireguard\n{}\n[WireGuard]\nPrivateKey={}\nFirewallMark={MARK}\nRouteTable={MARK}\n",
            self.size.map(|n| format!("MTUBytes={n}\n")).unwrap_or_default(),
            self.key
        );
        if let Some(port) = self.port {
            let _ = writeln!(out, "ListenPort={port}");
        }
        for peer in &self.peers {
            let _ = write!(out, "\n[WireGuardPeer]\nPublicKey={}\n", peer.key);
            let mut line = |name: &str, value: Option<String>| {
                if let Some(value) = value {
                    let _ = writeln!(out, "{name}={value}");
                }
            };
            line("PresharedKey", peer.shared.clone());
            line("Endpoint", peer.endpoint.clone());
            line("PersistentKeepalive", peer.alive.map(|n| n.to_string()));
            for network in &peer.allowed {
                line("AllowedIPs", Some(network.clone()));
            }
        }
        out
    }

    /// The file that gives the device its addresses. It waits until someone connects.
    pub fn network(&self, device: &str, title: &str) -> String {
        let title: String = title.chars().filter(|c| !c.is_control()).collect();
        let mut out = format!(
            "# Name: {title}\n[Match]\nName={device}\n\n[Link]\nActivationPolicy=manual\nRequiredForOnline=no\n\n[Network]\n"
        );
        for address in &self.addresses {
            let _ = writeln!(out, "Address={address}");
        }
        for server in &self.servers {
            let _ = writeln!(out, "DNS={server}");
        }
        // With servers of its own, every question goes through the VPN and none beside it.
        // The VPN encrypts them, so they need no encryption of their own (`names`).
        if !self.servers.is_empty() {
            out.push_str("Domains=~.\nDNSDefaultRoute=yes\nDNSOverTLS=no\n");
        }
        let _ = write!(
            out,
            "\n[RoutingPolicyRule]\nTable=main\nSuppressPrefixLength=0\nPriority=32000\nFamily=both\n\
            \n[RoutingPolicyRule]\nFirewallMark={MARK}\nInvertRule=yes\nTable={MARK}\nPriority=32001\nFamily=both\n"
        );
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "[Interface]\r\nPrivateKey = yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=\nAddress = 10.8.0.2/24, fd00::2/64\n\
        DNS = 10.8.0.1, office.example\nMTU = 1420\n\n[Peer] \n# the office\nPublicKey = xTIBA5rboUvnH4htodjb6e697QjLERt1NAB4mZqp8Dg=\n\
        AllowedIPs = 0.0.0.0/0, ::/0\nEndpoint = vpn.example.com:51820\nPersistentKeepalive = 25\n";

    #[test]
    fn a_file_becomes_what_networkd_reads() {
        let tunnel = read(FILE).unwrap();
        let netdev = tunnel.netdev("vpn-office");
        for line in [
            "Name=vpn-office",
            "MTUBytes=1420",
            "PrivateKey=yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=",
            "Endpoint=vpn.example.com:51820",
            "AllowedIPs=0.0.0.0/0",
            "AllowedIPs=::/0",
            "PersistentKeepalive=25",
        ] {
            assert!(netdev.lines().any(|l| l == line), "{line}\n{netdev}");
        }
        let network = tunnel.network("vpn-office", "Office\nAddress=1.2.3.4/5");
        assert!(network.contains("Address=10.8.0.2/24\nAddress=fd00::2/64\nDNS=10.8.0.1\n"));
        assert!(
            network.contains("\nDNSOverTLS=no\n"),
            "also with private lookups on"
        );
        assert_eq!(title(&network), Some("OfficeAddress=1.2.3.4/5"));
        assert!(!network.contains("yAnz5TF"), "anybody may read this file");
    }

    #[test]
    fn a_file_that_runs_commands_or_is_damaged_is_refused() {
        let with = |old: &str, new: &str| read(&FILE.replace(old, new)).unwrap_err();
        assert!(with("MTU = 1420", "PostUp = rm -rf /").contains("commands"));
        assert!(with("3fBmk=", "3f").contains("key"));
        assert!(with("/24", "/33").contains("not an address"));
        assert!(with("1420", "70000").contains("number"));
        for server in ["vpn.example.com", ":51820", "a b:1", "[::x]:1", "a:0"] {
            assert!(
                with("vpn.example.com:51820", server).contains("server"),
                "{server}"
            );
        }
        assert!(with("PublicKey", "Other").contains("complete"));
        for text in ["", "[Interface]\n", "client\ndev tun\n"] {
            assert!(read(text).unwrap_err().contains("complete"));
        }
    }

    #[test]
    fn only_our_own_devices_and_files_are_touched() {
        assert_eq!(device("Office, Paris 2026!").unwrap(), "vpn-officeparis");
        assert!(ours(&device("Büro").unwrap()));
        assert!(device("…").is_err());
        for name in [
            "eth0",
            "vpn-",
            "vpn-../../x",
            "vpn-A",
            "vpn-aaaaaaaaaaaaaaa",
        ] {
            assert!(!ours(name), "{name}");
        }
        assert_eq!(
            device_of("50-beonux-vpn-office.network"),
            Some("vpn-office")
        );
        assert_eq!(device_of("50-beonux-vpn-office.netdev"), None);
        assert_eq!(device_of("20-wired.network"), None);
    }
}
