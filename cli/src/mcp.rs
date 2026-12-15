//! MCP over stdio. The owner pins the project and execution scope. Proposals
//! may suggest references but only the desktop can approve a mutation.
mod requests;
mod widget;
pub use requests::Request;
use serde_json::{json, Value};
use std::io::{self, BufRead, Read, Write};

const MAX_LINE: usize = 64 * 1024;
const CURRENT: &str = "2025-11-25";

pub trait BoundProject {
    /// Determined by the configured backend, never by an AWS path prefix.
    fn local_inbox(&self) -> bool;
    /// A draft only offers the inbox. An unmapped session offers neither.
    fn registered(&self) -> bool;
    /// Shared clients must not receive paths from an owner-only project picker.
    fn share_bindings(&self) -> bool {
        false
    }
    /// Return variable names only. Do not surface provider errors to clients.
    fn check(&mut self) -> Option<Report>;
    /// The command is fixed outside the protocol, and must still be authorized.
    fn run(&mut self) -> Option<bool>;
    /// Append a name-only request to the local audit, without granting access.
    fn request(&mut self, name: &str) -> bool;
    /// An absent prefix disables the approval inbox entirely (demo).
    fn request_prefix(&self) -> Option<&str>;
    fn propose_or_check(&mut self, request: Request<'_>) -> Option<Value>;
}

pub struct Report {
    pub count: usize,
    pub missing: Vec<String>,
    pub outdated: Vec<String>,
}

#[derive(PartialEq)]
enum State {
    New,
    Initializing,
    Ready,
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "error":{"code":code,"message":message}})
}

fn response(id: &Value, result: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":result})
}

fn tool_result(id: &Value, value: Value, failed: bool) -> Value {
    response(
        id,
        json!({
            "content":[{"type":"text","text":value.to_string()}],
            "structuredContent":value,
            "isError":failed
        }),
    )
}

fn tools(can_run: bool, project: &impl BoundProject) -> Value {
    let no_args = json!({"type":"object","properties":{},"additionalProperties":false});
    let mut available = vec![
        json!({
            "name":"vaultcenter_status",
            "description":"Verifica o ambiente autorizado. Retorna o total e os nomes de variáveis ausentes ou desatualizadas.",
            "inputSchema":no_args,
            "annotations":{"readOnlyHint":true,"openWorldHint":true}
        }),
        json!({
            "name":"vaultcenter_request_access",
            "description":"Registra na atividade local uma solicitação de chave ou acesso. Use somente o nome da variável. Não envie valores.",
            "inputSchema":{"type":"object","properties":{"name":{"type":"string","pattern":"^[A-Z_][A-Z0-9_]{0,127}$"}},"required":["name"],"additionalProperties":false},
            "annotations":{"readOnlyHint":false,"destructiveHint":false,"openWorldHint":false}
        }),
    ];
    if !project.registered() {
        available.clear();
    }
    if project.request_prefix().is_some() {
        available.extend(requests::tools(project.share_bindings()));
    }
    if can_run && project.registered() {
        available.push(json!({
            "name":"vaultcenter_run",
            "description":"Executa apenas a tarefa fixa autorizada pelo dono. O processo não recebe entrada e a saída é descartada.",
            "inputSchema":no_args,
            "annotations":{"readOnlyHint":false,"destructiveHint":true,"idempotentHint":false,"openWorldHint":true}
        }));
    }
    if project.local_inbox() && project.request_prefix().is_some() {
        widget::register(&mut available);
    }
    json!({"tools":available})
}

