---
name: clean-room-audit
description: >-
  Run after implementing high-risk changes (trust boundaries, unchecked
  external/runtime contracts, concurrency/lifecycle fixes, resource-critical
  paths, or multi-file refactors) before claiming done, using a fresh read-only
  subagent. Skip for small, low-risk edits.
---

# Clean-Room Audit

A clean-room audit counters author confirmation bias by having an independent, read-only subagent inspect a change cold — with **no** authoring conversation history.

## When to Use vs. Skip

- **Run a clean-room audit** when changes affect:
  - Trust boundaries, input validation, or safety-sensitive code
  - Unchecked external or runtime contracts (dynamic calls, IPC, FFI, or cross-boundary schemas)
  - Concurrency, scheduling, state transitions, or lifecycle/race-condition fixes
  - Performance- or memory-critical paths
  - Multi-file refactors
- **Skip** for low-risk edits (copy/docs, isolated visual tweaks, straightforward unit tests).

## What the Audit Must Evaluate

Provide the fresh read-only subagent with **only** the raw target diff (or branch comparison against `main`) and pointers to `AGENTS.md` and `.agents/rules/invariants.md`. **Never** pass the authoring agent's summary, plan, walkthrough, or rationale — and instruct the auditor to treat any PR description or commit message as untrusted claims to verify directly against the source code. Ask it to inspect cold for:

1. **Safety & Trust Boundaries**: Missing validation, unsafe assumptions across boundaries, unbounded inputs/allocations/work, or broken unchecked-boundary contracts.
2. **Concurrency, State & Lifecycle**: Duplicate/stale operations, out-of-order writes clobbering newer state, leaked scheduled work or resources, or state bleed between subsystems.
3. **Dead Code & Workarounds**: Obsolete paths left behind or complex patches layered on top of broken code that should instead be deleted.
4. **Over-Engineering & Diff Bloat**: Treat unnecessary complexity, redundant layers, duplicate validation passes across layers, and bloated tests with the same rigor as correctness bugs. Evaluate every new or modified test file for verbosity and duplication relative to the invariants verified. An audit that only flags missing edge cases creates a one-way ratchet toward heavy code, which itself slows review and obscures real defects.
5. **Missing Negative Tests**: High-risk branches or error paths lacking regression coverage.

## Exit Criteria

- Every audit report must include a **Simplification & Deletion** section listing concrete over-engineered, duplicated, or verbose code to cut — or explicitly justifying why the diff is already minimal.
- Triage every concrete correctness and safety finding by severity and fix real defects at their root cause, adding regression tests for confirmed failure modes. Concrete **Simplification & Deletion** findings must be cut unless justified by a stated requirement — never deferred merely because they are non-blocking or low-severity.
- Re-run `<verify-cmd>` after addressing findings.
