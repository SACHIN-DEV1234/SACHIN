# Guardian threat model

## What Guardian protects against

- Phishing and malicious sites reached through a Chromium-based browser or Firefox
- Sites on the threat blocklist, optionally blocked at the firewall for all programs
- Lookalike domains, flagged as warnings
- Non-technical attackers who try to change Guardian's settings from another account

## What Guardian cannot protect against

| Attacker capability | Can Guardian stop it? | What it does instead |
|---|---|---|
| Malware running as your user reads or edits `guardian.db` | No | Edits break the audit chain. `guardian-audit` reports them. Someone who rewrites the whole chain is not caught. |
| Same-user malware turns off enforcement | Slowed, not stopped | Disabling waits 15 minutes and is logged. Malware can simply wait. |
| Same-user malware kills the native host or edits the browser profile | No | The toolbar badge shows "!" when the host is unreachable. A removed extension can't report that. |
| Same-user malware calls the firewall helper directly | Partly | The helper socket is for the `guardian` group. Anyone in that group, including your user, can use it. Keep the group limited. |
| Malware that clicks "continue anyway" | No | It's a per-page allowance that expires after 10 minutes, and it is audited through the unblock path. |
| Root-level malware | No | Root can change anything. |
| Attacks that avoid the browser (email client, chat app) | Only with firewall enforcement, by IP | Blocking is by IP address, not by domain. |

## Why user-space protection can't close the gap

Any process running as your account can do what your account can do: read your files, attach to processes, and talk to your browser. Guardian runs in that same account, so a program that has taken over your account can switch Guardian off or read its data. No code change to Guardian alone fixes this.

The real fix is at the operating-system level, not in the product:

1. **Move enforcement to a separate system account.** Run the policy engine and the firewall helper under a dedicated account that your login cannot change. Keep the blocklist and audit log in that account's files.
2. **Use Mandatory Access Control.** An AppArmor or SELinux profile can stop unexpected programs from touching Guardian's files and sockets, even when they run as you.
3. **Anchor the audit log.** Store the audit head hash somewhere your login cannot write, such as a root-owned file or a remote log.
4. **Keep the OS trustworthy.** Full-disk encryption, Secure Boot, and an endpoint detection tool address the threat Guardian cannot.

## Honest product claim

Use this wording: "Guardian blocks phishing and malicious sites reached through your browser and can block them at the firewall. It cannot protect a computer whose user account is already compromised by malware. Pair it with endpoint protection for that case."

Don't use "guarantees" or "complete protection" in marketing or in the warning text.
