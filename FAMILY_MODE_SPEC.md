# Family mode: specification (not yet built)

Family mode is a product feature with consent, privacy, and usability requirements. It should be
specified and tested with real families before any code is written.

## Goals

- A parent or carer can see that a family member's computer is protected, and get a simple
  weekly summary.
- Family members keep their privacy. The adult is never shown the browsing content of another adult.

## Decisions to make first

1. **Who manages whom.** Adults managing adults, or adults managing children only?
2. **Consent.** Each member agrees in writing and can withdraw. Children see what is shared.
3. **What is shared.** Proposed: protection status, counts of blocked sites by category, and warning
   history. Not: full URLs, browsing history, or page content.
4. **Where data lives.** Local to each device, or synced through a service? Synced data needs a
   privacy policy, data-processing terms, and deletion on request.
5. **Interface.** Plain language, large controls, and a single "ask for help" action.

## Minimum viable version

- Each device shows its own status and weekly summary to its owner.
- A family member can export a summary they choose to share, as a file, with no server involved.
- No central dashboard until consent and data handling are settled.

## Testing before release

- Five or more family usability sessions, including someone over 65 and a teenager.
- A review of the consent wording by someone qualified in privacy law for the regions you sell in.
