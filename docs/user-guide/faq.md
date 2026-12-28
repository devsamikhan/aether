# AETHER: Frequently Asked Questions (FAQ)

## 1. What makes AETHER different from Python and Rust?
AETHER combines the best of both worlds:
- **Developer Ergonomics**: Python-style concise syntax, dynamic lists and dictionaries, comprehensions, and zero boilerplate.
- **Built-in AI stack + agent security**: Tensor/ML/NN/LLM/SQL/Vector/Graph in one binary, plus AgentGuard proof-gated tool execution, a SHA-256 flight recorder, and SARIF taint analysis. Native Rust kernels (vector/tensor) are fast; general VM code is comparable to or slower than CPython — AETHER does not claim to beat C++ (see README "Performance").
- **Novel Computing Paradigms**: Built-in state vector Quantum Simulation, Multiverse branching, Declarative Intent Contracts, CRDTs, and hot code reloading.

---

## 2. Does AETHER require external dependencies or runtimes?
Your AETHER program can be packaged as a single standalone binary, so the target machine needs no separate AETHER runtime or Python interpreter. There is no Python interpreter, no JVM, no Node.js runtime, and no external C/C++ libraries required.

---

## 3. How does AETHER's Quantum Simulator work?
AETHER models qubits as complex amplitudes in Hilbert space with double-precision IEEE 754 floating-point accuracy. It supports unitary transformations (Hadamard, Pauli X/Y/Z, CNOT, Phase, Rotation) and probabilistic wavefunction collapse via Born's rule.

---

## 4. How does AETHER beat C++ in Concurrency?
Traditional C++ threads are heavy OS threads (consuming 1MB to 8MB stack per thread). AETHER uses user-space M:N green fibers that consume less than 400 bytes per fiber, scheduled across worker threads using lock-free work-stealing deques.