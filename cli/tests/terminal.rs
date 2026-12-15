//! All integration tests use throwaway homes and synthetic data. No real profiles.
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};
use tempfile::{tempdir, TempDir};

struct Sandbox(TempDir);
impl Sandbox {
    fn new() -> Self {
        let sandbox = Self(tempdir().unwrap());
        sandbox.json(&["demo"]);
        sandbox
    }

    fn cmd(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_vaultcenter"));
        cmd.env("VAULTCENTER_HOME", self.0.path().join("data"))
            .env("AWS_EC2_METADATA_DISABLED", "true")
            .env("AWS_CONFIG_FILE", self.0.path().join("no-profiles"))
            .env(
                "AWS_SHARED_CREDENTIALS_FILE",
                self.0.path().join("no-credentials"),
            )
            .current_dir(self.0.path());
        cmd
    }
    fn invoke(&self, args: &[&str]) -> Output {
        self.cmd().args(args).stdin(Stdio::null()).output().unwrap()
    }
    fn json(&self, args: &[&str]) -> Value {
        let out = self.invoke(args);
        assert!(
            out.status.success(),
            "{args:?} {:?}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn mcp(&self, args: &[&str], input: String) -> Vec<Value> {
        let mut child = self
            .cmd()
            .args(["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp"])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).unwrap();
        for unexpected in [
            "demo/shared",
            "transcritor",
            "simular",
            "sensitive",
            "super-private",
        ] {
            assert!(!text.contains(unexpected), "MCP leaked a field");
        }
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

fn line(msg: Value) -> String {
    format!("{msg}\n")
}
fn init() -> String {
    line(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}),
    ) + &line(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
}
fn call(id: i32, name: &str, args: Value) -> String {
    line(
        json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}}),
    )
}

#[test]
fn demo_provider_binds_and_rotates_without_aws() {
    let s = Sandbox::new();
    let p = "/demo/shared/openai";
    assert_eq!(s.json(&["workspaces"])[0]["workspace"], "demo");
    assert_eq!(
        s.json(&["-w", "demo", "projects"])
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        s.json(&["-w", "demo", "save", p, "--expected-version", "1"])["version"],
        2
    );
    assert!(!s
        .invoke(&["-w", "demo", "save", p, "--expected-version", "1"])
        .status
        .success());
    assert_eq!(
        s.json(&["-w", "demo", "history", p])
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        s.json(&[
            "-w",
            "demo",
            "restore",
            p,
            "--version",
            "1",
            "--expected-version",
            "2",
            "--confirm"
        ])["version"],
        3
    );
    let run = s.invoke(&["-w", "demo", "-p", "capas", "run", "--", "simular"]);
    assert!(run.status.success());
    assert!(run.stdout.is_empty());
    let report = s.json(&["-w", "demo", "-p", "capas", "doctor"]);
    assert_eq!(report["ok"], true);
    assert_eq!(report["outdated"], json!([]));
    assert!(!s
        .invoke(&["-w", "demo", "-p", "capas", "run", "--", "simular", "extra"])
        .status
        .success());
    assert!(!s
        .invoke(&["-w", "demo", "-p", "capas", "approve", "--", "simular"])
        .status
        .success());
    assert!(!s
        .invoke(&["-w", "demo", "-p", "capas", "-e", "other", "doctor"])
        .status
        .success());
    assert!(!s.invoke(&["-p", "capas", "doctor"]).status.success());
}

#[test]
fn compare_needs_explicit_confirmation_and_is_not_an_mcp_tool() {
    let s = Sandbox::new();
    assert!(!s.invoke(&["-w", "demo", "compare"]).status.success());
    assert_eq!(
        s.json(&["-w", "demo", "compare", "--confirm"]),
        json!({"groups":[]})
    );
    let replies = s.mcp(
        &[],
        init() + &call(2, "vaultcenter_compare", json!({"confirm":true})),
    );
    assert_eq!(replies[1]["error"]["code"], -32602);
}

#[test]
fn aliases_missing_versions_and_manifest_changes_revoke_access() {
    let s = Sandbox::new();
    let scoped =
        |args: &[&str]| s.invoke(&[&["-w", "demo", "-p", "transcritor"][..], args].concat());
    assert!(scoped(&["manifest", "write"]).status.success());
    let before = fs::read_to_string(s.0.path().join("vault.toml")).unwrap();
    assert!(!before.contains("simular"));
    assert!(!before.contains("commands"));
    assert!(
        scoped(&["bind", "ALIAS=/demo/shared/openai", "ABSENT=/demo/other"])
            .status
            .success()
    );
    let missing = scoped(&["doctor"]);
    assert_eq!(missing.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&missing.stdout).unwrap();
    assert_eq!(report["missing"], json!(["ABSENT"]));
    assert!(!scoped(&["run", "--", "simular"]).status.success());
    assert!(!scoped(&["bind", "ALIAS=/demo/shared/storage"])
        .status
        .success());
    assert!(
        !scoped(&["bind", "ALIAS=/demonstration/outside", "--replace"])
            .status
            .success()
    );
    assert!(scoped(&["manifest", "apply"]).status.success());
    assert_eq!(scoped(&["doctor"]).status.code(), Some(2));
    assert!(scoped(&["manifest", "apply", "--confirm"]).status.success());
    assert!(scoped(&["doctor"]).status.success());
    assert!(!scoped(&["run", "--", "simular"]).status.success());
}

