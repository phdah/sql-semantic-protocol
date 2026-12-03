---
name: backlog
description: Read and update the project's Backlog.md board with the backlog MCP tools, falling back to the CLI. Use when selecting a ticket, recording progress, or changing status and labels.
---

# Backlog

The project tracks work on its own Backlog.md board. Use the `backlog_*` MCP
tools first, and fall back to the CLI when the server is unavailable. Never
hand-edit files under the board directory. The board directory is either
`backlog/` or `.backlog/`.

## Reading the board

- Read the full ticket before acting and treat its acceptance criteria as the
  scope.
- Resolve a ticket by its id prefix, never by a title.
- Filter with the CLI when the MCP tools are unavailable:

```bash
backlog task list --status "To Do" --plain
backlog task view <task-id> --plain
```

## Recording work

- Record assumptions, decisions and check results in the ticket notes.
- Set the ticket `In Progress` when work starts and `Done` when it is complete.
- Keep ticket edits on the feature branch so the pull request carries them.
- Use the labels the project documents for review states.
