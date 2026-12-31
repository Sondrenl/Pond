## Summary

<!-- What changed and why? Keep it concise. -->

## Verification

- [ ] `<verify-cmd>` passes
- [ ] Added or updated regression tests for changed behavior (including negative/failure cases where relevant)
- [ ] Noted any manual/platform verification that automated checks do not cover

## Lean & Invariants Checklist

- [ ] **YAGNI / Lean scope**: Changes stay scoped to the requirement with no speculative abstractions or extras
- [ ] **Deletion first**: Removed obsolete/dead code across the vertical slice instead of working around it
- [ ] **Docs & instructions in sync**: Updated or removed stale references in `AGENTS.md`, `.agents/`, `docs/ARCHITECTURE.md`, or `README.md` if invariants, commands, or architecture changed
- [ ] **Invariants intact**: Checked `.agents/rules/invariants.md` (single-owner boundaries, bounded inputs/work, explicit unchecked-boundary contracts)
- [ ] **Clean-room audit** *(if the diff meets `clean-room-audit` criteria)*
