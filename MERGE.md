# Guardian: complete project (version 1.1.0)

This folder contains everything from every release: the Python backend and tools, the native messaging
host, the Rust firewall helper, the browser extension for Chromium and Firefox, packaging scripts, tests,
and documentation.

## Checks run in the build environment

- All Python files compile (`python3 -m py_compile`).
- All JavaScript files pass `node --check`.
- The Python unit tests for the tools, service, heuristics, hardening, DNS export, breach plan, and
  family/dataset tools ran against stand-ins for their dependencies, not against the full project.
- The Rust helper was **not compiled**: no Rust toolchain is available in the build environment.
- Browsers, nftables, dnsmasq, and systemd were **not tested**.

## First run

1. `pip install -e ".[dev]" && pytest`
2. `cd daemon && cargo test && cargo build --release`
3. `./packaging/build-extension.sh`, then load `dist/chromium` or `dist/firefox`
4. `./packaging/install-native-host.sh --chrome-id <id>`
5. Optional: `sudo ./packaging/install-firewall.sh`

Report any errors from steps 1 to 5 and the browser console, and they can be fixed directly.

## Not included, by design

Background clipboard watching, live terminal monitoring, the attack-lure dataset (only its validation tools
are included), and full family mode with synced summaries.
