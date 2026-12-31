# <Project Name> — Agent Guide

<1–2 sentence summary of what this project is and its primary constraints.>

- **Invariants**: Read [`.agents/rules/invariants.md`](.agents/rules/invariants.md) for non-negotiable engineering, boundary, and testing guarantees.
- **Architecture map**: Read [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) when you need subsystem ownership boundaries and rationale.

## Engineering Rules

These rules define **what must hold and why**. Keep them lean and prune any rule a future model follows unprompted.

1. **Replace Obstructing Patterns (Outcome Over Legacy)**: When an existing internal pattern blocks a cleaner fix, replace it to satisfy the product guarantee rather than layering compatibility adapters onto legacy mechanics.
2. **YAGNI & Minimal Surface Area**: Build only what the current requirement demands, and treat every added line — code, types, and tests — as permanent review and maintenance cost. Every added file, helper, detail, and test must trace directly to a stated requirement or invariant. Keep diffs minimal and proportional because speculative abstractions, redundant wrappers, and defensive over-building obscure intent and invite future regressions.
3. **Deletion & Simplification First**: Dead code, superseded paths, and legacy shims cause regressions and lure future work into complex workarounds. When fixing or replacing behavior, check whether obsolete code is the root cause and **delete it across the full vertical slice** (code, types, helpers, config, assets, styles, and obsolete tests) rather than patching around it. When simplifying an over-built change, prefer removing whole redundant layers over locally trimming inside them. Never keep commented-out code, speculative shims without a live external consumer, or test-only production escape hatches.
4. **Root-Cause Fixes Over Symptom Suppression**: Fix underlying defects rather than masking symptoms with broad error swallowing, type/safety escapes, or weakened assertions. Handle only specific, expected failure modes with deliberate recovery.
5. **Keep Docs & Instructions in Sync**: Outdated instructions mislead future sessions and cause regressions. Whenever a change alters invariants, verification commands, boundaries, or subsystem ownership referenced in `AGENTS.md`, `.agents/`, `docs/ARCHITECTURE.md`, or `README.md`, update or remove the affected references in the same change.

## Verification Gates

Run `<verify-cmd>` before claiming any change is complete.

| Command | What It Verifies |
| :--- | :--- |
| `<verify-cmd>` | Full gate: static checks, tests, and build |
| `<lint-cmd>` | Static analysis / linter |
| `<test-cmd>` | Test suite |
| `<build-cmd>` | Production / release build |
| `<format-check-cmd>` | Formatting check |

Automated checks do **not** cover interactive UX, visual rendering, OS/platform integration, or real runtime resource usage. When a change touches those areas, state clearly what was and was not verified manually.

Before claiming completion, confirm every new file, exported symbol, processing stage, and behavior passes the necessity test — *what stated requirement or invariant breaks if it is deleted?* — cutting anything without a concrete answer, alongside passing `<verify-cmd>`. For high-risk changes (trust boundaries, unchecked external/runtime contracts, concurrency/lifecycle fixes, or multi-file refactors), also run the `clean-room-audit` skill before claiming completion; skip it for low-risk edits.

## Ask First (Escalation Boundaries)

Pause and confirm with the user before:
- Making breaking changes to persisted data formats or public interfaces/contracts.
- Adding new dependencies or relaxing safety, security, or platform boundaries.
- Performing destructive operations or mutating external infrastructure/deployments.
- Pushing to branches that trigger automated releases or live deployments.

## Git & Secrets Boundaries

- **Never push directly to `main`** (or any protected/release branch).
- **Never print, commit, or hardcode secrets**, tokens, credentials, or local environment files.
- Use topic branches (`feat/...`, `fix/...`, `perf/...`, `chore/...`) and Conventional Commits (`feat(scope):`, `fix(scope):`, `perf(scope):`, `refactor(scope):`, `test:`, `chore(scope):`).
