# Attack-lure dataset: plan (not yet collected)

A published dataset is only useful if it is accurate, licensed, and privacy-safe. Guardian should not
publish examples that haven't been checked, because they can mislead researchers and users.

## Steps

1. **Define the scope.** For example: phishing messages targeting Linux desktop users, or fake
   software installers that ask for shell commands.
2. **Collect with permission.** Use public reporting channels, researchers who share data under
   agreement, and your own labeled tests. Don't scrape private inboxes or chats.
3. **Remove personal data.** Strip names, addresses, account numbers, and any real person's details
   before storage. Keep only the lure text, the structure, and the label.
4. **Label with rules.** Write labeling guidelines first. Have two people label a sample, and measure
   agreement before scaling up.
5. **Choose a license.** A data license such as CC BY 4.0 or CC BY-SA 4.0 is common. Check that the
   source material allows redistribution.
6. **Publish with a datasheet.** Describe how it was collected, what it covers, what it misses, and
   the known biases.

## What not to do

- Don't generate synthetic lures and present them as real-world data.
- Don't include working malicious payloads, live URLs, or credentials.
