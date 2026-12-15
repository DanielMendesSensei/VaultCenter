//! All integration tests use throwaway homes and synthetic data. No real profiles.
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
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
        self.scoped_mcp("demo", "transcritor", args, input)
    }
    fn scoped_mcp(
        &self,
        workspace: &str,
        project: &str,
        args: &[&str],
        input: String,
    ) -> Vec<Value> {
        Self::exchange(
            self.cmd()
                .args(["-w", workspace, "-p", project, "-e", "dev", "mcp"])
                .args(args),
            input,
        )
    }
    fn exchange(command: &mut Command, input: String) -> Vec<Value> {
        let mut child = command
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
            "/local/shared",
            ".env.test",
        ] {
            assert!(!text.contains(unexpected), "MCP leaked a field");
        }
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

#[cfg(target_os = "linux")]
#[test]
fn chooser_has_no_implicit_scope_or_catalogue_access_without_a_local_selection() {
    use std::os::unix::fs::PermissionsExt;
    let s = Sandbox(tempdir().unwrap());
    let root = s.0.path().canonicalize().unwrap();
    let map = root.join("map.json");
    fs::write(
        &map,
        json!([{"dir":root,"project":"super-private"}]).to_string(),
    )
    .unwrap();
    fs::set_permissions(&map, fs::Permissions::from_mode(0o600)).unwrap();
    let args = [
        "mcp",
        "--project-map",
        map.to_str().unwrap(),
        "--choose-project",
    ];
    let mut cmd = s.cmd();
    cmd.args(args)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY");
    let replies = Sandbox::exchange(
        &mut cmd,
        init()
            + &line(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
            + &call(3, "vaultcenter_generate", json!({"name":"MODEL_KEY"}))
            + &call(
                4,
                "vaultcenter_request_status",
                json!({"id":"44444444-3333-4222-a111-000000000000"}),
            )
            + &call(5, "vaultcenter_bind", json!({"name":"ALIAS","dir":root}))
            + &call(
                6,
                "vaultcenter_save",
                json!({"name":"TOKEN","project":"super-private"}),
            )
            + &call(7, "vaultcenter_run", json!({}))
            + &call(8, "vaultcenter_status", json!({}))
            + &call(9, "vaultcenter_request_access", json!({"name":"TOKEN"})),
    );
    assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(), 7);
    for r in &replies[2..4] {
        assert_eq!(
            r["result"]["structuredContent"]["error"],
            "request_unavailable"
        );
    }
    assert!(replies[4..].iter().all(|r| r["error"]["code"] == -32602));
    assert!(!root.join("data").exists());
    assert!(!s.invoke(&["mcp", "--choose-project"]).status.success());
    assert!(!s
        .cmd()
        .args(args)
        .args(["--", "true"])
        .output()
        .unwrap()
        .status
        .success());
}

#[cfg(unix)]
#[test]
fn review_widget_can_only_signal_a_pending_request_and_read_a_static_card() {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let s = Sandbox(tempdir().unwrap());
    let root = s.0.path().canonicalize().unwrap();
    let map = root.join("map.json");
    fs::write(&map, json!([{"dir":root,"project":"editor"}]).to_string()).unwrap();
    fs::set_permissions(&map, fs::Permissions::from_mode(0o600)).unwrap();
    let exchange = |messages: String| {
        Sandbox::exchange(
            s.cmd()
                .args(["mcp", "--project-map", map.to_str().unwrap()]),
            init() + &messages,
        )
    };
    let uri = "ui://vaultcenter/review.html";
    let output = exchange(
        line(json!({"jsonrpc":"2.0","id":2,"method":"resources/list"}))
            + &line(json!({"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":uri}}))
            + &call(4, "vaultcenter_import", json!({})),
    );
    assert_eq!(
        output[0]["result"]["capabilities"]["resources"]["subscribe"],
        false
    );
    assert_eq!(output[1]["result"]["resources"][0]["uri"], uri);
    assert_eq!(
        output[2]["result"]["contents"][0]["text"],
        include_str!("../src/mcp/review.html")
    );
    let receipt = &output[3]["result"]["structuredContent"];
    let args = json!({"id":receipt["id"]});
    let data = root.join("data");
    let signal = data.join("review.pending");
    // Pretend the desktop is running: never launch a desktop in a CLI test.
    let lease = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(data.join("desktop.lease"))
        .unwrap();
    lease.try_lock().unwrap();
    let check = exchange(call(5, "vaultcenter_review_status", args.clone()));
    assert_eq!(check[1]["result"]["structuredContent"], *receipt);
    assert!(!signal.exists());
    let reviewed = exchange(call(6, "vaultcenter_review", args));
    assert_eq!(reviewed[1]["result"]["isError"], false);
    assert_eq!(reviewed[1]["result"]["structuredContent"], *receipt);
    assert_eq!(fs::read_to_string(signal).unwrap(), receipt["id"]);
    assert_eq!(s.json(&["projects"]), json!([]));
}

