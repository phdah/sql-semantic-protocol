---
id: TASK-198
title: Initialize Ralph loop configuration
status: Done
assignee: []
created_date: '2026-12-03T11:49:24Z'
updated_date: '2026-12-03T11:49:27Z'
labels: []
dependencies: []
priority: low
type: chore
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Configure the repository for the Ralph loop: selector, checks, pinned toolchain, project agent profile, local skills, and Groma map. Infrastructure-only; no protocol semantics change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Add .ralph/loop.yaml selecting milestone m-3 with make check plus no-default-features checks
- [x] #2 Pin Rust 1.95.0 in .ralph/toolchains/rust.yaml
- [x] #3 Add Ralph and Groma sections to AGENTS.md plus project-local OpenCode skills
- [x] #4 Verify ralph init --check, ralph run --dry-run, and ralph doctor all exit 0
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Initialized the Ralph loop for sql-semantic-protocol with milestone m-3 selection, the repo check suite plus no-default-features checks, a Rust 1.95.0 toolchain pin, the project agent profile and skills, and the Groma map. Verified ralph init --check, ralph run --dry-run, and ralph doctor all exit 0.
<!-- SECTION:FINAL_SUMMARY:END -->
