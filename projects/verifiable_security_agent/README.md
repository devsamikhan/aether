# AETHER Verifiable AI Security & Prompt-Injection Firewall Agent

Demonstrates AETHER's 3-pillar architecture for **AI Agents, Future Research, and Cybersecurity**:

- **Lean 4 Mathematical Policy Gate:** `authorize_risk_decision`, `enforce_rate_budget`, and `classify_threat_level` are proved by the real Lean 4 kernel before execution.
- **`AgentGuard` Proof-Gated Firewall:** Blocks prompt injection, jailbreaks, SQL injection, path traversal, unauthorized tool calls, and rate-budget exhaustion.
- **Tamper-Evident SHA-256 Flight Recorder:** Every allowed/blocked action is hash-chained and cryptographically verified via `AgentGuard.verify_ledger`.
- **Compile-Time Taint Analyzer + SARIF 2.1.0:** `aether audit --security --sarif report.sarif --strict` catches SQLi, path traversal, command injection, and hardcoded secrets before code ever runs.

## Commands
```powershell
# Run the verifiable AI security agent with Lean 4 proof gate
aether run --verified projects/verifiable_security_agent/security_firewall_agent.ae

# Audit the hardened agent (0 findings, exit 0)
aether audit --security --strict projects/verifiable_security_agent/security_firewall_agent.ae

# Audit the intentionally vulnerable sample & generate SARIF 2.1.0 (exit 1)
aether audit --security --strict --sarif findings.sarif projects/verifiable_security_agent/vulnerable_sample.ae
```