#[test]
fn mcp_scopes_visible_version_drift_to_variable_names() {
    let s = Sandbox::new();
    s.json(&[
        "-w",
        "demo",
        "save",
        "/demo/shared/openai",
        "--expected-version",
        "1",
    ]);
    let output = s.mcp(
        &["--", "simular"],
        init()
            + &call(2, "vaultcenter_status", json!({}))
            + &call(3, "vaultcenter_run", json!({}))
            + &call(4, "vaultcenter_status", json!({})),
    );
    assert_eq!(
        output[1]["result"]["structuredContent"]["outdated"],
        json!(["OPENAI_API_KEY"])
    );
    assert_eq!(output[1]["result"]["structuredContent"]["ok"], false);
    assert_eq!(output[3]["result"]["structuredContent"]["ok"], true);
    assert_eq!(
        s.invoke(&["-w", "demo", "-p", "capas", "doctor"])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn no_argument_leak_and_no_implicit_manifest_trust() {
    let s = Sandbox::new();
    fs::write(s.0.path().join(".env"), "PRIVATE=super-private").unwrap();
    fs::write(s.0.path().join(".env.staging"), "PRIVATE=super-private").unwrap();
    fs::create_dir(s.0.path().join(".env.dir")).unwrap();
    fs::write(
        s.0.path().join("vault.toml"),
        "[project]\nworkspace='demo'\nname='capas'\n",
    )
    .unwrap();
    assert_eq!(s.json(&["scan"]), json!([".env", ".env.staging"]));
    assert!(!s.invoke(&["run", "--", "simular"]).status.success());
    assert!(!s
        .invoke(&["-w", "demo", "-p", "capas", "manifest", "write"])
        .status
        .success());
    let failed = s.invoke(&["-w", "demo", "save", "/demo/test", "super-private"]);
    assert!(!failed.status.success());
    assert!(failed.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&failed.stderr).contains("super-private"));
}

#[test]
fn mcp_capabilities_and_scope_cannot_be_overridden() {
    let s = Sandbox::new();
    let list = line(json!({"jsonrpc":"2.0","id":"a","method":"tools/list"}));
    let output = s.mcp(
        &[],
        init()
            + &list
            + &call(3, "vaultcenter_status", json!({}))
            + &call(4, "vaultcenter_status", json!({"workspace":"sensitive"}))
            + &call(5, "vaultcenter_run", json!({}))
            + &call(
                6,
                "vaultcenter_request_access",
                json!({"name":"super-private"}),
            )
            + &call(7, "vaultcenter_request_access", json!({"name":"NEW_KEY"}))
            + &call(
                8,
                "vaultcenter_save",
                json!({"name":"A","value":"super-private"}),
            ),
    );
    assert_eq!(output.len(), 8);
    assert_eq!(output[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(output[1]["result"]["tools"].as_array().unwrap().len(), 2);
    assert_eq!(
        output[2]["result"]["structuredContent"],
        json!({"ok":true,"count":1,"missing":[],"outdated":[]})
    );
    for i in [3, 4, 5, 7] {
        assert_eq!(output[i]["error"]["code"], -32602);
    }
    assert_eq!(
        output[6]["result"]["structuredContent"],
        json!({"recorded":true,"granted":false})
    );
    let audit = s.json(&["-w", "demo", "audit"]);
    assert!(audit.to_string().contains("NEW_KEY"));
}

#[test]
fn mcp_run_is_fixed_and_revocable() {
    let s = Sandbox::new();
    let output = s.mcp(
        &["--", "simular"],
        init()
            + &call(1, "vaultcenter_run", json!({"command":["sensitive"]}))
            + &call(2, "vaultcenter_run", json!({})),
    );
    assert_eq!(output[1]["error"]["code"], -32602);
    assert_eq!(output[2]["result"]["structuredContent"], json!({"ok":true}));
    s.json(&["-w", "demo", "-p", "transcritor", "revoke", "--", "simular"]);
    let output = s.mcp(
        &["--", "simular"],
        init() + &call(3, "vaultcenter_run", json!({})),
    );
    assert_eq!(output[1]["result"]["isError"], true);
}

#[test]
fn mcp_rejects_oversize_and_out_of_order_requests_then_recovers() {
    let s = Sandbox::new();
    let oversized = "x".repeat(70000) + "\n";
    let notification = line(
        json!({"jsonrpc":"2.0","method":"tools/call","params":{"name":"vaultcenter_request_access","arguments":{"name":"SHOULD_NOT_RUN"}}}),
    );
    let result = s.mcp(
        &[],
        oversized
            + "{bad json\n"
            + &call(1, "vaultcenter_status", json!({}))
            + &init()
            + &notification
            + &line(json!({"jsonrpc":"2.0","id":9,"method":"ping"})),
    );
    assert_eq!(result.len(), 5);
    for (i, code) in [-32600, -32700, -32002].into_iter().enumerate() {
        assert_eq!(result[i]["error"]["code"], code);
    }
    assert_eq!(result[4]["id"], 9);
    assert!(!s
        .json(&["-w", "demo", "audit"])
        .to_string()
        .contains("SHOULD_NOT_RUN"));
}
