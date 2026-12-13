# DNS-level blocking: setup

DNS blocking makes blocked domains fail to resolve for every program on this computer.
It complements the browser extension and the firewall helper.

## 1. Export the blocklist

```bash
guardian-dns --format dnsmasq --out ~/guardian.conf
```

## 2. Install it into dnsmasq (example for Ubuntu and Debian)

```bash
sudo apt install dnsmasq
sudo cp ~/guardian.conf /etc/dnsmasq.d/guardian.conf
sudo systemctl restart dnsmasq
```

Point this computer's DNS at 127.0.0.1 through your network manager. Check the result with:

```bash
dig +short evil.example @127.0.0.1    # should return 0.0.0.0 or nothing
```

Systemd-resolved users need to configure forwarding to dnsmasq, or use Unbound instead
(`--format unbound`). Those setups vary by distribution, so test on one machine first.

## 3. Stop browsers from bypassing it

Chromium-based browsers and Firefox can send DNS queries directly over HTTPS (DNS-over-HTTPS),
which skips the local resolver. Turn that off with managed policy files on your own machine.

Chrome (`/etc/opt/chrome/policies/managed/guardian.json`):

```json
{ "DnsOverHttpsMode": "off" }
```

Chromium (`/etc/chromium/policies/managed/guardian.json`): same content.

Firefox (`/etc/firefox/policies/policies.json`):

```json
{ "policies": { "DNSOverHTTPS": { "Enabled": false, "Locked": true } } }
```

Restart the browser after changing policies.

## Limits

- Users can switch DNS settings or use a VPN to bypass local resolution. A system administrator
  can enforce this on managed machines. A personal user can't be fully prevented.
- Blocked addresses are shown as 0.0.0.0, so some sites show an error instead of a warning page.
- Protected domains (package mirrors, code hosts) are never exported, even if a feed lists them.
