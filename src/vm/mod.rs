pub mod actor;
pub mod agent_guard;
pub mod ai_engine;
pub mod bio;
pub mod bytecode;
pub mod bytecode_cache;
pub mod chem;
pub mod compiler;
pub mod compute;
pub mod crypto;
pub mod dataframe;
pub mod db;
pub mod fiber;
pub mod flow;
pub mod gpu;
pub mod graph;
pub mod hotreload;
pub mod interner;
pub mod interpreter;
pub mod lean_bridge;
pub mod llm;
pub mod ml;
pub mod net;
pub mod nn;
pub mod optimizer;
pub mod proof;
pub mod regex_engine;
pub mod rpc;
pub mod security;
pub mod sql;
pub mod stdlib;
pub mod swarm;
pub mod tensor;
pub mod timetravel;
pub mod timetravel_tui;
pub mod value;
pub mod vector;
pub mod vision;
pub mod wasm_runtime;

pub use bytecode::{Chunk, OpCode};
pub use compiler::BytecodeCompiler;
pub use interpreter::{TestRecord, VM};
pub use security::SecurityPolicy;
pub use value::{CompiledFunction, Value};

/// Executes an AETHER source string directly via automatic Lean 4 Proof-Guided
/// Optimization, AST/bytecode optimization, and VM execution.
pub fn run_source(source: &str) -> Result<Value, String> {
    let raw_program = crate::syntax::parse(source)
        .map_err(|(e, span)| format!("{}:{}: {}", span.line, span.col, e))?;
    let proof_ctx = lean_bridge::prove_program_for_optimizer(&raw_program, false)?;
    let (program, _stats) =
        optimizer::optimize_program_with_proofs(&raw_program, &proof_ctx.proved_functions);
    let compiler =
        BytecodeCompiler::new("<main>", 0).with_proved_intents(proof_ctx.proved_functions);
    let compiled_fn = compiler.compile(&program)?;
    let mut vm = VM::new();
    vm.interpret(compiled_fn)
}

/// Executes an AETHER source string in Strict Mathematical Proof Mode:
/// Lean 4 MUST prove all `intent` contracts before a single instruction runs,
/// and proved postconditions / unreachable branches are stripped for maximum speed.
pub fn run_source_verified(
    source: &str,
) -> Result<
    (
        Value,
        lean_bridge::ProofOptimizationContext,
        optimizer::OptimizationStats,
    ),
    String,
> {
    let raw_program = crate::syntax::parse(source)
        .map_err(|(e, span)| format!("{}:{}: {}", span.line, span.col, e))?;
    let proof_ctx = lean_bridge::prove_program_for_optimizer(&raw_program, true)?;
    let (program, stats) =
        optimizer::optimize_program_with_proofs(&raw_program, &proof_ctx.proved_functions);
    let compiler =
        BytecodeCompiler::new("<main>", 0).with_proved_intents(proof_ctx.proved_functions.clone());
    let compiled_fn = compiler.compile(&program)?;
    let mut vm = VM::new();
    let val = vm.interpret(compiled_fn)?;
    Ok((val, proof_ctx, stats))
}

/// Executes an AETHER source string inside a capability-restricted SecurityPolicy sandbox.
pub fn run_source_sandboxed(source: &str, policy: SecurityPolicy) -> Result<Value, String> {
    let raw_program = crate::syntax::parse(source)
        .map_err(|(e, span)| format!("{}:{}: {}", span.line, span.col, e))?;
    let proof_ctx = lean_bridge::prove_program_for_optimizer(&raw_program, false)?;
    let (program, _stats) =
        optimizer::optimize_program_with_proofs(&raw_program, &proof_ctx.proved_functions);
    let compiler =
        BytecodeCompiler::new("<main>", 0).with_proved_intents(proof_ctx.proved_functions);
    let compiled_fn = compiler.compile(&program)?;
    let mut vm = VM::new();
    vm.security_policy = policy;
    vm.interpret(compiled_fn)
}

/// Executes a self-contained AETHER bundle with preloaded virtual modules and embedded assets.
pub fn run_bundle(
    entry_source: &str,
    virtual_modules: std::collections::HashMap<String, String>,
    embedded_assets: std::collections::HashMap<String, Vec<u8>>,
) -> Result<Value, String> {
    let raw_program = crate::syntax::parse(entry_source)
        .map_err(|(e, span)| format!("{}:{}: {}", span.line, span.col, e))?;
    let proof_ctx = lean_bridge::prove_program_for_optimizer(&raw_program, false)?;
    let (program, _stats) =
        optimizer::optimize_program_with_proofs(&raw_program, &proof_ctx.proved_functions);
    let compiler =
        BytecodeCompiler::new("<main>", 0).with_proved_intents(proof_ctx.proved_functions);
    let compiled_fn = compiler.compile(&program)?;
    let mut vm = VM::new();
    vm.virtual_modules = virtual_modules;
    vm.embedded_assets = embedded_assets;
    vm.interpret(compiled_fn)
}
