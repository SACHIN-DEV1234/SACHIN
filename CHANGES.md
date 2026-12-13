# Guardian 1.1.0: DNS-level blocking

## Added

- **`guardian-dns`**: exports the blocklist as dnsmasq or Unbound configuration. Blocked domains then
  fail to resolve for every program on the computer, not only the browser. This closes the
  "browser-only coverage" gap.
  - Every domain is validated before it's written, so a malformed feed entry can't inject resolver
    directives.
  - Protected services (package mirrors and code hosts) are never exported.
  - The tool writes a file only. Installing it into the system resolver is a step you run yourself.
- **`docs/DNS_SETUP.md`**: installation steps, and policy files that stop Chrome, Chromium, and Firefox
  from bypassing the local resolver with DNS-over-HTTPS.

## Limits

- A user who changes DNS settings or uses a VPN can bypass local resolution. Managed machines can
  enforce it; personal machines can't be fully locked.
- Some setups (systemd-resolved, network managers) need manual configuration. Test on one machine first.
- Blocked addresses show an error page, not the Guardian warning page.

## Verification

- All modules compile; 5 unit tests pass.
- The tests ran against copies of the protected-domain and domain-validation rules from the existing
  project, because those files weren't part of this package. Run `pytest` on the full project.
- Not tested on a live system with dnsmasq or Unbound.
