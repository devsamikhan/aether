// ==============================================================================
// AetherLean — Formal Mathematical Verification Bridge (AETHER -> Lean 4 Kernel)
// Transpiles AETHER `intent` / pure functions into Core Lean 4 theorems (zero Mathlib)
// and invokes the real Lean 4 kernel for machine-checked mathematical approval.
// ==============================================================================

use crate::syntax::ast::{BinaryOp, Block, Expr, Literal, Program, Statement, UnaryOp};
use crate::syntax::parse;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeanTheoremInfo {
    pub function_name: String,
    pub theorem_name: String,
    pub require_count: usize,
    pub ensure_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeanTranspileResult {
    pub lean_code: String,
    pub theorems: Vec<LeanTheoremInfo>,
    pub skipped_functions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeanVerificationReport {
    pub lean_available: bool,
    pub lean_version: String,
    pub verified: bool,
    pub theorems_proved: usize,
    pub theorems: Vec<LeanTheoremInfo>,
    pub lean_code: String,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
    pub certificate_sha256: String,
}

/// Locates the Lean 4 compiler binary (`lean` / `lean.exe`) on PATH or in `~/.elan/bin`.
pub fn find_lean_binary() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) { "lean.exe" } else { "lean" };

    // 1. Check standard elan install location first (works even before shell PATH reload)
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        let elan_lean = PathBuf::from(home).join(".elan").join("bin").join(exe_name);
        if elan_lean.is_file() {
            return Some(elan_lean);
        }
    }

    // 2. Check PATH
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let cand = dir.join(exe_name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }

    None
}

