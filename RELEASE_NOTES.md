# Release Notes: AETHER v1.1.0

AETHER 1.1.0 is the current release (version of record: `Cargo.toml`).
Earlier documents mentioned "2.0.0-LTS" / "1.0.0 Stable Production"; those
version labels never corresponded to a Cargo release and have been retired —
see `CHANGELOG.md` for the full 1.1.0 entry.

## Highlights

1. **Sandbox security fixes**: network natives (Http/WebSocket/Actor/Rpc) are
   gated by the sandbox network policy including redirect hops; nested
   sandboxes can only narrow, never widen, parent capabilities; `Sys.env` is
   behind an explicit `allow_env` capability; randomness now comes from the
   OS CSPRNG, fail-closed.
2. **Verifiable agent security**: AgentGuard proof-gated tool execution,
   SHA-256 hash-chained flight recorder, and SARIF taint analysis.
3. **CI and build health**: clippy-clean under `-D warnings` (default and
   headless builds), `Cargo.lock` committed for reproducible builds, thin LTO
   for much faster release builds.
4. **Honest performance documentation**: previous "faster than C++" claims
   were withdrawn — the workloads were not equivalent. Native Rust kernels
   (vector/tensor/DataFrame) are fast; general VM code is comparable to or
   slower than CPython. See the README "Performance" section for methodology.
5. **Platform features** (from earlier development): self-update engine with
   SHA-256 validation and rollback, library registry/package manager, formal
   EBNF specification, standard library bundle, and cross-platform installers
   for Windows, Linux, and macOS.
