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
    fn no_question_goes_out_in_the_clear_or_to_a_second_company() {
        let servers = TEXT.lines().find_map(|l| l.strip_prefix("DNS=")).unwrap();
        let named = |s: &str| s.ends_with("#cloudflare-dns.com");
        assert!(servers.split(' ').all(named));
        assert!(TEXT.contains("\nDomains=~.\n") && TEXT.contains("\nDNSOverTLS=yes\n"));
    }
}
