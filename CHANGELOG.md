# Changelog

All notable changes to Project AETHER will be documented in this file.

## [Unreleased]

### Changed
- **BREAKING — `Crypto.encrypt_aead`/`Crypto.decrypt_aead` now implement real
  RFC 8439 ChaCha20-Poly1305** (Poly1305 one-time key from the counter-0
  ChaCha20 block, padded AAD/ciphertext framing, 16-byte tag). Earlier
  versions appended a 32-byte HMAC-SHA256 tag, so **tokens encrypted by
  earlier versions will not decrypt** (and new tokens will not decrypt on
  old versions); re-encrypt stored tokens. The API signatures are
  unchanged: tokens are still `base64(ciphertext || tag)`, now with a
  16-byte tag. Key/nonce strings are still SHA-256-normalized to 32/12
  bytes — that hashing is not a password KDF (use `Crypto.pbkdf2` for
  passphrases) and the nonce must still be unique per message under the
  same key (e.g. a fresh `Crypto.random_hex(12)`).
- `AgentGuard.check_input` scanner hardened: normalization (zero-width/
  control stripping, homoglyph/full-width folding, leetspeak,
  punctuation/spaced-letter/repeated-letter collapse), encoding decode
  attempts (base64, hex, percent, HTML entities, `\uXXXX`, ROT13),
  expanded English + Roman Urdu/Urdu-script synonyms, and category
  scoring where an override plus a disclosure request together cross
  the blocking threshold. It remains a heuristic first layer only, not
  a guarantee of safety.

The version of record is the one in `Cargo.toml`. Earlier documents referred to
"2.0.0-LTS" / "2.0.0-PROD", but no such Cargo release existed; as of 1.1.0 all
user-facing documents are unified on the Cargo version.

## [1.1.0] - 2026-12-28

### Security
- Closed a sandbox network escape: Http/WebSocket/Actor/Rpc natives are now
  gated behind the sandbox network policy, including redirect hops and
  operations on already-open connections.
- Nested sandbox capabilities are intersected with the parent policy (a child
  sandbox can no longer widen its own privileges); added an `allow_env`
  capability and gated `Sys.env` behind it, closing an environment/API-key
  leak (including via `AI.complete`).
- Replaced time+counter `random_hex` with OS CSPRNG output
  (`/dev/urandom` / `BCryptGenRandom`), fail-closed; WebSocket keys also use
  the CSPRNG.
- Added AgentGuard proof-gated agent firewall, SHA-256 flight recorder, and a
  SARIF-emitting taint analyzer.
- Added regression tests for the sandbox escapes above.

### Fixed
- CI: resolved clippy warnings (`-D warnings`, default and
  `--no-default-features` builds) and failing tests.
- `Cargo.lock` is now committed (removed from `.gitignore`) so builds and CI
  caches are reproducible; CI cache keys hash the lockfile.
- Release profile uses thin LTO instead of fat LTO, substantially reducing
  release/CI build time at a small potential runtime cost.
- Documentation honesty: removed "faster than C++" / "33x Python" performance
  claims (non-equivalent benchmark workloads — see README "Performance"
  section), unified version references on 1.1.0, and made `aether bench`
  report only locally measured timings with no hardcoded cross-language
  comparison or production-readiness verdict.

## [0.2.0] - 2026-07-13

### Added
- Full type checker with Hindley-Milner static inference (Int, Float, Bool, String, Char, Unit).
- Unification algorithms with occurs checks to prevent infinite/recursive types.
- Subtyping variance rules (covariant, contravariant, invariant).
- Module namespace system featuring module path resolution, selective, wildcard, and renamed imports, and shadowing rules.
- High-resolution diagnostics reporting formatting source code lines with caret indicators.
- 47 new documentation manuals and example programs.

### Changed
- Integrated module (mod) and import (use) statement structures inside the parser.
- Improved error recovery loop limits on lexer, parser, and type checking compilation passes.

## [0.1.0] - 2026-07-11
### Added
- Complete compiler core.
- CRDT library (GCounter, GSet, PNCounter, ORSet) with join-semilattice validation tests.
- Toolchain CLI supporting init, build, run, test, and benchmark commands.