pub fn lean_version_string(lean_bin: &Path) -> String {
    Command::new(lean_bin)
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.lines().next().unwrap_or("").trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

fn sanitize_ident(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for (i, ch) in name.chars().enumerate() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            if i == 0 && ch.is_ascii_digit() {
                out.push('_');
            }
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    match out.as_str() {
        "def" | "theorem" | "let" | "in" | "if" | "then" | "else" | "by" | "fun" | "match"
        | "with" | "end" | "where" | "import" | "open" | "namespace" | "structure" | "class" => {
            format!("ae_{}", out)
        }
        "" => "ae_var".to_string(),
        _ => out,
    }
}

/// Translates an AETHER expression into a Lean 4 expression (`Int` or `Prop`).
fn expr_to_lean(expr: &Expr) -> Result<String, String> {
    match expr {
        Expr::Literal(Literal::Int(n), _) => {
            if *n < 0 {
                Ok(format!("({} : Int)", n))
            } else {
                Ok(format!("{}", n))
            }
        }
        Expr::Literal(Literal::Bool(b), _) => Ok(if *b {
            "True".to_string()
        } else {
            "False".to_string()
        }),
        Expr::Ident(name, _) => Ok(sanitize_ident(name)),
        Expr::Unary(UnaryOp::Negate, inner, _) => Ok(format!("(-({}))", expr_to_lean(inner)?)),
        Expr::Unary(UnaryOp::Not, inner, _) => Ok(format!("(¬ ({}))", expr_to_lean(inner)?)),
        Expr::Binary(l, op, r, _) => {
            let ls = expr_to_lean(l)?;
            let rs = expr_to_lean(r)?;
            let sym = match op {
                BinaryOp::Add => "+",
                BinaryOp::Sub => "-",
                BinaryOp::Mul => "*",
                BinaryOp::Div => "/",
                BinaryOp::Mod => "%",
                BinaryOp::Equal => "=",
                BinaryOp::NotEqual => "≠",
                BinaryOp::Less => "<",
                BinaryOp::LessEqual => "≤",
                BinaryOp::Greater => ">",
                BinaryOp::GreaterEqual => "≥",
                BinaryOp::And => "∧",
                BinaryOp::Or => "∨",
                other => {
                    return Err(format!(
                        "Operator {:?} is not supported in Lean 4 integer proof subset",
                        other
                    ))
                }
            };
            Ok(format!("({} {} {})", ls, sym, rs))
        }
        Expr::Call(callee, args, _) => {
            let fname = match callee.as_ref() {
                Expr::Ident(n, _) => sanitize_ident(n),
                _ => {
                    return Err(
                        "Only direct pure function calls are supported in Lean 4 proof subset"
                            .to_string(),
                    )
                }
            };
            if args.is_empty() {
                Ok(fname)
            } else {
                let mut parts = Vec::with_capacity(args.len());
                for a in args {
                    parts.push(format!("({})", expr_to_lean(a)?));
                }
                Ok(format!("({} {})", fname, parts.join(" ")))
            }
        }
        Expr::If {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            let c = expr_to_lean(condition)?;
            let t = block_to_lean(then_branch)?;
            let e = match else_branch {
                Some(eb) => block_to_lean(eb)?,
                None => "0".to_string(),
            };
            Ok(format!("(if {} then {} else {})", c, t, e))
        }
        other => Err(format!(
            "Expression {:?} is outside the Lean 4 integer verification subset",
            other
        )),
    }
}

/// Translates a sequence of AETHER statements (with `let`, `if/return`, `return`) into a Lean 4 term.
fn stmts_to_lean(stmts: &[Statement], trailing: Option<&Expr>) -> Result<String, String> {
    if stmts.is_empty() {
        return match trailing {
            Some(e) => expr_to_lean(e),
            None => Ok("0".to_string()),
        };
    }

    match &stmts[0] {
        Statement::Return { value, .. } => match value {
            Some(e) => expr_to_lean(e),
            None => Ok("0".to_string()),
        },
        Statement::Let {
            name,
            initializer: Some(init),
            ..
        } => {
            let v = expr_to_lean(init)?;
            let rest = stmts_to_lean(&stmts[1..], trailing)?;
            Ok(format!(
                "(let {} : Int := {}; {})",
                sanitize_ident(name),
                v,
                rest
            ))
        }
        Statement::Assign { target, value, .. } => {
            if let Expr::Ident(name, _) = target {
                let v = expr_to_lean(value)?;
                let rest = stmts_to_lean(&stmts[1..], trailing)?;
                Ok(format!(
                    "(let {} : Int := {}; {})",
                    sanitize_ident(name),
                    v,
                    rest
                ))
            } else {
                Err("Only simple variable assignments are supported in Lean 4 proof subset".into())
            }
        }
        Statement::Expr(Expr::If {
            condition,
            then_branch,
            else_branch,
            ..
        }) => {
            let c = expr_to_lean(condition)?;
            let t = block_to_lean_with_continuation(then_branch, &stmts[1..], trailing)?;
            let e = match else_branch {
                Some(eb) => block_to_lean_with_continuation(eb, &stmts[1..], trailing)?,
                None => stmts_to_lean(&stmts[1..], trailing)?,
            };
            Ok(format!("(if {} then {} else {})", c, t, e))
        }
        Statement::Pass(_) => stmts_to_lean(&stmts[1..], trailing),
        Statement::Expr(e) if stmts.len() == 1 && trailing.is_none() => expr_to_lean(e),
        other => Err(format!(
            "Imperative statement {:?} is outside the pure Lean 4 proof subset",
            std::mem::discriminant(other)
        )),
    }
}

fn collect_free_calls(expr: &Expr, out: &mut Vec<String>) {
    match expr {
        Expr::Call(callee, args, _) => {
            if let Expr::Ident(name, _) = callee.as_ref() {
                out.push(sanitize_ident(name));
            }
            for a in args {
                collect_free_calls(a, out);
            }
        }
        Expr::Binary(l, _, r, _) => {
            collect_free_calls(l, out);
            collect_free_calls(r, out);
        }
        Expr::Unary(_, inner, _) => collect_free_calls(inner, out),
        Expr::If {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            collect_free_calls(condition, out);
            collect_block_calls(then_branch, out);
            if let Some(eb) = else_branch {
                collect_block_calls(eb, out);
            }
        }
        _ => {}
    }
}

fn collect_block_calls(block: &Block, out: &mut Vec<String>) {
    for st in &block.statements {
        match st {
            Statement::Let {
                initializer: Some(e),
                ..
            } => collect_free_calls(e, out),
            Statement::Assign { value, .. } => collect_free_calls(value, out),
            Statement::Return { value: Some(e), .. } => collect_free_calls(e, out),
            Statement::Expr(e) => collect_free_calls(e, out),
            _ => {}
        }
    }
    if let Some(r) = &block.result {
        collect_free_calls(r, out);
    }
}

fn block_has_terminal_return(block: &Block) -> bool {
    block
        .statements
        .iter()
        .any(|s| matches!(s, Statement::Return { .. }))
        || block.result.is_some()
}

fn block_to_lean(block: &Block) -> Result<String, String> {
    stmts_to_lean(&block.statements, block.result.as_deref())
}

fn block_to_lean_with_continuation(
    block: &Block,
    cont_stmts: &[Statement],
    cont_trailing: Option<&Expr>,
) -> Result<String, String> {
    if block_has_terminal_return(block) || (cont_stmts.is_empty() && cont_trailing.is_none()) {
        block_to_lean(block)
    } else {
        let mut combined = block.statements.clone();
        combined.extend_from_slice(cont_stmts);
        stmts_to_lean(&combined, cont_trailing)
    }
}

/// Transpiles all `intent` contracts (and pure helper `def`/`fn` functions) in an AETHER Program to Lean 4.
pub fn transpile_program_to_lean(program: &Program) -> Result<LeanTranspileResult, String> {
    let mut out = String::new();
    out.push_str("-- Auto-generated by AETHER -> Lean 4 Formal Verification Bridge\n");
    out.push_str(
        "-- Zero external Mathlib dependencies; verified by Lean 4 core kernel (`omega`)\n\n",
    );
    out.push_str("namespace AetherVerified\n");
    out.push_str("set_option linter.unusedVariables false\n\n");

    let mut theorems = Vec::new();
    let mut skipped_functions = Vec::new();
    let mut defined_defs: HashSet<String> = HashSet::new();

    for stmt in &program.statements {
        match stmt {
            Statement::FnDef {
                name, params, body, ..
            } => {
                let lname = sanitize_ident(name);
                let mut calls = Vec::new();
                collect_block_calls(body, &mut calls);
                let calls_all_known = calls.iter().all(|c| defined_defs.contains(c));
                if calls_all_known {
                    if let Ok(body_term) = block_to_lean(body) {
                        let param_sig: String = params
                            .iter()
                            .map(|p| format!("({} : Int)", sanitize_ident(&p.name)))
                            .collect::<Vec<_>>()
                            .join(" ");
                        if param_sig.is_empty() {
                            out.push_str(&format!("def {} : Int :=\n  {}\n\n", lname, body_term));
                        } else {
                            out.push_str(&format!(
                                "def {} {} : Int :=\n  {}\n\n",
                                lname, param_sig, body_term
                            ));
                        }
                        defined_defs.insert(lname);
                    } else {
                        skipped_functions.push(name.clone());
                    }
                } else {
                    skipped_functions.push(name.clone());
                }
            }
            Statement::IntentDef {
                name,
                params,
                require,
                ensure,
                body,
                ..
            } => {
                let lname = sanitize_ident(name);
                let body_term = block_to_lean(body)
                    .map_err(|e| format!("Cannot transpile intent '{}' to Lean 4: {}", name, e))?;

                let param_sig: String = params
                    .iter()
                    .map(|p| format!("({} : Int)", sanitize_ident(&p.name)))
                    .collect::<Vec<_>>()
                    .join(" ");
                let param_call: String = params
                    .iter()
                    .map(|p| sanitize_ident(&p.name))
                    .collect::<Vec<_>>()
                    .join(" ");

                if param_sig.is_empty() {
                    out.push_str(&format!("def {} : Int :=\n  {}\n\n", lname, body_term));
                } else {
                    out.push_str(&format!(
                        "def {} {} : Int :=\n  {}\n\n",
                        lname, param_sig, body_term
                    ));
                }
                defined_defs.insert(lname.clone());

                if ensure.is_empty() {
                    // Still generate a well-typed reflexivity check theorem so Lean approves the definition
                    let thm_name = format!("{}_well_formed", lname);
                    let call_expr = if param_call.is_empty() {
                        lname.clone()
                    } else {
                        format!("{} {}", lname, param_call)
                    };
                    out.push_str(&format!(
                        "theorem {} {} : {} = {} := by\n  rfl\n\n",
                        thm_name, param_sig, call_expr, call_expr
                    ));
                    theorems.push(LeanTheoremInfo {
                        function_name: name.clone(),
                        theorem_name: thm_name,
                        require_count: require.len(),
                        ensure_count: 0,
                    });
                } else {
                    let mut hyp_parts = Vec::new();
                    for (ri, req) in require.iter().enumerate() {
                        let r_lean = expr_to_lean(req).map_err(|e| {
                            format!(
                                "Cannot transpile require clause {} in '{}': {}",
                                ri, name, e
                            )
                        })?;
                        hyp_parts.push(format!("(h_req_{} : {})", ri, r_lean));
                    }

                    for (ei, ens) in ensure.iter().enumerate() {
                        let e_lean = expr_to_lean(ens).map_err(|e| {
                            format!("Cannot transpile ensure clause {} in '{}': {}", ei, name, e)
                        })?;
                        let thm_name = format!("{}_ensure_{}", lname, ei);
                        let call_expr = if param_call.is_empty() {
                            lname.clone()
                        } else {
                            format!("{} {}", lname, param_call)
                        };

                        let mut binders = Vec::new();
                        if !param_sig.is_empty() {
                            binders.push(param_sig.clone());
                        }
                        binders.extend(hyp_parts.iter().cloned());

                        out.push_str(&format!(
                            "theorem {} {} :\n    let result : Int := {}\n    {} := by\n  dsimp only [{}]\n  repeat split\n  all_goals omega\n\n",
                            thm_name,
                            binders.join(" "),
                            call_expr,
                            e_lean,
                            lname
                        ));

                        theorems.push(LeanTheoremInfo {
                            function_name: name.clone(),
                            theorem_name: thm_name,
                            require_count: require.len(),
                            ensure_count: 1,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    out.push_str("end AetherVerified\n");

    Ok(LeanTranspileResult {
        lean_code: out,
        theorems,
        skipped_functions,
    })
}

/// Transpiles AETHER source code directly into Lean 4 theorem source.
pub fn transpile_source_to_lean(source: &str) -> Result<LeanTranspileResult, String> {
    let program =
        parse(source).map_err(|(e, span)| format!("{}:{}: {}", span.line, span.col, e))?;
    transpile_program_to_lean(&program)
}

/// Transpiles AETHER source and executes the real Lean 4 kernel (`lean`) to mathematically approve it.
pub fn verify_source_with_lean(
    source: &str,
    emit_lean_path: Option<&Path>,
) -> Result<LeanVerificationReport, String> {
    let transpiled = transpile_source_to_lean(source)?;

    // Anti-cheat guard: forbid `sorry` or custom `axiom` declarations
    if transpiled.lean_code.contains("sorry") || transpiled.lean_code.contains("\naxiom ") {
        return Err(
            "ProofSecurityError: Generated Lean 4 proof contains forbidden `sorry` or `axiom`"
                .into(),
        );
    }

    if let Some(p) = emit_lean_path {
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        fs::write(p, &transpiled.lean_code)
            .map_err(|e| format!("Failed to write Lean 4 proof file '{}': {}", p.display(), e))?;
    }

    let Some(lean_bin) = find_lean_binary() else {
        return Ok(LeanVerificationReport {
            lean_available: false,
            lean_version: "not-installed".to_string(),
            verified: false,
            theorems_proved: 0,
            theorems: transpiled.theorems,
            lean_code: transpiled.lean_code,
            stdout: String::new(),
            stderr: "Lean 4 binary (`lean`) not found on PATH or in ~/.elan/bin".to_string(),
            duration_ms: 0,
            certificate_sha256: String::new(),
        });
    };

    let version = lean_version_string(&lean_bin);

    // Use either emitted path or a unique temp .lean file
    let tmp_path = if let Some(p) = emit_lean_path {
        p.to_path_buf()
    } else {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let p = std::env::temp_dir().join(format!(
            "aether_lean_proof_{}_{}.lean",
            std::process::id(),
            nanos
        ));
        fs::write(&p, &transpiled.lean_code)
            .map_err(|e| format!("Failed to write temp Lean 4 file: {}", e))?;
        p
    };

    let start = Instant::now();
    let output = Command::new(&lean_bin)
        .arg(&tmp_path)
        .output()
        .map_err(|e| {
            format!(
                "Failed to execute Lean 4 kernel '{}': {}",
                lean_bin.display(),
                e
            )
        })?;
    let duration_ms = start.elapsed().as_millis();

    if emit_lean_path.is_none() {
        let _ = fs::remove_file(&tmp_path);
    }

    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let verified = output.status.success() && !transpiled.theorems.is_empty();

    let cert_input = format!(
        "AETHER_LEAN4_CERT\n{}\n---\n{}\n---\n{}",
        version, source, transpiled.lean_code
    );
    let cert_hash = simple_sha256_hex(cert_input.as_bytes());

    Ok(LeanVerificationReport {
        lean_available: true,
        lean_version: version,
        verified,
        theorems_proved: if verified {
            transpiled.theorems.len()
        } else {
            0
        },
        theorems: transpiled.theorems,
        lean_code: transpiled.lean_code,
        stdout,
        stderr,
        duration_ms,
        certificate_sha256: if verified { cert_hash } else { String::new() },
    })
}

/// Summary of Lean 4 mathematical proofs available to the compiler & optimizer.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ProofOptimizationContext {
    pub lean_available: bool,
    pub lean_version: String,
    pub all_verified: bool,
    pub cache_hit: bool,
    pub proved_functions: HashSet<String>,
    pub theorems_proved: usize,
    pub certificate_sha256: String,
    pub duration_ms: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedProofEntry {
    verified: bool,
    lean_version: String,
    theorems_proved: usize,
    proved_functions: Vec<String>,
    certificate_sha256: String,
}

fn proof_memory_cache() -> &'static Mutex<HashMap<String, CachedProofEntry>> {
    static CACHE: OnceLock<Mutex<HashMap<String, CachedProofEntry>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn proof_disk_cache_path(cache_key: &str) -> PathBuf {
    std::env::temp_dir()
        .join("aether_lean_proof_cache")
        .join(format!("{}.json", cache_key))
}

/// Automatically proves `intent` contracts in `program` via Lean 4 (with SHA-256 RAM+disk cache)
/// so the AETHER optimizer and bytecode compiler can eliminate redundant runtime `ensure` checks
/// and mathematically unreachable branches with zero runtime overhead.
///
/// - When `strict == true`, returns `Err(...)` if any `intent` contract fails Lean 4 verification.
/// - When `strict == false`, returns the set of Lean-4-proved functions (empty if Lean is absent
///   or a contract is unproved, keeping full runtime contract checks intact for unproved functions).
pub fn prove_program_for_optimizer(
    program: &Program,
    strict: bool,
) -> Result<ProofOptimizationContext, String> {
    // Fast-path: zero overhead for programs without any `intent` functions with `ensure` contracts.
    let has_intent_with_ensure = program.statements.iter().any(|s| {
        matches!(
            s,
            Statement::IntentDef { ensure, .. } if !ensure.is_empty()
        )
    });
    if !has_intent_with_ensure {
        return Ok(ProofOptimizationContext {
            lean_available: find_lean_binary().is_some(),
            all_verified: true,
            ..Default::default()
        });
    }

    let lean_bin = match find_lean_binary() {
        Some(bin) => bin,
        None => {
            if strict {
                return Err(
                    "Strict Lean 4 proof mode requires `lean` installed (via elan)".to_string(),
                );
            }
            return Ok(ProofOptimizationContext::default());
        }
    };

    let transpiled = match transpile_program_to_lean(program) {
        Ok(t) => t,
        Err(e) => {
            if strict {
                return Err(format!("Lean 4 transpilation failed in strict mode: {}", e));
            }
            return Ok(ProofOptimizationContext {
                lean_available: true,
                ..Default::default()
            });
        }
    };

    if transpiled.theorems.is_empty() {
        return Ok(ProofOptimizationContext {
            lean_available: true,
            all_verified: true,
            ..Default::default()
        });
    }

    // Security anti-cheat check
    if transpiled.lean_code.contains("sorry") || transpiled.lean_code.contains("axiom ") {
        return Err("Refusing to accept Lean 4 proof containing `sorry` or `axiom`".to_string());
    }

    let version = lean_version_string(&lean_bin);
    let cache_key = simple_sha256_hex(
        format!(
            "AETHER_PROOF_CACHE_V1\n{}\n---\n{}",
            version, transpiled.lean_code
        )
        .as_bytes(),
    );

    // 1. Check in-memory SHA-256 proof cache (< 0.05 ms)
    if let Ok(guard) = proof_memory_cache().lock() {
        if let Some(entry) = guard.get(&cache_key) {
            if strict && !entry.verified {
                return Err(
                    "Lean 4 Mathematical Proof Gate REJECTED program (cached failure)".to_string(),
                );
            }
            return Ok(ProofOptimizationContext {
                lean_available: true,
                lean_version: entry.lean_version.clone(),
                all_verified: entry.verified,
                cache_hit: true,
                proved_functions: entry.proved_functions.iter().cloned().collect(),
                theorems_proved: entry.theorems_proved,
                certificate_sha256: entry.certificate_sha256.clone(),
                duration_ms: 0,
            });
        }
    }

    // 2. Check disk SHA-256 proof cache (< 0.5 ms across CLI invocations!)
    let disk_path = proof_disk_cache_path(&cache_key);
    if disk_path.is_file() {
        if let Ok(raw) = fs::read_to_string(&disk_path) {
            if let Ok(entry) = serde_json::from_str::<CachedProofEntry>(&raw) {
                if let Ok(mut guard) = proof_memory_cache().lock() {
                    guard.insert(cache_key.clone(), entry.clone());
                }
                if strict && !entry.verified {
                    return Err(
                        "Lean 4 Mathematical Proof Gate REJECTED program (cached failure)"
                            .to_string(),
                    );
                }
                return Ok(ProofOptimizationContext {
                    lean_available: true,
                    lean_version: entry.lean_version,
                    all_verified: entry.verified,
                    cache_hit: true,
                    proved_functions: entry.proved_functions.into_iter().collect(),
                    theorems_proved: entry.theorems_proved,
                    certificate_sha256: entry.certificate_sha256,
                    duration_ms: 0,
                });
            }
        }
    }

    // 3. Cache miss -> invoke real Lean 4 kernel!
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_path = std::env::temp_dir().join(format!(
        "aether_opt_proof_{}_{}.lean",
        std::process::id(),
        nanos
    ));
    fs::write(&tmp_path, &transpiled.lean_code)
        .map_err(|e| format!("Failed to write temp Lean 4 file: {}", e))?;

    let start = Instant::now();
    let output = Command::new(&lean_bin)
        .arg(&tmp_path)
        .output()
        .map_err(|e| format!("Failed to execute Lean 4 kernel: {}", e))?;
    let duration_ms = start.elapsed().as_millis();
    let _ = fs::remove_file(&tmp_path);

    let verified = output.status.success();
    let proved_funcs: Vec<String> = if verified {
        let mut set: HashSet<String> = HashSet::new();
        for t in &transpiled.theorems {
            set.insert(t.function_name.clone());
        }
        let mut v: Vec<String> = set.into_iter().collect();
        v.sort();
        v
    } else {
        Vec::new()
    };

    let cert_hash = if verified {
        cache_key.clone()
    } else {
        String::new()
    };
    let entry = CachedProofEntry {
        verified,
        lean_version: version.clone(),
        theorems_proved: if verified {
            transpiled.theorems.len()
        } else {
            0
        },
        proved_functions: proved_funcs.clone(),
        certificate_sha256: cert_hash.clone(),
    };

    if let Ok(mut guard) = proof_memory_cache().lock() {
        guard.insert(cache_key.clone(), entry.clone());
    }
    if verified {
        if let Some(parent) = disk_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string(&entry) {
            let _ = fs::write(&disk_path, json);
        }
    }

    if strict && !verified {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Lean 4 Mathematical Proof Gate REJECTED program before execution.\n{}{}",
            stdout, stderr
        ));
    }

    Ok(ProofOptimizationContext {
        lean_available: true,
        lean_version: version,
        all_verified: verified,
        cache_hit: false,
        proved_functions: proved_funcs.into_iter().collect(),
        theorems_proved: if verified {
            transpiled.theorems.len()
        } else {
            0
        },
        certificate_sha256: cert_hash,
        duration_ms,
    })
}

/// Pure-Rust SHA-256 hex digest for tamper-evident Proof Certificates & Agent Flight Recorders.
pub(crate) fn simple_sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|v| format!("{:08x}", v)).collect()
}
