use std::io::Write;
use std::net::IpAddr;
use std::process::{Command as Process, Stdio};

use crate::{to_nft_script, Command};

pub const NFT_BIN: &str = "/usr/sbin/nft";

const TABLE_SCRIPT: &str = r#"
table inet guardian {
    set blocked4 {
        type ipv4_addr
        flags timeout
    }
    set blocked6 {
        type ipv6_addr
        flags timeout
    }
    chain output {
        type filter hook output priority 0; policy accept;
        ip daddr @blocked4 drop
        ip6 daddr @blocked6 drop
    }
}
"#;

fn run_nft(script: &str) -> Result<(), String> {
    let mut child = Process::new(NFT_BIN)
        .args(["-f", "-"])
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {NFT_BIN}: {e}"))?;

    {
        // Dropping stdin at the end of this block closes it, so nft sees end of input.
        let mut stdin = child.stdin.take().ok_or("nft stdin unavailable")?;
        stdin
            .write_all(script.as_bytes())
            .map_err(|e| format!("writing to nft failed: {e}"))?;
    }

    let out = child
        .wait_with_output()
        .map_err(|e| format!("waiting for nft failed: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Recreates our table from scratch. Blocks from a previous run are cleared.
pub fn ensure_table() -> Result<(), String> {
    let _ = run_nft("delete table inet guardian\n"); // ignore "not found"
    run_nft(TABLE_SCRIPT)
}

/// Removes our table. Used when the service stops, so no blocks outlive it.
pub fn cleanup() -> Result<(), String> {
    match run_nft("delete table inet guardian\n") {
        Err(e) if e.contains("No such file or directory") => Ok(()),
        other => other,
    }
}

/// Applies a validated batch. If any command fails, the blocks this batch already
/// added are removed again, so a failed request doesn't leave a partial change.
///
/// Limit: an unblock that already succeeded can't be restored here, because its
/// original timeout isn't known. The caller should retry the whole request.
pub fn apply(cmds: &[Command]) -> Result<(), String> {
    let mut added: Vec<IpAddr> = Vec::new();
    for cmd in cmds {
        match apply_one(cmd) {
            Ok(()) => {
                if let Command::Block { ip, .. } = cmd {
                    added.push(*ip);
                }
            }
            Err(e) => {
                for ip in added.iter().rev() {
                    let _ = run_nft(&to_nft_script(&[Command::Unblock { ip: *ip }]));
                }
                return Err(format!("{e} (earlier blocks in this batch were rolled back)"));
            }
        }
    }
    Ok(())
}

fn apply_one(cmd: &Command) -> Result<(), String> {
    match cmd {
        Command::Block { ip, .. } => {
            let add = to_nft_script(std::slice::from_ref(cmd));
            match run_nft(&add) {
                Ok(()) => Ok(()),
                Err(e) if e.contains("File exists") => {
                    // Already blocked: remove and re-add in one transaction to refresh the timeout.
                    let del = to_nft_script(&[Command::Unblock { ip: *ip }]);
                    run_nft(&format!("{del}{add}"))
                }
                Err(e) => Err(e),
            }
        }
        Command::Unblock { ip } => {
            let del = to_nft_script(&[Command::Unblock { ip: *ip }]);
            match run_nft(&del) {
                Ok(()) => Ok(()),
                Err(e) if e.contains("No such file or directory") => Ok(()), // not blocked
                Err(e) => Err(e),
            }
        }
    }
}
