# any_tag TODO

> PEAK

| Milestone | Scope                 | Outcome                        |
| --------- | --------------------- | ------------------------------ |
| M0        | Workspace foundation  | Compiling Rust workspace       |
| M1        | Core foundations      | Core types, errors, traits     |
| M2        | Identity engine       | Epochs and rolling identities  |
| M3        | Cryptographic sealing | Secure location encryption     |
| M4        | Beacon encoding       | Protocol-specific frame codecs |
| M5        | End-to-end simulation | Tag → Report → Owner           |
| M6        | Relay                 | HTTP API and SQLite            |
| M7        | FFI                   | Kotlin bindings                |
| M8        | Android SDK           | Working Android integration    |
| M9        | Hardware expansion    | Linux and embedded targets     |

## M0 — Workspace Foundation

- Step 1. Inspect the existing GitHub repository and local directory state.
- Step 2. Establish the root Cargo workspace.
- Step 3. Configure Rust 2024 and resolver 3.
- Step 4. Create the three initial crates.
- Step 5. Configure shared package metadata and dependencies.
- Step 6. Establish formatting and linting conventions.
- Step 7. Verify that all three crates compile and that workspace tests run.
- Step 8. Commit the foundation.
-

## M1 objectives

By the end of this milestone, we should have:

1. A working no_std library.
2. A deliberate module and visibility structure.
3. A foundational error-handling strategy.
4. Core domain types.
5. Clearly defined abstraction boundaries.
6. Unit and integration testing foundations.
7. Documentation conventions.

### M1 sequence

Checkpoint Work
|chekpoint|work|
|---------|---------------------------|
|M1.1| no_std library foundation|
|M1.2 | Module organization and visibility|
|M1.3| Error model|
|M1.4| Domain types and invariants|
|M1.5| Traits and abstraction boundaries|
|M1.6| Testing and documentation|
