---
name: commit
description: Write commit messages that reference the ticket id. Use when committing work for a tracked ticket.
---

# Commit

Format: `<type>(<TASK-ID>): <imperative summary>`, imperative mood, no trailing
period, about 72 characters or fewer, for example
`feat(TASK-12): add retry to the sync job`.

- Types: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`,
  `revert`, `style`, `test`.
- The scope is the task id exactly as written on the board.
- Make small, logical commits with one reason to change per commit.
- Stage only the files you meant to change. Check `git status` and `git diff`
  first, and never commit secrets or generated files.
- When the project documents its own commit convention, that convention wins.
  Keep the task id in the slot it documents.
