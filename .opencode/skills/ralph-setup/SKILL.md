---
name: ralph-setup
description: Finish Ralph repository setup after ralph init by confirming the ticket selector, runnable checks and pinned toolchains, then verifying with read-only diagnostics. Use on the host when preparing a repository for its first loop.
---

# Finish Ralph setup

This skill is for a host-side agent working with a person in a target
repository. It resumes after `ralph init` and completes the decisions that init
deliberately leaves open: the ticket selector, the runnable checks and the
pinned toolchain versions. It complements `ralph init`, which is idempotent, and
`ralph doctor`, which is read-only.

Do not use this skill inside a sandbox lane. Lane agents have no `ralph` binary
and follow the kit `AGENTS.md` lane-safety rules.

## Boundaries

- Work on the host, in the repository working tree. Never run inside a lane.
- Never install, download or upgrade a tool, and never run `sudo`. A missing
  tool is a finding with an actionable next step.
- Never invent credentials or tokens. Credentials are a person's input and stay
  in a 0600 file outside the repository. Never place a secret in a committed
  file.
- Never choose a toolchain version the catalog does not ship. Confirm the
  version with the person first.
- Never overwrite user-owned configuration. Every write is add-only or an
  explicit edit the person confirmed.
- Distinguish what the person must decide or supply from what you can run.

## Detect the current state

Run these read-only commands first and read `.ralph/loop.yaml`:

```bash
ralph init --check
ralph doctor
ralph agent-instructions repository-config
```

- If `.ralph/loop.yaml` is missing, run `ralph init` first, then resume here.
- If a command reports a missing host tool, record it and continue; do not
  fetch it.
- Note which parts are already complete so a rerun asks only about the gaps.

## Split person decisions from agent steps

A person's input or access is required for:

- the ticket selector: a milestone ID from `backlog milestone list --plain`
  (never the title), labels or explicit ticket ids;
- the checks that the repository can actually run;
- the pinned toolchain versions for the repository's languages;
- credentials: builder and reviewer tokens, stored at mode 0600 outside the
  repository.

You can execute the rest: editing `.ralph/loop.yaml` with confirmed non-secret
values, running the read-only diagnostics, and running the dry run.

## Selector, checks and tools

For the selector, confirm one of a milestone, labels or explicit ids with the
person, and write it under `selector`. An empty selector means every `To Do`
ticket, which is rarely what a first loop should pick.

For checks, propose commands the repository already runs, such as its
`make check` or CI targets, and confirm each one. Never invent a command the
repository cannot run.

For tools, detect the repository language, read the shipped catalog with
`ralph agent-instructions toolchains`, and ask the person to confirm the pinned
version. For rust, go and python, use `ralph tools pin <provider> <version>`
only for a version the catalog does not ship, with the person's agreement;
neovim, node, ripgrep and fd are pinned by a hand-written
`.ralph/toolchains/<provider>.yaml` entry.

## Credentials

Never write a token into a committed file. Point Ralph at a 0600 env file
outside the repository, or let the person supply the token through `ralph init`
and the hidden prompt. A missing credential is a person-owned gap, not a value
to invent.

## Record and verify

Write only confirmed, non-secret values, then verify without starting a lane:

```bash
ralph init --check
ralph doctor
ralph run --dry-run
```

When the dry run is clean and both diagnostics agree, offer `ralph run 1` for a
first real iteration. Report any remaining gap with its next step; do not claim
the loop is ready while a required gap remains.

## Reruns

The whole flow is safe to rerun. A repository may be partially configured or
already configured: detect what exists, keep every user-owned value and skill,
and ask only about what is missing. Never delete or rewrite an existing file to
match the template.