#[cfg(unix)]
#[test]
fn mapped_mcp_pins_the_deepest_root_and_never_registers_a_project() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let s = Sandbox(tempdir().unwrap());
    let root = s.0.path().canonicalize().unwrap();
    let top = root.join("app");
    let nested = top.join("api");
    let sub = nested.join("src");
    let adjacent = root.join("app-other");
    fs::create_dir_all(&sub).unwrap();
    fs::create_dir(&adjacent).unwrap();
    let map = root.join("private.json");
    let args = ["mcp", "--project-map", map.to_str().unwrap()];
    let entries = json!([{"dir":nested,"project":"backend"},{"dir":top,"project":"frontend"}]);
    fs::write(&map, entries.to_string()).unwrap();
    fs::set_permissions(&map, fs::Permissions::from_mode(0o600)).unwrap();
    let exchange = |dir: &std::path::Path, msgs: String| {
        Sandbox::exchange(s.cmd().current_dir(dir).args(args), init() + &msgs)
    };
    let list = line(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}));
    let generate = call(3, "vaultcenter_generate", json!({"name":"TOKEN"}));
    let disabled = exchange(
        &adjacent,
        list.clone()
            + &generate
            + &call(4, "vaultcenter_status", json!({}))
            + &call(5, "vaultcenter_run", json!({}))
            + &call(6, "vaultcenter_request_access", json!({"name":"TOKEN"})),
    );
    assert_eq!(disabled[1]["result"]["tools"], json!([]));
    assert!(disabled[2..].iter().all(|r| r["error"]["code"] == -32602));
    assert!(!root.join("data").exists());
    // An exact root blocks inheritance from a broader parent. A separate
    // missing checkout cannot interfere with the remaining routes.
    fs::write(
        &map,
        json!([
            {"dir":root.join("missing"),"project":"absent"},
            {"dir":top,"project":"frontend"},
            {"dir":nested,"project":"backend","exact":true}
        ])
        .to_string(),
    )
    .unwrap();
    assert_eq!(
        exchange(&sub, list.clone())[1]["result"]["tools"],
        json!([])
    );
    assert!(!root.join("data").exists());
    assert_eq!(
        exchange(&nested, list.clone())[1]["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        7
    );
    fs::write(&map, entries.to_string()).unwrap();
    // Neither a local project file nor protocol arguments may override scope.
    fs::write(sub.join("vault.toml"), "project = 'frontend'").unwrap();
    let replies = exchange(
        &sub,
        list + &generate
            + &call(4, "vaultcenter_save", json!({"name":"MODEL_KEY"}))
            + &call(5, "vaultcenter_bind", json!({"name":"ALIAS"}))
            + &call(6, "vaultcenter_import", json!({}))
            + &call(
                7,
                "vaultcenter_generate",
                json!({"name":"TOKEN","project":"frontend"}),
            )
            + &call(8, "vaultcenter_import", json!({"dir":top}))
            + &call(9, "vaultcenter_run", json!({}))
            + &call(10, "vaultcenter_status", json!({}))
            + &call(11, "vaultcenter_request_access", json!({"name":"TOKEN"})),
    );
    assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(), 7);
    for r in &replies[2..6] {
        assert_eq!(r["result"]["structuredContent"]["status"], "pending");
    }
    assert!(replies[6..].iter().all(|r| r["error"]["code"] == -32602));
    let receipt = &replies[2]["result"]["structuredContent"];
    let status = call(
        12,
        "vaultcenter_request_status",
        json!({"id":receipt["id"]}),
    );
    assert_eq!(
        exchange(&nested, status.clone())[1]["result"]["structuredContent"],
        *receipt
    );
    assert_eq!(exchange(&top, status.clone())[1]["result"]["isError"], true);
    let review = call(15, "vaultcenter_review", json!({"id":receipt["id"]}));
    assert_eq!(exchange(&top, review)[1]["result"]["isError"], true);
    let check = call(16, "vaultcenter_review_status", json!({"id":receipt["id"]}));
    assert_eq!(
        exchange(&nested, check)[1]["result"]["structuredContent"],
        *receipt
    );
    assert_ne!(
        exchange(&top, generate)[1]["result"]["structuredContent"]["id"],
        receipt["id"]
    );
    // A different root with the same slug also cannot read the other receipt.
    fs::write(&map, json!([{"dir":top,"project":"backend"}]).to_string()).unwrap();
    assert_eq!(exchange(&top, status)[1]["result"]["isError"], true);
    assert_eq!(s.json(&["projects"]), json!([]));
    fs::write(&map, entries.to_string()).unwrap();
    for extra in [
        &["-p", "other"][..],
        &["-w", "local"],
        &["-e", "prod"],
        &["--", "true"],
    ] {
        assert!(!s
            .cmd()
            .current_dir(&top)
            .args(args)
            .args(extra)
            .output()
            .unwrap()
            .status
            .success());
    }
    let link = root.join("link");
    symlink(&map, &link).unwrap();
    assert!(!s
        .invoke(&["mcp", "--project-map", link.to_str().unwrap()])
        .status
        .success());
    fs::set_permissions(&map, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(!s.invoke(&args).status.success());
    fs::set_permissions(&map, fs::Permissions::from_mode(0o600)).unwrap();
    for invalid in [
        json!([{"dir":top,"project":"a"},{"dir":top,"project":"b"}]),
        json!([{"dir":top,"project":"a"},{"dir":nested,"project":"a"}]),
        json!([{"dir":top,"project":"a","workspace":"aws"}]),
        json!([{"dir":top,"project":"a","exact":"false"}]),
        json!([{"dir":top,"project":"../a"}]),
        json!([{"dir":"relative","project":"a"}]),
        json!([{"dir":nested.join(".."),"project":"a"}]),
    ] {
        fs::write(&map, invalid.to_string()).unwrap();
        assert!(!s.invoke(&args).status.success());
    }
}

