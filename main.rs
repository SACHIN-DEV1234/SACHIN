use guardian_fwd::{nft, server};

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        None => run(),
        Some("--cleanup") => nft::cleanup(),
        Some(other) => Err(format!("unknown argument {other}")),
    };
    if let Err(e) = result {
        eprintln!("guardian-fwd: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    nft::ensure_table()?;
    let listener = server::listener_from_systemd()?;
    server::serve(listener);
    Ok(())
}
