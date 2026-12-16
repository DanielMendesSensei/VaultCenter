//! The chat surface is a receipt and a doorbell. The desktop owns the file
//! picker, preview, authentication, selection and commit.
use super::{error, requests::UUID_PATTERN, response, tool_result, BoundProject, Request};
use serde_json::{json, Map, Value};

const URI: &str = "ui://vaultcenter/review.html";
const MIME: &str = "text/html;profile=mcp-app";
const HTML: &str = include_str!("review.html");

pub(super) fn register(tools: &mut Vec<Value>) {
    let schema = json!({
        "type":"object","properties":{"id":{"type":"string","pattern":UUID_PATTERN}},
        "required":["id"],"additionalProperties":false
    });
    tools.push(json!({
        "name":"vaultcenter_review",
        "title":"VaultCenter · Revisar neste computador",
        "description":"Abre a revisão local de um pedido pendente pelo id. O dono pode reunir pedidos no aplicativo. Não aprova, não escolhe arquivo nem recebe chaves.",
        "inputSchema":schema,
        "annotations":{"readOnlyHint":false,"openWorldHint":false,"destructiveHint":false}
    }));
    for tool in tools.iter_mut() {
        let name = tool["name"].as_str().unwrap_or_default();
        // A standards-compliant host defaults to both model and app. Keep
        // the existing, more detailed diagnostics and all writes model-only.
        if matches!(
            name,
            "vaultcenter_import" | "vaultcenter_bind" | "vaultcenter_review"
        ) {
            let visibility = if name == "vaultcenter_review" {
                json!(["model", "app"])
            } else {
                json!(["model"])
            };
            tool["_meta"] = json!({
                "ui":{"resourceUri":URI,"visibility":visibility},
                "openai/outputTemplate":URI,
                "openai/widgetAccessible":name == "vaultcenter_review"
            });
        } else {
            tool["_meta"] = json!({"ui":{"visibility":["model"]},"openai/widgetAccessible":false});
        }
    }
    // A separate, non-rendering tool lets the card refresh without focusing
    // a window again or requesting an expanded receipt from a fixed scope.
    tools.push(json!({
        "name":"vaultcenter_review_status",
        "description":"Atualiza o cartão de revisão com o estado e a contagem, sem nomes ou caminhos.",
        "inputSchema":schema,
        "annotations":{"readOnlyHint":true,"openWorldHint":false,"destructiveHint":false},
        "_meta":{"ui":{"visibility":["app"]},"openai/visibility":"private","openai/widgetAccessible":true}
    }));
}

pub(super) fn resource(id: &Value, method: &str, params: &Value) -> Value {
    match method {
        "resources/list" => response(
            id,
            json!({"resources":[{
                "uri":URI,"name":"VaultCenter","mimeType":MIME,
                "description":"Revisão local de pedidos, sem valores ou caminhos."
            }]}),
        ),
        "resources/templates/list" => response(id, json!({"resourceTemplates":[]})),
        "resources/read" if params["uri"] == URI => response(
            id,
            json!({"contents":[{
                "uri":URI,"mimeType":MIME,"text":HTML,
                "_meta":{
                    "ui":{"prefersBorder":false,"csp":{
                        "connectDomains":[],"resourceDomains":[],"frameDomains":[],"baseUriDomains":[]
                    }},
                    "openai/widgetPrefersBorder":false,
                    "openai/widgetDescription":"Local VaultCenter review status. Only the desktop can approve a request.",
                    "openai/widgetCSP":{"connect_domains":[],"resource_domains":[],"frame_domains":[]}
                }
            }]}),
        ),
        _ => error(id, -32002, "Recurso indisponível."),
    }
}

