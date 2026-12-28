# Security Policy

## Supported Versions
We support security updates for the following versions:
- `1.x` (Active security patching)

## Cryptography and AgentGuard notes

- `Crypto.encrypt_aead`/`Crypto.decrypt_aead` implement RFC 8439
  ChaCha20-Poly1305 with a 16-byte Poly1305 tag
  (`base64(ciphertext || tag)`). Tokens produced by earlier Aether
  versions, which used a 32-byte HMAC-SHA256 tag, are incompatible and
  must be re-encrypted. Key and nonce strings are SHA-256-normalized to
  32/12 bytes; that is not a password KDF (derive passphrase keys with
  `Crypto.pbkdf2`) and the nonce must be unique for every message under
  the same key — reusing a (key, nonce) pair breaks ChaCha20-Poly1305
  confidentiality and authenticity. Use a fresh random nonce such as
  `Crypto.random_hex(12)` per message.
- `AgentGuard.check_input` is a heuristic, offline first layer for
  prompt-injection/jailbreak/SQLi/command-injection/traversal patterns
  (with obfuscation normalization and encoding decode attempts). A
  `safe` result only means no known pattern matched; it is not a proof
  of safety. Keep tool allowlists, call budgets, sandboxing and
  policy/human approval as the enforcing layers.

## Reporting a Vulnerability
Please do not report security vulnerabilities via public GitHub issues. Instead, email reports to `security@aether-lang.org`. We aim to acknowledge receipt within 48 hours and provide a fix or mitigation plan within 7 days.
