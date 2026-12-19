# ADR-0021 Preserve local work during kit upgrades

**Status** Accepted

## Context

An existing workstation may contain local rules, knowledge, and customized templates.

## Decision

Keep both installers create-only. Offer a separate preview and explicit apply operation. Preserve unknown or edited files and report conflicts with both paths. Keep user-owned knowledge outside shipped reference folders. Never edit home settings during setup.

## Options considered and consequences

Replacing the installation is simpler but loses work. Preserving collisions requires an agent to merge changes after review.

## Contract

- `paths.rs` owns platform comparisons and checks for linked components. Installation validates destinations
  and opens missing files exclusively. The root marker is `{"version":1}`. Reject an existing project record or invalid marker before writing any file.
- A clean distribution carries `_meta/kit-v1.json`. Its ordered path map covers the decoded contents and the
  registry guide. Checksums normalize CRLF. Verify provenance separately before using a distribution.
- `sync-kit.py` previews first. With `--apply` it adds missing files. Only an explicit trusted `--previous`
  manifest permits updating unchanged originals, which move to a fresh backup folder first.
- Treat unverified changes, protected files and links as manual review. Retired entries and local knowledge
  stay intact. Update installed engine references only for engines already in use.
- Run `python -B scripts/check-kit.py` and `python -B scripts/test-kit.py` in CI. The private mirror check
  belongs to the maintainer's workstation. Older installations without a baseline require a first manual review.
- Keep placement and listing read-only. Creation, cloning and transitions use shared registration and
  movement rules. Review routing and recovery with [the skill checks](../skill-checks.md) when procedures
  change. Test previews, repeat runs, preserved local findings and archive round trips in a scratch tree.
