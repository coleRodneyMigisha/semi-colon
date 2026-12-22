//! Which of git's prompts are for github.com, decided from the host alone.
//!
//! The saved GitHub token is handed to git only when the prompt's address is exactly
//! `https://github.com` (with or without a user name or the default port). Anything else, such as
//! `https://github.com.example.org` or `https://evilgithub.com`, gets no answer from the sign-in.

#[derive(Debug, PartialEq, Eq)]
pub enum Ask {
    User,
    Password,
}

/// git asks `Username for 'https://github.com': ` and `Password for 'https://user@github.com': `.
pub fn classify(prompt: &str) -> Option<Ask> {
    let prompt = prompt.trim();
    let (ask, rest) = if let Some(rest) = prompt.strip_prefix("Username for '") {
        (Ask::User, rest)
    } else if let Some(rest) = prompt.strip_prefix("Password for '") {
        (Ask::Password, rest)
    } else {
        return None;
    };
    let end = rest.rfind('\'')?;
    if !rest[end + 1..].trim().trim_end_matches(':').is_empty() {
        return None;
    }
    is_github(&rest[..end]).then_some(ask)
}

/// True for `https://github.com`, `https://name@github.com`, `https://github.com:443` and the same
/// with a path after a slash. The host is compared whole, never as a prefix or a substring.
pub fn is_github(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    // a user name, if any, ends at the last '@'; the host is what follows
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let host = match host_port.split_once(':') {
        Some((host, "443")) => host,
        Some(_) => return false,
        None => host_port,
    };
    host.eq_ignore_ascii_case("github.com")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_github_prompts_are_answered() {
        assert_eq!(classify("Username for 'https://github.com': "), Some(Ask::User));
        assert_eq!(classify("Password for 'https://cole@github.com': "), Some(Ask::Password));
        assert_eq!(classify("  Password for 'https://GitHub.com:443/owner/repo.git': "), Some(Ask::Password));
    }

    #[test]
    fn look_alike_hosts_get_nothing() {
        for url in [
            "https://github.com.example.org",
            "https://github.com.example.org/owner/repo",
            "https://evilgithub.com",
            "https://github.co",
            "https://github.com@evil.example",
            "https://evil.example/github.com",
            "https://evil.example?github.com",
            "https://evil.example#github.com",
            "https://user@evil.example/github.com",
            "https://github.com:8443",
            "https://github.com.",
            "http://github.com",
            "https://api.github.com",
            "https://gist.github.com",
            "github.com",
            "",
        ] {
            assert!(!is_github(url), "{url}");
            assert_eq!(classify(&format!("Password for '{url}': ")), None, "{url}");
            assert_eq!(classify(&format!("Username for '{url}': ")), None, "{url}");
        }
    }

    #[test]
    fn other_prompts_get_nothing() {
        assert_eq!(classify("Enter passphrase for key '/home/me/.ssh/id_ed25519': "), None);
        assert_eq!(classify("Password for 'https://github.com' and more: "), None);
        assert_eq!(classify("Username for https://github.com: "), None);
        assert_eq!(classify("Password: "), None);
    }
}
