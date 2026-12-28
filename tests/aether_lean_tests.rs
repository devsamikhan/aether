use aether::vm::lean_bridge::{
    find_lean_binary, transpile_source_to_lean, verify_source_with_lean,
};
use std::process::Command;

const VALID_CONTRACTS: &str = r#"
intent safe_withdraw(balance: Int, amount: Int) -> Int:
    require balance >= 0
    require amount > 0
    require amount <= balance
    ensure result >= 0
    ensure result == balance - amount
    return balance - amount

intent clamp_dosage_mg(raw_mg: Int) -> Int:
    require raw_mg >= 0
    ensure result >= 10
    ensure result <= 500
    if raw_mg < 10:
        return 10
    if raw_mg > 500:
        return 500
    return raw_mg

intent risk_tier(score: Int) -> Int:
    require score >= 0
    require score <= 100
    ensure result >= 0
    ensure result <= 2
    if score >= 70:
        return 2
    if score >= 40:
        return 1
    return 0
"#;

const BROKEN_CONTRACT: &str = r#"
intent broken_vault(balance: Int, amount: Int) -> Int:
    require balance >= 0
    require amount > 0
    ensure result >= 0
    return balance - amount
"#;

#[test]
fn test_lean_transpiler_zero_sorry_and_clean_theorems() {
    let res = transpile_source_to_lean(VALID_CONTRACTS).expect("transpilation should succeed");
    assert!(
        !res.lean_code.contains("sorry"),
        "Generated Lean 4 proof must never contain sorry"
    );
    assert!(
        !res.lean_code.contains("axiom"),
        "Generated Lean 4 proof must never contain axiom"
    );
    assert_eq!(res.theorems.len(), 6, "Expected 6 ensure theorems");
    assert!(res.lean_code.contains("def safe_withdraw"));
    assert!(res.lean_code.contains("def clamp_dosage_mg"));
    assert!(res.lean_code.contains("def risk_tier"));
}

#[test]
fn test_lean4_kernel_approves_valid_intent_contracts() {
    if find_lean_binary().is_none() {
        eprintln!("Skipping live Lean 4 kernel test: `lean` binary not installed");
        return;
    }

    let report =
        verify_source_with_lean(VALID_CONTRACTS, None).expect("Lean 4 verification call failed");
    assert!(
        report.verified,
        "Expected Lean 4 kernel to APPROVE valid contracts.\nstdout:\n{}\nstderr:\n{}\nlean:\n{}",
        report.stdout, report.stderr, report.lean_code
    );
    assert_eq!(report.theorems_proved, 6);
    assert_eq!(report.certificate_sha256.len(), 64);
    assert!(report.lean_version.contains("Lean"));
}

#[test]
fn test_lean4_kernel_rejects_broken_contract() {
    if find_lean_binary().is_none() {
        eprintln!("Skipping live Lean 4 kernel rejection test: `lean` binary not installed");
        return;
    }

    let report =
        verify_source_with_lean(BROKEN_CONTRACT, None).expect("Lean 4 verification call failed");
    assert!(
        !report.verified,
        "Expected Lean 4 kernel to REJECT mathematically false contract!"
    );
    assert_eq!(report.theorems_proved, 0);
}

#[test]
fn test_proof_module_runtime_lean_apis() {
    if find_lean_binary().is_none() {
        return;
    }

    let script = r#"
let avail = Proof.lean_available()
assert(avail == true, "Lean 4 should be available")

let good_src = "intent inc_pos(x: Int) -> Int:\n    require x >= 0\n    ensure result >= 1\n    return x + 1\n"
let lean_code = Proof.to_lean(good_src)
assert(lean_code.contains("theorem inc_pos_ensure_0"), "Should generate theorem")

let rep = Proof.verify_lean(good_src)
assert(rep["verified"] == true, "Valid contract must be approved by Lean 4")
assert(rep["theorems_proved"] == 1, "Should prove 1 theorem")

let bad_src = "intent bad_inc(x: Int) -> Int:\n    require x >= 0\n    ensure result > 100\n    return x + 1\n"
let bad_rep = Proof.verify_lean(bad_src)
assert(bad_rep["verified"] == false, "Invalid contract must be rejected by Lean 4")
true
"#;

    let val = aether::vm::run_source(script).expect("AETHER Proof.verify_lean script failed");
    assert_eq!(val.to_string(), "true");
}

