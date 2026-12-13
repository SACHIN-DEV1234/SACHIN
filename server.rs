use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::io::FromRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::time::Duration;

use crate::{nft, protocol, validate_batch, Command, MAX_BATCH};

const SD_LISTEN_FDS_START: i32 = 3;
const MAX_LINE: usize = 128;
const IO_TIMEOUT: Duration = Duration::from_secs(5);

/// Takes the listening socket that systemd passes in as fd 3.
pub fn listener_from_systemd() -> Result<UnixListener, String> {
    let pid = std::env::var("LISTEN_PID").ok().and_then(|v| v.parse::<u32>().ok());
    let fds = std::env::var("LISTEN_FDS").ok().and_then(|v| v.parse::<u32>().ok());
    if pid != Some(std::process::id()) || fds != Some(1) {
        return Err("must be started by systemd socket activation (guardian-fwd.socket)".into());
    }
    // SAFETY: systemd passed exactly one listening socket as fd 3, and nothing else owns it.
    Ok(unsafe { UnixListener::from_raw_fd(SD_LISTEN_FDS_START) })
}

pub fn serve(listener: UnixListener) {
    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                if let Err(e) = handle(s) {
                    eprintln!("guardian-fwd: request failed: {e}");
                }
            }
            Err(e) => eprintln!("guardian-fwd: accept failed: {e}"),
        }
    }
}

fn read_bounded_line(reader: &mut BufReader<UnixStream>) -> std::io::Result<Option<String>> {
    let mut buf = String::new();
    let n = reader.by_ref().take(MAX_LINE as u64 + 1).read_line(&mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > MAX_LINE || !buf.ends_with('\n') {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "line too long"));
    }
    Ok(Some(buf.trim_end().to_string()))
}

fn reply(w: &mut UnixStream, msg: &str) -> std::io::Result<()> {
    writeln!(w, "{msg}")
}

fn handle(stream: UnixStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    let mut cmds: Vec<Command> = Vec::new();
    loop {
        let line = match read_bounded_line(&mut reader) {
            Ok(Some(line)) => line,
            Ok(None) => return Ok(()), // disconnected before COMMIT: change nothing
            Err(e) => return reply(&mut writer, &format!("ERR {e}")),
        };
        if line == "COMMIT" {
            break;
        }
        if cmds.len() >= MAX_BATCH {
            return reply(&mut writer, "ERR batch too large");
        }
        match protocol::parse_line(&line) {
            Ok(cmd) => cmds.push(cmd),
            Err(e) => return reply(&mut writer, &format!("ERR {e}")),
        }
    }

    if let Err(e) = validate_batch(&cmds) {
        return reply(&mut writer, &format!("ERR {e}"));
    }
    match nft::apply(&cmds) {
        Ok(()) => reply(&mut writer, &format!("OK {}", cmds.len())),
        Err(e) => reply(&mut writer, &format!("ERR nft: {e}")),
    }
}
