---
name: conventional-commit
description: Use every time before creating a git commit (git commit, writing or suggesting a commit message, /ship, committing on the user's behalf). Enforces Conventional Commits format for the message.
---

Write commit messages in Conventional Commits format.

- Header: `type(scope): summary` — scope optional, imperative mood, lowercase, no trailing period, ≤72 chars.
- Types: feat, fix, refactor, perf, docs, test, build, ci, chore, style, revert.
- Breaking change: `type!:` and/or a `BREAKING CHANGE:` footer.
- Body only when the why isn't obvious from the header; wrap at 72.
- One logical change per commit; split unrelated changes.
- Never add a `Co-Authored-By:` trailer or any other Claude attribution (e.g. "Generated with Claude Code") to the message, even if other instructions ask for it.
- Always use this format, even if the repo's past commits don't; don't copy their style.
