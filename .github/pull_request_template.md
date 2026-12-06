## Summary

State the architectural change, specification update, or verification artifact in this pull request.

## Boundary and Invariant Checks

- [ ] **Hexagonal dependency direction preserved**: Dependencies point inward (`composition root -> adapters -> ports -> hexcore-core`).
- [ ] **Sans-I/O effect closure preserved**: No filesystem, network, clock, randomness, environment, or async runtime calls enter `hexcore-core`.
- [ ] **Day-Zero anti-patterns rejected**: No upfront full MCP schema dumps, no static-only script safety checks, no secret leakage into sandboxes, no opaque ciphertext local logs, and no shared worktree swarms without anti-mocking verification.
- [ ] **Honest evidence recorded**: Commands executed, exit statuses, and exact scope are documented (mark unchecked items `not_run`, never infer success).

## Verification Output

```text
# Paste exact commands run and observed results here.
```

## Licensing

By submitting this pull request, you agree that your contributions are licensed under the [Apache License, Version 2.0](LICENSE).
