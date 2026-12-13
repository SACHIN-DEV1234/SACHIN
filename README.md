# Guardian

Guardian protects a Linux computer from phishing and malicious websites. It has these parts:

- **Browser extension** (Chromium-based browsers and Firefox): warns before a known-bad or suspicious
  site loads, flags look-alike domains, warns on new sites where you type a password, and includes a
  link checker and an extension auditor.
- **Native messaging host** (`guardian-host`): the extension's only link to Guardian's logic.
  It opens no network port.
- **Firewall helper** (Rust, optional): blocks the addresses of known-bad sites for all programs on
  the computer.
- **DNS export** (`guardian-dns`, optional): makes blocked domains fail to resolve for every program.
- **Local tools**: secret scanner, package-name checker, network device check, crypto-address format check,
  password breach check, account recovery plan, weekly family summary, dataset validation.

Everything runs on your computer. Guardian doesn't send browsing data anywhere.
Read `THREAT_MODEL.md` for what Guardian can't protect against.

## Install

Requirements: Linux with systemd, Python 3.10+, Node.js (only to check the JavaScript), a Chromium-based
browser or Firefox. The firewall helper also needs Rust and nftables.

```bash
# 1. Python tests (optional but recommended)
pip install -e ".[dev]" && pytest

# 2. Build the extension for your browser
./packaging/build-extension.sh
#    Load dist/chromium (Chrome, Chromium, Brave, Edge) or dist/firefox.

# 3. Install the native host, using the extension ID shown on chrome://extensions
./packaging/install-native-host.sh --chrome-id <your-extension-id>

# 4. Optional: firewall helper
cd daemon && cargo build --release && cd ..
sudo apt install nftables
sudo ./packaging/install-firewall.sh
#    Then log out and back in.

# 5. Optional: scheduled feed sync
install -m 0755 packaging/sync-feeds.sh ~/.local/share/guardian/
install -m 0644 packaging/guardian-sync.service packaging/guardian-sync.timer ~/.config/systemd/user/
systemctl --user daemon-reload && systemctl --user enable --now guardian-sync.timer
```

## Add threat data

```bash
guardian-sync --db ~/.local/share/guardian/guardian.db --name my-feed \
  --location https://feeds.example.com/domains.txt --format lines --category phishing
```

Feed URLs must use https. Check that your licence allows commercial use before connecting a feed.
Demo entries from testing can be removed with
`sqlite3 ~/.local/share/guardian/guardian.db "DELETE FROM domains WHERE source='static-dev';"`.

## Use it

- **Dashboard:** open Settings in the extension, then "Open the Guardian dashboard".
- **Firewall blocking:** off by default. Turn it on in Settings. Turning it off takes 15 minutes.
- **Password alert:** shows a banner on the first password field of a site you've never signed in to.
  Clear the remembered list in Settings.
- **Link checker:** paste a message to check its links and pressure wording.
- **Extension auditor:** lists other extensions and their risky permissions.

Command-line tools:

```bash
guardian-tools secrets .                    # find credentials in files
guardian-tools secrets --staged             # check staged git changes
guardian-tools install-check pip requests   # warn about look-alike package names
guardian-tools netcheck                     # list devices not seen before
guardian-tools clipcheck                    # check a copied crypto address (on demand)
guardian-tools breach                       # check a password (only 5 hash characters sent)
guardian-plan accounts.json                 # account recovery checklist
guardian-family summary --out week.txt      # weekly summary, no website addresses
guardian-dataset validate entries.jsonl     # check a dataset contribution
guardian-audit                              # verify the audit log is unaltered
guardian-dns --format dnsmasq --out guardian.conf   # DNS blocking config (see docs/DNS_SETUP.md)
```

## Where data lives

| Data | Location | Leaves the computer? |
|---|---|---|
| Blocklist, events, settings, audit log | `~/.local/share/guardian/guardian.db` | No |
| Known devices (`netcheck`) | `~/.local/share/guardian/known_devices.json` | No |
| Remembered sites (password alert) | browser local storage | No |

Event records contain domains, categories, times, and actions. Full URLs, paths, and query strings aren't stored.

## Security model

- The native host is started by the browser only for the extension IDs in its manifest.
- The firewall helper accepts only `BLOCK` and `UNBLOCK`, with limits on TTL, batch size, and address
  ranges. It never blocks private, loopback, or link-local addresses, and it manages only its own
  `inet guardian` nftables table.
- Protected services (package mirrors and code hosts) are never blocked or exported to DNS.
- Changes are recorded in a tamper-evident audit log.

Guardian cannot protect a computer whose user account is already compromised. See `THREAT_MODEL.md`.

## Not included

- Background clipboard watching and live terminal monitoring.
- The attack-lure dataset itself. Only the validation tools are included (`docs/DATASET_PLAN.md`).
- Full family mode with synced summaries (`docs/FAMILY_MODE_SPEC.md`).

## Development

```bash
pytest                       # Python tests
node --test tests/js/        # JavaScript tests for the shared scanning helpers
cd daemon && cargo test      # Rust tests (requires the Rust toolchain)
```

## Status

Early stage. Before release: run every test suite, compile and test the Rust helper, load the extension in
each browser, test DNS and firewall on a real system, get an independent security audit of the root
helper, and publish a privacy policy and terms.

## Licence

To be decided before distribution.
