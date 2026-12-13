use std::net::IpAddr;

use crate::Command;

/// Parses one protocol line: "BLOCK <ip> <ttl_secs>" or "UNBLOCK <ip>".
pub fn parse_line(line: &str) -> Result<Command, String> {
    let mut parts = line.split_ascii_whitespace();
    let cmd = match parts.next() {
        Some("BLOCK") => {
            let ip = parse_ip(parts.next())?;
            let ttl_secs = parts
                .next()
                .ok_or("BLOCK needs a TTL in seconds")?
                .parse::<u32>()
                .map_err(|_| "TTL must be a whole number".to_string())?;
            Command::Block { ip, ttl_secs }
        }
        Some("UNBLOCK") => Command::Unblock { ip: parse_ip(parts.next())? },
        Some(other) => return Err(format!("unknown command {other}")),
        None => return Err("empty line".into()),
    };
    if parts.next().is_some() {
        return Err("unexpected extra fields".into());
    }
    Ok(cmd)
}

fn parse_ip(s: Option<&str>) -> Result<IpAddr, String> {
    s.ok_or("missing address")?
        .parse::<IpAddr>()
        .map_err(|_| "invalid address".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_block() {
        assert_eq!(
            parse_line("BLOCK 8.8.8.8 3600"),
            Ok(Command::Block { ip: "8.8.8.8".parse().unwrap(), ttl_secs: 3600 })
        );
    }

    #[test]
    fn parses_unblock() {
        assert_eq!(
            parse_line("UNBLOCK 2001:4860:4860::8888"),
            Ok(Command::Unblock { ip: "2001:4860:4860::8888".parse().unwrap() })
        );
    }

    #[test]
    fn rejects_extra_fields_and_unknown_commands() {
        assert!(parse_line("UNBLOCK 8.8.8.8 extra").is_err());
        assert!(parse_line("FLUSH").is_err());
        assert!(parse_line("").is_err());
    }
}
