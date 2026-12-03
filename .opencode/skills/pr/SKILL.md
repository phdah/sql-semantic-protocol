---
name: pr
description: Write the pull request title and body for a ticket. Use when opening a pull request.
---

# Pull request

- Title: `<type>(<TASK-ID>): <ticket title>`. It becomes the squash commit, so
  it follows the `commit` skill format.
- Base: the project's base branch.
- Keep the prose short and put the evidence in the body.

## Body

```markdown
## Ticket

<TASK-ID> and a one-line title.

## Summary

The smallest view that makes the point.

## Acceptance criteria

- [x] <criterion restated> (how it is met: file or test)

## Evidence

Commands run and their result, for example `cargo test: exit 0`.

## Merge danger

**Blast radius:** one word, then a line if needed.
**Rollback:** how to revert this change.

## Assumptions

Each assumption made without a human, as recorded in the ticket.
```

Mark a criterion met only with evidence you ran. List any criterion not met and
why. Never put credentials, tokens or host paths in the body.