#[test]
fn test_cli_verify_lean_and_build_verified_gate() {
    if find_lean_binary().is_none() {
        return;
    }

    let exe = env!("CARGO_BIN_EXE_aether");
    let tmp = std::env::temp_dir().join("aether_lean_cli_gate_test");
    let _ = std::fs::create_dir_all(&tmp);

    let valid_file = tmp.join("valid_vault.ae");
    let invalid_file = tmp.join("invalid_vault.ae");
    let emitted_lean = tmp.join("valid_vault.lean");
    let bad_exe = tmp.join("invalid_vault_out.exe");
    let good_exe = tmp.join("valid_vault_out.exe");
    let _ = std::fs::remove_file(&bad_exe);
    let _ = std::fs::remove_file(&good_exe);

    let valid_prog = format!(
        "{}\nlet cert = Bundle.read_text(\"proof_certificate.json\")\nprint(\"CERT_OK:\" + cert)\n",
        VALID_CONTRACTS
    );
    std::fs::write(&valid_file, valid_prog).unwrap();
    std::fs::write(&invalid_file, BROKEN_CONTRACT).unwrap();

    // 1. `aether verify --lean --emit-lean` PASSES on valid contracts
    let out = Command::new(exe)
        .args([
            "verify",
            valid_file.to_str().unwrap(),
            "--lean",
            "--emit-lean",
            emitted_lean.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run aether verify --lean");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "aether verify --lean should pass.\nstdout:\n{}\nstderr:\n{}",
        stdout,
        stderr
    );
    assert!(stdout.contains("MATHEMATICALLY APPROVED BY LEAN 4 KERNEL"));
    assert!(emitted_lean.is_file());

    // 2. `aether verify --lean` FAILS on invalid contract
    let bad_out = Command::new(exe)
        .args(["verify", invalid_file.to_str().unwrap(), "--lean"])
        .output()
        .expect("failed to run aether verify --lean on invalid");
    assert!(
        !bad_out.status.success(),
        "aether verify --lean must reject invalid contract"
    );

    // 3. `aether build --verified --lean` BLOCKS invalid build
    let bad_build = Command::new(exe)
        .args([
            "build",
            invalid_file.to_str().unwrap(),
            "--verified",
            "--lean",
            "-o",
            bad_exe.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run aether build --verified on invalid");
    assert!(
        !bad_build.status.success(),
        "aether build --verified --lean must block unverified code"
    );
    assert!(
        !bad_exe.exists(),
        "Unverified binary must never be produced"
    );

    // 4. `aether build --verified --lean --standalone` SUCCEEDS and embeds proof_certificate.json
    let good_build = Command::new(exe)
        .args([
            "build",
            valid_file.to_str().unwrap(),
            "--verified",
            "--lean",
            "--standalone",
            "-o",
            good_exe.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run aether build --verified --lean");
    assert!(
        good_build.status.success(),
        "aether build --verified --lean should succeed.\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&good_build.stdout),
        String::from_utf8_lossy(&good_build.stderr)
    );
    assert!(good_exe.is_file());

    let run_bin = Command::new(&good_exe)
        .output()
        .expect("failed to run proof-carrying binary");
    let bin_stdout = String::from_utf8_lossy(&run_bin.stdout);
    assert!(
        run_bin.status.success() && bin_stdout.contains("CERT_OK:") && bin_stdout.contains("\"engine\": \"lean4\""),
        "Standalone binary must carry and read its embedded Lean 4 proof certificate.\nstdout:\n{}\nstderr:\n{}",
        bin_stdout,
        String::from_utf8_lossy(&run_bin.stderr)
    );

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn test_automatic_proof_guided_optimization_and_cache_and_speedup() {
    if find_lean_binary().is_none() {
        return;
    }

    // Notice the mathematically dead defensive branch `if balance < 0: return 0`
    // (impossible because `require balance >= 0` is proved!) AND 2 `ensure` clauses.
    let src = r#"
intent fast_vault(balance: Int, amount: Int) -> Int:
    require balance >= 0
    require amount > 0
    require amount <= balance
    ensure result >= 0
    ensure result == balance - amount
    if balance < 0:
        return 0
    return balance - amount

let total = 0
let i = 0
while i < 5000:
    total = total + fast_vault(1000, 1)
    i = i + 1
total
"#;

    // 1. Strict verified execution runs Lean 4 proof automatically and strips ensure + dead branch!
    let (val, ctx1, stats1) =
        aether::vm::run_source_verified(src).expect("Verified execution should succeed");
    assert_eq!(val.to_string(), "4995000");
    assert!(ctx1.all_verified);
    assert_eq!(ctx1.theorems_proved, 2);
    assert_eq!(stats1.ensure_checks_eliminated, 2);
    assert_eq!(stats1.proof_dead_branches_eliminated, 1);

    // 2. Second run hits SHA-256 proof cache instantly (< 1 ms proof overhead!)
    let (val2, ctx2, _stats2) =
        aether::vm::run_source_verified(src).expect("Cached verified execution should succeed");
    assert_eq!(val2.to_string(), "4995000");
    assert!(
        ctx2.cache_hit,
        "Second compile should hit SHA-256 proof cache"
    );
    assert_eq!(ctx2.duration_ms, 0);

    // 3. Proof.optimize_report confirms bytecode size shrank significantly
    let report_script = format!(
        "let rep = Proof.optimize_report({:?})\nassert(rep[\"verified\"] == true)\nassert(rep[\"ensure_checks_eliminated\"] == 2)\nassert(rep[\"dead_branches_eliminated\"] == 1)\nassert(rep[\"bytes_saved\"] > 0)\nrep[\"bytes_saved\"]",
        src
    );
    let saved = aether::vm::run_source(&report_script).expect("Proof.optimize_report failed");
    assert!(
        saved.to_string().parse::<i64>().unwrap_or(0) > 0,
        "Proof-guided optimization must shrink emitted bytecode"
    );

    // 4. Broken contract MUST be rejected in strict verified mode before running
    let bad_run = aether::vm::run_source_verified(BROKEN_CONTRACT);
    assert!(
        bad_run.is_err(),
        "Strict verified mode must reject mathematically broken contract before execution"
    );
}
