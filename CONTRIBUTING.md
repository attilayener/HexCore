# Contributing to HexCore

HexCore uses colocated Jujutsu (`jj`) over Git, targets Rust `1.100.1` (`rust-toolchain.toml`), and licenses all contributions under the [Apache License, Version 2.0](LICENSE).

## Version Control Workflow

HexCore maintains a colocated Jujutsu and Git repository on `main`. Use `jj --no-pager` for automated and scriptable commands:

```bash
jj --no-pager status
jj --no-pager new main -m "scope: concise change description"
jj --no-pager git push --bookmark <feature-bookmark>
```

Keep commits scoped to a single architectural boundary or specification deliverable.

## Architectural Laws

Contributions must preserve two foundational invariants:

1. **Inward dependency direction**: `hexcore-core` has zero I/O dependencies and zero workspace dependencies on ports or adapters. Adapters depend on `hexcore-ports`; only the composition root wires adapters together.
2. **Effect closure in the core**: State transitions in `hexcore-core` accept inputs and return deterministic `EffectCommand` values without touching clocks, filesystems, sockets, environment variables, randomness, or async executors.

## Documentation and Evidence Standards

- Write technical documentation in direct, mechanism-first prose: define explicit contracts, invariants, state ownership, and failure conditions rather than high-level labels.
- Distinguish observed vendor claims from locally verified HexCore measurements.
- Report verification honestly using explicit states (`passed`, `failed`, `not_run`, `skipped`, `inconclusive`). Never report an unrun check as passing.

## Licensing

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in HexCore is licensed under the Apache License, Version 2.0, without additional terms or conditions.
