# Project Invariants

These invariants describe **what must remain true and why** across the codebase. Update this file as concrete project invariants emerge — keep entries lean and outcome-focused.

## Core Logic & Architecture

- **Pure Core Isolation**: Keep core domain logic decoupled from platform, I/O, and presentation runtimes so it remains easy to reason about, port, and test in isolation.
- **Single Source of Truth & Single-Pass Enforcement**: Each state slice should have one authoritative owner. Enforce each validation, normalization, or capping rule once per execution path at the boundary that commits the state — do not duplicate checks across layers, because duplicated logic drifts and inflates changes.
- **Generated Code & Intentional Overrides**: Never hand-edit generated or vendored files. Where this repo intentionally diverges from upstream conventions or framework defaults, document the override in one place.

## Boundaries, Safety & Time

- **Trust-Boundary Authority**: Validate inputs and enforce invariants at the authoritative boundary — never trust unvalidated external data or caller-supplied assumptions.
- **Bounded Inputs & Work**: Enforce explicit bounds on external inputs, collections, allocations, and per-operation work rather than allowing unbounded growth or scans.
- **Explicit Unchecked-Boundary Contracts**: Any contract that bypasses the compiler or type system (e.g., dynamic calls, string-keyed IPC, external scripts, or cross-language/FFI interfaces) must keep all participating sides explicitly documented and aligned.
- **Monotonic Time & Stale-Work Cancellation**: Anchor time-based behavior to monotonic or wall-clock timestamps rather than accumulated tick drift. When state changes or stops, cancel or supersede stale scheduled work so updates never duplicate, race, or loop indefinitely.

## Performance, Resilience & Input

- **Lean Critical Path & Graceful Degradation**: Keep startup and primary runtime paths lean and responsive. Degrade gracefully when optional platform capabilities or external resources are unavailable; secondary failures must never break core functionality.
- **Visual Consistency & Non-Intrusive Input**: Keep visual/UX conventions in a single source of truth. Do not unintentionally intercept, block, or disrupt host input, keyboard focus, or user controls.

## Testing

- **Real Behavior & Failure Modes**: Prefer direct logic and integration tests that exercise real behavior over fragile mocks. Changes to trust boundaries, validation, state transitions, or concurrency should include negative/failure-case tests.
- **High-Signal Tests**: Keep tests as lean and non-repetitive as production code — verbose, boilerplate-heavy suites obscure which invariant is being verified and raise maintenance cost without adding confidence.
- **No Test-Only Production Hacks**: Never add test-only exports or production runtime guards solely to make tests pass.
