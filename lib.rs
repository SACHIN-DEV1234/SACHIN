pub mod nft;
pub mod protocol;
pub mod server;

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub const MIN_TTL_SECS: u32 = 60;
pub const MAX_TTL_SECS: u32 = 24 * 60 * 60;
pub const MAX_BATCH: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Block { ip: IpAddr, ttl_secs: u32 },
    Unblock { ip: IpAddr },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ValidationError {
    BatchTooLarge(usize),
    TtlOutOfRange(u32),
    ForbiddenAddress { ip: IpAddr, reason: &'static str },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BatchTooLarge(n) => write!(f, "batch of {n} exceeds limit of {MAX_BATCH}"),
            Self::TtlOutOfRange(t) => write!(
                f, "ttl {t}s outside {MIN_TTL_SECS}..={MAX_TTL_SECS}"
            ),
            Self::ForbiddenAddress { ip, reason } => {
                write!(f, "refusing to block {ip}: {reason}")
            }
        }
    }
}

/// Returns the reason an address must never be blocked, or None if it is allowed.
pub fn forbidden_reason(ip: IpAddr) -> Option<&'static str> {
    match ip {
        IpAddr::V4(a) => v4_forbidden(a),
        IpAddr::V6(a) => v6_forbidden(a),
    }
}

fn v4_forbidden(a: Ipv4Addr) -> Option<&'static str> {
    if a.is_loopback() {
        Some("loopback")
    } else if a.is_unspecified() {
        Some("unspecified address")
    } else if a.is_private() {
        Some("private range (could block your LAN or router)")
    } else if a.is_link_local() {
        Some("link-local")
    } else if a.is_multicast() || a.is_broadcast() {
        Some("multicast or broadcast")
    } else {
        None
    }
}

fn v6_forbidden(a: Ipv6Addr) -> Option<&'static str> {
    let s = a.segments();
    if a.is_loopback() {
        Some("loopback")
    } else if a.is_unspecified() {
        Some("unspecified address")
    } else if a.is_multicast() {
        Some("multicast")
    } else if (s[0] & 0xffc0) == 0xfe80 {
        Some("link-local")
    } else if (s[0] & 0xfe00) == 0xfc00 {
        Some("unique-local (private)")
    } else {
        None
    }
}

pub fn validate(cmd: &Command) -> Result<(), ValidationError> {
    if let Command::Block { ip, ttl_secs } = cmd {
        if !(MIN_TTL_SECS..=MAX_TTL_SECS).contains(ttl_secs) {
            return Err(ValidationError::TtlOutOfRange(*ttl_secs));
        }
        if let Some(reason) = forbidden_reason(*ip) {
            return Err(ValidationError::ForbiddenAddress { ip: *ip, reason });
        }
    }
    Ok(())
}

pub fn validate_batch(cmds: &[Command]) -> Result<(), ValidationError> {
    if cmds.len() > MAX_BATCH {
        return Err(ValidationError::BatchTooLarge(cmds.len()));
    }
    cmds.iter().try_for_each(validate)
}

fn set_name(ip: IpAddr) -> &'static str {
    match ip {
        IpAddr::V4(_) => "blocked4",
        IpAddr::V6(_) => "blocked6",
    }
}

/// Builds the nft script for a batch. Call only after validate_batch succeeds.
pub fn to_nft_script(cmds: &[Command]) -> String {
    let mut out = String::new();
    for cmd in cmds {
        match cmd {
            Command::Block { ip, ttl_secs } => out.push_str(&format!(
                "add element inet guardian {} {{ {} timeout {}s }}\n",
                set_name(*ip), ip, ttl_secs
            )),
            Command::Unblock { ip } => out.push_str(&format!(
                "delete element inet guardian {} {{ {} }}\n",
                set_name(*ip), ip
            )),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr { s.parse().unwrap() }

    #[test]
    fn public_address_allowed() {
        let c = Command::Block { ip: ip("8.8.8.8"), ttl_secs: 3600 };
        assert!(validate(&c).is_ok());
    }

    #[test]
    fn private_and_loopback_refused() {
        for addr in ["10.0.0.1", "192.168.1.1", "127.0.0.1", "169.254.1.1", "fe80::1", "fd00::1", "::1"] {
            let c = Command::Block { ip: ip(addr), ttl_secs: 3600 };
            assert!(matches!(validate(&c), Err(ValidationError::ForbiddenAddress { .. })), "{addr}");
        }
    }

    #[test]
    fn ttl_bounds_enforced() {
        let short = Command::Block { ip: ip("8.8.8.8"), ttl_secs: 10 };
        let long = Command::Block { ip: ip("8.8.8.8"), ttl_secs: MAX_TTL_SECS + 1 };
        assert_eq!(validate(&short), Err(ValidationError::TtlOutOfRange(10)));
        assert!(validate(&long).is_err());
    }

    #[test]
    fn oversized_batch_refused() {
        let batch = vec![Command::Unblock { ip: ip("8.8.8.8") }; MAX_BATCH + 1];
        assert_eq!(validate_batch(&batch), Err(ValidationError::BatchTooLarge(MAX_BATCH + 1)));
    }

    #[test]
    fn script_uses_correct_sets_and_timeouts() {
        let cmds = vec![
            Command::Block { ip: ip("8.8.8.8"), ttl_secs: 3600 },
            Command::Block { ip: ip("2001:4860:4860::8888"), ttl_secs: 600 },
        ];
        let script = to_nft_script(&cmds);
        assert!(script.contains("add element inet guardian blocked4 { 8.8.8.8 timeout 3600s }"));
        assert!(script.contains("add element inet guardian blocked6 { 2001:4860:4860::8888 timeout 600s }"));
    }
}
