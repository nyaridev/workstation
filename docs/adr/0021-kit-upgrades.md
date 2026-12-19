# ADR-0021 Preserve local work during kit upgrades

**Status** Accepted

## Context

An existing workstation may contain local rules, knowledge, and customized templates.

## Decision

Keep both installers create-only. Offer a separate preview and explicit apply operation. Preserve unknown or edited files and report conflicts with both paths. Keep user-owned knowledge outside shipped reference folders. Never edit home settings during setup.

## Options considered and consequences

Replacing the installation is simpler but loses work. Preserving collisions requires an agent to merge changes after review.