#[test]
fn mcp_local_approval_inbox() {
    // Provision a synthetic catalogue via the library in a separate process.
    // Keep VAULTCENTER_HOME out of the parallel test runner's environment.
    const FIXTURE: &str = "VAULTCENTER_TEST_INBOX_FIXTURE";
    if let Some(dir) = std::env::var_os(FIXTURE) {
        let dir = std::path::PathBuf::from(dir);
        assert_eq!(
            std::env::var_os("VAULTCENTER_HOME").unwrap(),
            dir.join("data")
        );
        assert_eq!(
            dir.canonicalize().unwrap(),
            std::env::current_dir().unwrap()
        );
        assert!(dir.starts_with(std::env::temp_dir()));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        for (project, env) in [("editor", "dev"), ("other", "dev"), ("editor", "prod")] {
            runtime
                .block_on(vaultcenter_core::dispatch(
                    "bind",
                    json!({
                        "workspace":"local","project":project,"env":env,"dir":dir,"bindings":{}
                    }),
                ))
                .unwrap();
        }
        return;
    }
    let s = Sandbox::new();
    let dir = s.0.path();
    assert!(Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "mcp_local_approval_inbox"])
        .env(FIXTURE, dir)
        .env("VAULTCENTER_HOME", dir.join("data"))
        .current_dir(dir)
        .status()
        .unwrap()
        .success());

    let local = |messages: String| s.scoped_mcp("local", "editor", &[], init() + &messages);
    let list = line(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}));
    let production = Sandbox::exchange(
        s.cmd()
            .args(["-w", "local", "-p", "editor", "-e", "prod", "mcp"]),
        init() + &list,
    );
    assert!(production[0]["result"]["capabilities"]["resources"].is_null());
    assert!(!production[1].to_string().contains("vaultcenter_review"));
    let replies = local(
        list + &call(3, "vaultcenter_generate", json!({"name":"JWT_SECRET"}))
            + &call(4, "vaultcenter_save", json!({"name":"API_KEY"}))
            + &call(5, "vaultcenter_import", json!({}))
            + &call(
                6,
                "vaultcenter_bind",
                json!({"name":"TOKEN","reference":"/local/shared/token"}),
            )
            + &call(7, "vaultcenter_bind", json!({"name":"OTHER_KEY"}))
            + &call(8, "vaultcenter_generate", json!({"name":"JWT_SECRET"})),
    );
    assert_eq!(replies.len(), 8);
    let tools = replies[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 9);
    for tool in tools {
        let schema = &tool["inputSchema"];
        assert_eq!(schema["additionalProperties"], false);
        assert!(schema["properties"]
            .as_object()
            .unwrap()
            .keys()
            .all(|s| matches!(s.as_str(), "name" | "reference" | "id")));
    }
    for reply in &replies[2..] {
        let body = &reply["result"]["structuredContent"];
        assert_eq!(body["status"], "pending");
        assert_eq!(body.as_object().unwrap().len(), 3);
        assert_eq!(body["id"].as_str().unwrap().len(), 36);
        assert!(body["expires"].as_u64().is_some());
    }
    let first = &replies[2]["result"]["structuredContent"];
    assert_eq!(*first, replies[7]["result"]["structuredContent"]);
    let status = call(9, "vaultcenter_request_status", json!({"id":first["id"]}));
    assert_eq!(
        local(status.clone())[1]["result"]["structuredContent"],
        *first
    );
    assert_eq!(
        s.scoped_mcp("local", "other", &[], init() + &status)[1]["result"]["isError"],
        true
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let root = dir.canonicalize().unwrap();
        let child = root.join("nested");
        fs::create_dir(&child).unwrap();
        let map = root.join("private.json");
        fs::write(&map, json!([{"dir":root,"project":"editor"}]).to_string()).unwrap();
        fs::set_permissions(&map, fs::Permissions::from_mode(0o600)).unwrap();
        let args = ["mcp", "--project-map", map.to_str().unwrap()];
        let replies = Sandbox::exchange(
            s.cmd().current_dir(&child).args(args),
            init()
                + &line(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
                + &status
                + &call(10, "vaultcenter_run", json!({})),
        );
        assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(), 9);
        assert_eq!(replies[2]["result"]["structuredContent"], *first);
        assert_eq!(replies[3]["error"]["code"], -32602);
        fs::write(&map, json!([{"dir":child,"project":"editor"}]).to_string()).unwrap();
        assert!(!s
            .cmd()
            .current_dir(&child)
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    }

    let mut unsafe_requests = line(json!({"jsonrpc":"2.0","method":"tools/call","params":{
        "name":"vaultcenter_save","arguments":{"name":"IGNORED"}
    }}));
    for (tool, args) in [
        ("save", json!({"name":"KEY","value":"super-private"})),
        ("save", json!({"name":"KEY","workspace":"sensitive"})),
        ("save", json!({"name":"KEY","project":"other"})),
        ("generate", json!({"name":"KEY","env":"prod"})),
        ("generate", json!({"name":"KEY","length":12})),
        (
            "generate",
            json!({"name":"KEY","reference":"/local/shared/key"}),
        ),
        ("generate", json!({"name":"mixed_Case"})),
        ("generate", json!({"name":"1KEY"})),
        ("import", json!({"file":"/tmp/.env.test"})),
        ("import", json!({"bindings":{}})),
        ("bind", json!({"name":"TOKEN","reference":"/local/../x"})),
        ("bind", json!({"name":"TOKEN","reference":"/other/token"})),
        ("bind", json!({"name":"TOKEN","reference":null})),
        ("request_status", json!({"id":"super-private"})),
        (
            "request_status",
            json!({"id":first["id"],"project":"other"}),
        ),
        ("approve", json!({"id":first["id"]})),
        ("reject", json!({"id":first["id"]})),
        ("list", json!({})),
        ("read", json!({"name":"KEY"})),
    ] {
        unsafe_requests += &call(10, &format!("vaultcenter_{tool}"), args);
    }
    let denied = local(unsafe_requests);
    assert_eq!(denied.len(), 20);
    assert!(denied[1..]
        .iter()
        .all(|reply| reply["error"]["code"] == -32602));
    assert!(s
        .json(&["projects"])
        .as_array()
        .unwrap()
        .iter()
        .all(|p| p["bindings"] == json!({})));
    assert!(!s.json(&["audit"]).to_string().contains("IGNORED"));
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
    let spaces = s.json(&["workspaces"]);
    assert_eq!(spaces[0]["local"], true);
    assert_eq!(spaces[1]["workspace"], "demo");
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
fn local_is_default_and_sensitive_operations_cannot_take_passwords_from_pipes() {
    let s = Sandbox::new();
    assert_eq!(s.json(&["projects"]), json!([]));
    assert_eq!(s.json(&["workspaces"])[0]["local"], true);
    for args in [
        &["-p", "sample", "init"][..],
        &["save", "/local/key", "--stdin"],
        &["compare", "--confirm"],
        &["backup", "file.vcbackup"],
        &["recover", "file.vcbackup"],
        &["-w", "demo", "backup", "file.vcbackup"],
        &["-w", "demo", "profiles"],
        &[
            "-w",
            "demo",
            "identify",
            "--profile",
            "dummy",
            "--region",
            "us-east-1",
        ],
        &[
            "-w",
            "demo",
            "connect",
            "--profile",
            "dummy",
            "--region",
            "us-east-1",
            "--prefix",
            "/test/",
            "--account",
            "000000000000",
        ],
        &["-p", "sample", "export", ".env", "--confirm"],
        &["-p", "sample", "approve", "--", "program"],
        &[
            "-w",
            "demo",
            "login",
            "--profile",
            "dummy",
            "--region",
            "us-east-1",
        ],
    ] {
        let out = s.invoke(args);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("terminal interativo"));
    }
    let unknown = s.invoke(&["-w", "missing", "projects"]);
    assert!(!unknown.status.success());
    assert!(unknown.stdout.is_empty());
    let connect = s.invoke(&[
        "connect",
        "--profile",
        "dummy",
        "--region",
        "us-east-1",
        "--prefix",
        "/test/",
        "--account",
        "000000000000",
    ]);
    assert!(!connect.status.success());
    assert!(String::from_utf8_lossy(&connect.stderr).contains("com -w"));
    assert!(!s.0.path().join("data/desktop.phc").exists());
    assert!(!s.0.path().join("file.vcbackup").exists());
    assert!(!s.0.path().join(".env").exists());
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
    assert!(output[0]["result"]["capabilities"]
        .get("resources")
        .is_none());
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
fn open_mcp_session_cannot_follow_rebound_projects() {
    let s = Sandbox::new();
    let mut child = s
        .cmd()
        .args(["-w", "demo", "-p", "transcritor", "mcp", "--", "simular"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut replies = BufReader::new(child.stdout.take().unwrap()).lines();
    input.write_all(init().as_bytes()).unwrap();
    let first = replies.next().unwrap().unwrap();
    assert!(first.contains("serverInfo"));
    s.json(&[
        "-w",
        "demo",
        "-p",
        "transcritor",
        "bind",
        "REBOUND=/demo/shared/storage",
    ]);
    for message in [
        call(2, "vaultcenter_status", json!({})),
        call(3, "vaultcenter_request_access", json!({"name":"OTHER"})),
        call(4, "vaultcenter_run", json!({})),
    ] {
        input.write_all(message.as_bytes()).unwrap();
        let line = replies.next().unwrap().unwrap();
        assert!(!line.contains("REBOUND"));
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["result"]["isError"], true);
    }
    drop(input);
    assert!(child.wait().unwrap().success());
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
