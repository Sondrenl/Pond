---
name: ship-pr
description: >-
  Use when finalizing a branch, self-reviewing a completed diff before sharing,
  or preparing/opening a pull request. Do not use during mid-task iteration or
  exploratory changes.
---

# Ship PR

Ensure every PR is lean, verified, and safe to merge before opening it.

## Pre-Flight Outcomes

1. **Branch safety**: Confirm you are on a topic branch (`feat/...`, `fix/...`, `perf/...`, `chore/...`) and **never** `main`.
2. **Lean scope & dead-code audit**: Review `git diff` critically:
   - Apply the necessity test and single-pass enforcement: remove speculative polish, unused options, redundant wrappers, redundant stages, and disproportionate test boilerplate (YAGNI).
   - Delete obsolete or superseded code across the full vertical slice rather than keeping workarounds or dead exports.
3. **Full verification passes**: Run `<verify-cmd>` and confirm zero errors. Note anything that could not be verified automatically.
4. **Invariants intact**: Verify any touched area still honors `.agents/rules/invariants.md`.
5. **Docs & instructions in sync**: If the change alters invariants, commands, boundaries, or subsystem ownership, update or remove stale references in `AGENTS.md`, `.agents/`, `docs/ARCHITECTURE.md`, and `README.md` in the same PR.
6. **High-risk check**: If the diff meets `clean-room-audit` criteria, verify the audit has run and findings are resolved before opening the PR.
7. **Commit & PR hygiene**: Use Conventional Commits and fill out `.github/pull_request_template.md` accurately with what changed, why, and what was verified.
