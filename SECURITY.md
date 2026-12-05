# Security policy

## Supported versions

Only the latest commit on `main` is supported. Fixes are made there; there are no
maintained release branches.

## Reporting a vulnerability

Please do not open a public issue or pull request for a vulnerability. Report it
privately with GitHub's
[private vulnerability reporting](https://github.com/justcallmepratt/fraud-scoring/security/advisories/new):
on this repository, open the Security tab and choose "Report a vulnerability".

Include what you found, the steps to reproduce it, the affected path or endpoint, and
the impact you think it has.

## What to expect

- A reply on the advisory thread. This is a small project, so allow a few days.
- If the report is accepted: a fix made privately where possible, a release or commit
  that contains it, and a published advisory that credits you, unless you prefer not to
  be named.
- If it is declined, an explanation of why.
- Please keep the details private until the fix is public.

## Dependencies and automated checks

Dependencies are updated by Dependabot, with a cooldown for routine updates and none for
security updates, and the code is scanned in CI. A finding from those tools needs no
report here.
