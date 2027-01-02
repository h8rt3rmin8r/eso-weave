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

## Candidate on 2027-01-02 UTC

The preparation passed formatting, strict Clippy and 1,315 locked tests.
On a clean preparation commit, the dry run predicted the configured version
and date changes. The local rollover used the configured replacements with
tag, push and publish disabled. Its six files matched the
[identity checklist](data-model.md) exactly.

- The versioned preview matched the accepted Highlights. The older
  changelog sections matched v0.19.2. The new release date is 2027-01-02
  in the changelog and both manual date fields.
- The only lockfile change is the application version. The application
  source, addon files, tests, workflows and packaging did not change.
- The Windows executable reports 0.20.0 in both version resources.
  The optimized build and ten release-profile documentation tests passed.
- Formatting, strict Clippy and the full locked suite passed again on the
  candidate. All 1,315 tests passed in 58 batches with zero ignored or
  filtered. Coverage includes standalone input timing, simulated connection
  and recovery, loss of position, departure, modifier cleanup and both
  HTTPS clients.
- The release-note and Debian validator contracts, 195 policy tests,
  trust and brand checks, spelling, book tests, site build and policy
  and all five browser checks passed on the candidate.

Hosted results belong on #368. The local binary is a build check.
No package was installed, no game was launched and the synthetic tests
cannot establish a live producer pairing. Tagging, publication and release
asset verification remain with #367.