pub(super) fn result(id: &Value, receipt: Value) -> Value {
    let mut out = tool_result(id, receipt, false);
    if out["result"]["structuredContent"]["status"] == "pending" {
        out["result"]["content"].as_array_mut().unwrap().push(json!({
            "type":"text",
            "text":"Aguardando revisão local. Se o cartão não aparecer, abra VaultCenter → Pedidos da IA ou use vaultcenter_review com o id deste pedido. Nunca envie chaves ou senhas no chat."
        }));
    }
    out
}

pub(super) fn review(
    id: &Value,
    tool: &str,
    args: &Map<String, Value>,
    project: &mut impl BoundProject,
    notify: impl FnOnce(&str) -> anyhow::Result<()>,
) -> Value {
    let Some(request @ Request::Status(wanted)) = project
        .request_prefix()
        .and_then(|prefix| Request::parse("vaultcenter_request_status", args, prefix))
    else {
        return error(id, -32602, "Parâmetros inválidos.");
    };
    // Always check the original project/connection, including when this tool
    // is called directly without the iframe. Visibility is not authorization.
    let receipt = project.propose_or_check(request).and_then(|raw| {
        let mut public = request.receipt(&raw, project.request_prefix()?, false)?;
        if public["status"] == "approved" {
            let count = raw["bindings"].as_object()?.len();
            if !(1..=512).contains(&count) {
                return None;
            }
            public["count"] = json!(count);
        }
        Some(public)
    });
    let Some(receipt) = receipt else {
        return tool_result(id, json!({"ok":false,"error":"request_unavailable"}), true);
    };
    if tool == "vaultcenter_review" && receipt["status"] == "pending" && notify(wanted).is_err() {
        let mut fallback = result(id, receipt);
        fallback["result"]["isError"] = json!(true);
        fallback["result"]["content"][1]["text"] =
            json!("Abra o VaultCenter neste computador e selecione Pedidos da IA para revisar.");
        return fallback;
    }
    if tool == "vaultcenter_review_status" {
        tool_result(id, receipt, false)
    } else {
        result(id, receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::Report;

    const ID: &str = "55555555-5555-4555-8555-555555555555";
    struct Fixture(&'static str);
    impl BoundProject for Fixture {
        fn local_inbox(&self) -> bool {
            true
        }
        fn registered(&self) -> bool {
            true
        }
        fn share_bindings(&self) -> bool {
            true
        }
        fn check(&mut self) -> Option<Report> {
            panic!()
        }
        fn run(&mut self) -> Option<bool> {
            panic!()
        }
        fn request(&mut self, _: &str) -> bool {
            panic!()
        }
        fn request_prefix(&self) -> Option<&str> {
            Some("/local/")
        }
        fn propose_or_check(&mut self, r: Request<'_>) -> Option<Value> {
            assert!(matches!(r, Request::Status(_)));
            Some(json!({
                "id":ID,"status": self.0,"expires":4_000_000_000_u64, "diagnostic":"private",
                "dir":"/private","bindings":{"PRIVATE_KEY":"/local/private/key","SECOND":"/local/private/other"}
            }))
        }
    }

    #[test]
    fn widgets_only_have_review_and_minimal_status() {
        let tools = crate::mcp::tools(true, &Fixture("pending"));
        for tool in tools["tools"].as_array().unwrap() {
            let name = tool["name"].as_str().unwrap();
            let meta = &tool["_meta"];
            let app = matches!(name, "vaultcenter_review" | "vaultcenter_review_status");
            let render = matches!(
                name,
                "vaultcenter_import" | "vaultcenter_bind" | "vaultcenter_review"
            );
            assert_eq!(
                meta["ui"]["visibility"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("app")),
                app
            );
            assert_eq!(meta["openai/widgetAccessible"], app);
            assert_eq!(meta["ui"]["resourceUri"] == URI, render);
            assert_eq!(meta["openai/outputTemplate"] == URI, render);
        }
        let body = resource(&json!(1), "resources/read", &json!({"uri":URI}));
        let item = &body["result"]["contents"][0];
        assert_eq!(item["mimeType"], MIME);
        assert_eq!(item["_meta"]["ui"]["csp"]["connectDomains"], json!([]));
        assert!(
            HTML.contains("ui/notifications/initialized") && HTML.contains("connect-src 'none'")
        );
        assert!(!HTML.contains("vaultcenter_request_status"));
        for uri in [
            "file:///tmp/secret",
            "ui://vaultcenter/review.html?anything",
        ] {
            let excluded = resource(&json!(1), "resources/read", &json!({"uri":uri}));
            assert_eq!(excluded["error"]["code"], -32002);
            assert!(!excluded.to_string().contains(uri));
        }
    }

    fn base64(bytes: &[u8]) -> String {
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let n = chunk
                .iter()
                .enumerate()
                .fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
            for i in 0..4 {
                if i <= chunk.len() {
                    out.push(TABLE[(n >> (18 - 6 * i) & 63) as usize] as char);
                } else {
                    out.push('=');
                }
            }
        }
        out
    }

    // 0.6.0 and 0.7.0 shipped a card whose script the CSP blocked, because the
    // version inside the script changed and the hash did not.
    #[test]
    fn inline_script_matches_csp_hash_and_release() {
        use sha2::{Digest, Sha256};
        assert_eq!(base64(b"VaultCenter"), "VmF1bHRDZW50ZXI=");
        assert_eq!(HTML.matches("<script").count(), 1);
        let script = HTML
            .split_once("<script>")
            .and_then(|(_, rest)| rest.split_once("</script>"))
            .map(|(body, _)| body)
            .expect("review.html has one inline script");
        let hash = base64(&Sha256::digest(script.as_bytes()));
        assert!(
            HTML.contains(&format!("script-src 'sha256-{hash}'")),
            "Set the CSP of review.html to script-src 'sha256-{hash}'"
        );
        assert!(HTML.contains(&format!(
            "appInfo:{{name:\"VaultCenter\",version:\"{}\"}}",
            env!("CARGO_PKG_VERSION")
        )));
    }

    #[test]
    fn only_a_matching_pending_review_may_notify_and_no_fields_leak() {
        for state in [
            "pending",
            "processing",
            "approved",
            "expired",
            "failed",
            "rejected",
            "stale",
        ] {
            for tool in ["vaultcenter_review", "vaultcenter_review_status"] {
                let mut signaled = false;
                let result = review(
                    &json!(1),
                    tool,
                    json!({"id":ID}).as_object().unwrap(),
                    &mut Fixture(state),
                    |id| {
                        assert_eq!(id, ID);
                        signaled = true;
                        Ok(())
                    },
                );
                assert_eq!(signaled, state == "pending" && tool == "vaultcenter_review");
                let mut expected = json!({"id":ID,"status":state,"expires":4_000_000_000_u64});
                if state == "approved" {
                    expected["count"] = json!(2)
                }
                assert_eq!(result["result"]["structuredContent"], expected);
                let text = result.to_string();
                assert!(
                    !text.contains("private")
                        && !text.contains("PRIVATE_KEY")
                        && !text.contains("SECOND")
                );
            }
        }
        for args in [
            json!({"id":"00000000-0000-4000-8000-000000000000"}),
            json!({"id":ID,"file":"/private"}),
            json!({"id":"invalid"}),
        ] {
            let result = review(
                &json!(1),
                "vaultcenter_review",
                args.as_object().unwrap(),
                &mut Fixture("pending"),
                |_| panic!(),
            );
            assert!(result["result"]["isError"] == true || result["error"]["code"] == -32602);
        }
        let failure = review(
            &json!(1),
            "vaultcenter_review",
            json!({"id":ID}).as_object().unwrap(),
            &mut Fixture("pending"),
            |_| anyhow::bail!("private message"),
        );
        assert_eq!(failure["result"]["isError"], true);
        assert!(!failure.to_string().contains("private message"));
    }
}
