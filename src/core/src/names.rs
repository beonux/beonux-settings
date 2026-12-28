//! Who is asked for the address of a name such as `beonux.com`.
//!
//! The network's own server, usually the router, unless a person chooses
//! private lookups. Then one file sends every question to Cloudflare, over an
//! encrypted connection or not at all.

/// The file that is there while private lookups are on.
pub const FILE: &str = "/etc/systemd/resolved.conf.d/20-beonux-private.conf";

/// What it says. `~.` stands for every name, so the network's server is not
/// asked as well, and `yes` never falls back to a question in the clear.
pub const TEXT: &str = "\
# Written by System Settings, Privacy & security. Switch it off there.
[Resolve]
DNS=1.1.1.1#cloudflare-dns.com 1.0.0.1#cloudflare-dns.com 2606:4700:4700::1111#cloudflare-dns.com
Domains=~.
DNSOverTLS=yes
";

/// Asks for one name, not from memory, and gives up after five seconds. It is
/// a name of the company that is asked, so nobody else hears of it.
pub const TRIAL: [&str; 6] = [
    "5",
    "resolvectl",
    "query",
    "--cache=no",
    "--legend=no",
    "cloudflare-dns.com",
];

/// Whether private lookups stay on, when names were `found` `before` and
/// `after`. A computer that is offline finds none either way, and that says
/// nothing about the network.
///
/// # Errors
///
/// When the network lets no private question through.
pub fn stays(before: bool, after: bool) -> Result<(), String> {
    if before && !after {
        return Err("This network does not allow private lookups.".to_owned());
    }
    Ok(())
}

/// Whether the word for the helper asks for private lookups.
///
/// # Errors
///
/// When it is another word.
pub fn wanted(word: &str) -> Result<bool, String> {
    match word {
        "private" => Ok(true),
        "network" => Ok(false),
        _ => Err("Say who looks up names.".to_owned()),
    }
}

/// The word for the helper.
#[must_use]
pub fn word(private: bool) -> &'static str {
    if private {
        "private"
    } else {
        "network"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_helper_understands_the_app() {
        for private in [true, false] {
            assert_eq!(wanted(word(private)), Ok(private));
        }
        assert!(wanted("").is_err());
    }

    #[test]
    fn a_network_that_blocks_them_is_told_apart_from_no_network() {
        assert!(stays(true, false).unwrap_err().contains("network"));
        for (before, after) in [(true, true), (false, true), (false, false)] {
            assert_eq!(stays(before, after), Ok(()));
        }
        assert!(TRIAL.contains(&"--cache=no"));
    }

    #[test]
    fn no_question_goes_out_in_the_clear_or_to_a_second_company() {
        let servers = TEXT.lines().find_map(|l| l.strip_prefix("DNS=")).unwrap();
        let named = |s: &str| s.ends_with("#cloudflare-dns.com");
        assert!(servers.split(' ').all(named));
        assert!(TEXT.contains("\nDomains=~.\n") && TEXT.contains("\nDNSOverTLS=yes\n"));
    }
}
