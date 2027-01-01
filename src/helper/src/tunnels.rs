//! The VPNs of this computer, as files that only root and the network service may read.

use std::fs;

use beonux_settings_core::troubles::step_after;
use beonux_settings_core::vpn;

use crate::host::{is_trouble, Done, Host};

/// Add a VPN from the file that the caller sent.
pub fn add_vpn(host: &Host, name: &str) -> Done {
    let tunnel = vpn::read(&host.piped()?)?;
    let device = vpn::device(name)?;
    let [secret, open] = vpn::files(&device);
    let _alone = host.alone()?;
    if host.at(&open).exists() {
        return Err("There is a VPN with this name already.".to_owned());
    }
    // systemd-networkd has to read the keys, and nobody else may.
    let group = network_group(host).ok_or("The network service is not on this computer.")?;
    let saved = fs::create_dir_all(host.at(vpn::FOLDER))
        .and_then(|()| host.write(&secret, &tunnel.netdev(&device), 0o640, group))
        .and_then(|()| host.write(&open, &tunnel.network(&device, name), 0o644, host.owner.1));
    if let Err(e) = saved {
        let _ = remove_files(host, &device);
        return Err(format!("It was not saved. {}", step_after(&e)));
    }
    host.run("networkctl", &["reload"], "")
}

/// The number of the group of systemd-networkd.
fn network_group(host: &Host) -> Option<u32> {
    let groups = host.text("/etc/group");
    let mut lines = groups.lines();
    let line = lines.find_map(|line| line.strip_prefix("systemd-network:x:"))?;
    line.split_once(':')?.0.parse().ok()
}

fn remove_files(host: &Host, device: &str) -> Done {
    for file in vpn::files(device) {
        match fs::remove_file(host.at(&file)) {
            Err(e) if is_trouble(&e) => {
                return Err(format!("It was not removed. {}", step_after(&e)));
            }
            _ => {}
        }
    }
    Ok(())
}

fn known(host: &Host, device: &str) -> Done {
    if vpn::ours(device) && host.at(&vpn::files(device)[1]).exists() {
        return Ok(());
    }
    Err("There is no such VPN.".to_owned())
}

/// Take a VPN away.
pub fn remove_vpn(host: &Host, device: &str) -> Done {
    let _alone = host.alone()?;
    known(host, device)?;
    remove_files(host, device)?;
    host.run("networkctl", &["reload"], "")?;
    // The device stays when its file goes.
    if host.at("/sys/class/net").join(device).exists() {
        host.run("networkctl", &["delete", device], "")?;
    }
    Ok(())
}

/// Join a VPN, or leave it.
pub fn switch_vpn(host: &Host, device: &str, way: &str) -> Done {
    known(host, device)?;
    match way {
        "up" | "down" => host.run("networkctl", &[way, device], ""),
        _ => Err("Say up or down.".to_owned()),
    }
}