fn call(id: &Value, params: &Value, can_run: bool, project: &mut impl BoundProject) -> Value {
    let bad = || error(id, -32602, "Parâmetros inválidos.");
    let Some(obj) = params.as_object() else {
        return bad();
    };
    if obj
        .keys()
        .any(|k| !matches!(k.as_str(), "name" | "arguments" | "_meta"))
    {
        return bad();
    }
    let empty = json!({});
    let Some(args) = params.get("arguments").unwrap_or(&empty).as_object() else {
        return bad();
    };
    match params.get("name").and_then(Value::as_str) {
        Some("vaultcenter_status") if project.registered() && args.is_empty() => {
            match project.check() {
                Some(report) => tool_result(
                    id,
                    json!({
                        "ok":report.missing.is_empty() && report.outdated.is_empty(),
                        "count":report.count,
                        "missing":report.missing,
                        "outdated":report.outdated
                    }),
                    false,
                ),
                None => tool_result(id, json!({"ok":false,"error":"check_unavailable"}), true),
            }
        }
        Some("vaultcenter_run") if project.registered() && can_run && args.is_empty() => {
            match project.run() {
                Some(ok) => tool_result(id, json!({"ok":ok}), !ok),
                None => tool_result(id, json!({"ok":false,"error":"task_unavailable"}), true),
            }
        }
        Some("vaultcenter_request_access") if project.registered() && args.len() == 1 => {
            let Some(name) = args.get("name").and_then(Value::as_str) else {
                return bad();
            };
            if !requests::valid_name(name) {
                return bad();
            }
            let ok = project.request(name);
            tool_result(id, json!({"recorded":ok,"granted":false}), !ok)
        }
        Some(tool @ ("vaultcenter_review" | "vaultcenter_review_status"))
            if project.local_inbox() =>
        {
            widget::review(
                id,
                tool,
                args,
                project,
                vaultcenter_core::review_signal::notify,
            )
        }
        Some(tool) => {
            let Some(request) = project
                .request_prefix()
                .and_then(|prefix| Request::parse(tool, args, prefix))
            else {
                return bad();
            };
            let receipt = project.propose_or_check(request).and_then(|raw| {
                request.receipt(&raw, project.request_prefix()?, project.share_bindings())
            });
            match receipt {
                Some(value)
                    if project.local_inbox()
                        && matches!(tool, "vaultcenter_import" | "vaultcenter_bind") =>
                {
                    widget::result(id, value)
                }
                Some(value) => tool_result(id, value, false),
                None => tool_result(id, json!({"ok":false,"error":"request_unavailable"}), true),
            }
        }
        None => bad(),
    }
}

fn dispatch(
    msg: Value,
    state: &mut State,
    can_run: bool,
    project: &mut impl BoundProject,
) -> Option<Value> {
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        return Some(error(&Value::Null, -32600, "Mensagem inválida."));
    };
    if msg["jsonrpc"] != "2.0" {
        return Some(error(&Value::Null, -32600, "Mensagem inválida."));
    }
    let Some(id) = msg.get("id") else {
        if *state == State::Initializing && method == "notifications/initialized" {
            *state = State::Ready;
        }
        // A notification must never trigger a tool call.
        return None;
    };
    if !(id.is_i64() || id.is_u64() || id.as_str().is_some_and(|s| s.len() <= 256)) {
        return Some(error(&Value::Null, -32600, "Identificador inválido."));
    }
    Some(match method {
        "initialize" if *state == State::New => {
            let version = match msg["params"]["protocolVersion"].as_str() {
                Some(v @ ("2024-11-05" | "2025-03-26" | "2025-06-18" | CURRENT)) => v,
                _ => CURRENT,
            };
            *state = State::Initializing;
            let mut capabilities = json!({"tools":{"listChanged":false}});
            if project.local_inbox() {
                capabilities["resources"] = json!({"subscribe":false,"listChanged":false});
            }
            response(
                id,
                json!({
                    "protocolVersion":version,
                    "capabilities":capabilities,
                    "serverInfo":{"name":"vaultcenter","version":env!("CARGO_PKG_VERSION")}
                }),
            )
        }
        "ping" => response(id, json!({})),
        _ if *state != State::Ready => error(id, -32002, "Inicialização incompleta."),
        "tools/list" => response(id, tools(can_run, project)),
        "tools/call" => call(id, &msg["params"], can_run, project),
        "resources/list" | "resources/templates/list" | "resources/read"
            if project.local_inbox() =>
        {
            widget::resource(id, method, &msg["params"])
        }
        _ => error(id, -32601, "Método desconhecido."),
    })
}

pub fn serve(
    mut input: impl BufRead,
    mut output: impl Write,
    can_run: bool,
    mut project: impl BoundProject,
) -> io::Result<()> {
    let mut state = State::New;
    let mut line = Vec::with_capacity(2048);
    loop {
        line.clear();
        let n = input
            .by_ref()
            .take((MAX_LINE + 1) as u64)
            .read_until(b'\n', &mut line)?;
        if n == 0 {
            return Ok(());
        }
        let result = if n > MAX_LINE {
            if line.last() != Some(&b'\n') {
                input.skip_until(b'\n')?;
            }
            Some(error(&Value::Null, -32600, "Mensagem grande demais."))
        } else {
            match serde_json::from_slice(&line) {
                Ok(msg) => dispatch(msg, &mut state, can_run, &mut project),
                Err(_) => Some(error(&Value::Null, -32700, "JSON inválido.")),
            }
        };
        if let Some(reply) = result {
            serde_json::to_writer(&mut output, &reply)?;
            output.write_all(b"\n")?;
            output.flush()?;
        }
    }
}
