---
name: code-review
description: Two-axis review of a diff, Standards and Spec, with the findings reported separately. Use when reviewing a branch or pull request against its ticket.
---

# Code review

Review the diff along two independent axes and keep them separate:

- **Standards**: does the code follow the project's documented standards?
- **Spec**: does the code do what the ticket asked, no more and no less?

Do not combine or rerank findings across the axes.

## Process

1. Pin the fixed point: the base branch or the commit you were given. Use
   `git diff <fixed-point>...HEAD` and `git log <fixed-point>..HEAD --oneline`.
2. Read the ticket and its acceptance criteria for the Spec axis.
3. Read the project `AGENTS.md`, contributing guide and style config for the
   Standards axis.
4. Report under `## Standards` and `## Spec`, citing `file:line`, with a count of
   findings per axis.

Fixing a finding is the author's job. A reviewer turns findings into an
actionable review rather than changing code.
