# S141 candidate verification

## Preparation on 2027-01-01

The owner selected a v0.20.0 candidate. [#368](https://github.com/h8rt3rmin8r/eso-weave/issues/368)
owns the candidate PR and is a child of [#367](https://github.com/h8rt3rmin8r/eso-weave/issues/367).
[#351](https://github.com/h8rt3rmin8r/eso-weave/issues/351) remains open for
installed and live evidence. The superseded dependency PR #329 closed
without merging. No grouped dependency upgrades are included.

Both checklists passed. The pre-implementation analysis covered FR1 with
T001, T003, T004 and T006, FR2 with T005 and T006, FR3 with T007 and
FR4 with T001 and T008. The release contract covers all three success
criteria. No conflicting requirement, uncovered check or constitution
exception remained.

The Unreleased preview failed with exit 4 before Highlights were added.
The corrected preview passed with four bullets and 92 words. Release-note
and Debian validator tests passed in Git Bash. The Windows run covered
validator fixtures. Real Debian package checks belong to Linux.

All 195 policy tests, repository trust and branding, spelling, book
examples, book build, generated-site policy and five headless rendering
checks passed. The local link checker does not check every anchor.
