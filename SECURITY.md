# Security Policy

## Scope and Trust Boundaries

HexCore isolates untrusted model reasoning, generated scripts, and tool execution behind explicit physical and compile-time boundaries:

1. **Zero-secret sandboxes**: Raw API keys, OAuth tokens, and signing credentials never enter `hexcore-core`, the WebAssembly (WASM) script sandbox, or the OS tool sandbox. Outbound credentials are substituted only at the external L7 egress proxy inside the split-trust supervisor.
2. **Concrete runtime-value gating**: Every tool invocation, whether direct from the model or bridged from an inner WASM script, evaluates resolved runtime arguments through the `Deny > Confirm > Guide > Transform > Proceed` lattice before minting a `RuntimeGatedProof` token. Static AST inspection alone is never treated as a security boundary.
3. **Kernel deny-by-default confinement**: Subprocess tools and external Model Context Protocol (MCP) server processes run under OS kernel isolation (Linux Bubblewrap, Landlock, and `seccomp-bpf`; macOS Seatbelt; Windows restricted tokens) with `.git` and credential directories locked read-only or denied. Execution refuses to proceed if sandboxing cannot be applied.
4. **Plaintext local auditability**: Local event logs remain inspectable in plaintext without secret-bearing payloads so security audits do not depend on server-encrypted blobs.

## Reporting a Vulnerability

Please report suspected vulnerabilities privately to `@kmosoti` via GitHub Security Advisories (`Security -> Advisories -> Report a vulnerability`) rather than opening a public issue. Include:

- Affected component or boundary (`hexcore-core`, port contract, WASM bridge, OS sandbox, or supervisor proxy).
- Minimal reproduction inputs or proof-of-concept trace.
- Observed failure vs. expected containment invariant.

Reports are acknowledged within 72 hours. Fixes land with regression fixtures before public disclosure.
