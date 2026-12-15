//! Constrain both sides of the approval inbox. Do not forward arbitrary JSON
//! arguments to the core or echo its internal records back to a client.
use serde_json::{json, Map, Value};
use vaultcenter_core::provider::authorized;

pub(super) const UUID_PATTERN: &str =
    "^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$";

pub(super) fn tools(share_bindings: bool) -> [Value; 5] {
    let status_description = if share_bindings {
        "Consulta um pedido pelo id. Só após aprovação retorna nomes e referências autorizados. Reinicie a sessão MCP após mudanças nos vínculos."
    } else {
        "Consulta o estado de um dos últimos 50 pedidos feitos nesta conexão. O projeto e os vínculos ficam no aplicativo."
    };
    let variable = json!({"type":"string","pattern":"^[A-Z_][A-Z0-9_]{0,127}$"});
    let named = json!({"type":"object","properties":{"name":variable},"required":["name"],"additionalProperties":false});
    let proposal = |name: &str, description: &str, schema: Value| {
        json!({
            "name":name, "description":description, "inputSchema":schema,
            "annotations":{"readOnlyHint":false,"destructiveHint":false,"openWorldHint":false}
        })
    };
    [
        proposal("vaultcenter_generate", "Pede que o app gere e vincule um segredo aleatório após aprovação. Informe somente o nome da variável.", named.clone()),
        proposal("vaultcenter_save", "Pede que o dono informe, aprove e vincule uma credencial no app. Nunca solicite ou envie o valor pelo chat.", named),
        proposal("vaultcenter_import", "Pede uma importação. O dono escolhe o .env, as variáveis e os vínculos no app. Não abra o arquivo nem envie seu caminho ou conteúdo.",
            json!({"type":"object","properties":{},"additionalProperties":false})),
        proposal("vaultcenter_bind", "Pede um vínculo com uma chave existente. O dono escolhe a chave no app ou confirma a referência sugerida. Nunca envie valores.",
            json!({"type":"object","properties":{"name":variable,"reference":{"type":"string","description":"Caminho absoluto da chave no cofre, se já for conhecido.","maxLength":1011,"pattern":"^/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*$"}},"required":["name"],"additionalProperties":false})),
        json!({
            "name":"vaultcenter_request_status",
            "description":status_description,
            "inputSchema":{"type":"object","properties":{"id":{"type":"string","pattern":UUID_PATTERN}},"required":["id"],"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"openWorldHint":false}
        }),
    ]
}

pub(super) fn valid_name(name: &str) -> bool {
    (1..=128).contains(&name.len())
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

fn valid_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            14 => b == b'4',
            19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
            _ => matches!(b, b'0'..=b'9' | b'a'..=b'f'),
        })
}

#[derive(Clone, Copy)]
pub enum Request<'a> {
    Propose {
        kind: &'static str,
        name: Option<&'a str>,
        reference: Option<&'a str>,
    },
    Status(&'a str),
}

impl<'a> Request<'a> {
    pub(super) fn parse(tool: &str, args: &'a Map<String, Value>, prefix: &str) -> Option<Self> {
        let kind = match tool {
            "vaultcenter_generate" => "generate",
            "vaultcenter_save" => "save",
            "vaultcenter_bind" => "bind",
            "vaultcenter_import" if args.is_empty() => {
                return Some(Self::Propose {
                    kind: "import",
                    name: None,
                    reference: None,
                })
            }
            "vaultcenter_request_status" if args.len() == 1 => {
                let id = args.get("id")?.as_str()?;
                return valid_id(id).then_some(Self::Status(id));
            }
            _ => return None,
        };
        let name = args.get("name")?.as_str()?;
        let reference = match args.len() {
            1 => None,
            2 if kind == "bind" => Some(
                args.get("reference")?
                    .as_str()
                    .filter(|s| authorized(prefix, s))?,
            ),
            _ => return None,
        };
        valid_name(name).then_some(Self::Propose {
            kind,
            name: Some(name),
            reference,
        })
    }

    pub(super) fn receipt(self, raw: &Value, prefix: &str, share_bindings: bool) -> Option<Value> {
        let id = raw["id"].as_str().filter(|s| valid_id(s))?;
        let expires = raw["expires"].as_u64()?;
        let status = raw["status"].as_str()?;
        if matches!(self, Self::Status(expected) if id != expected) {
            return None;
        }
        let mut result = json!({"id":id,"status":status,"expires":expires});
        match status {
            "pending" | "processing" | "rejected" | "expired" | "stale" | "failed" => (),
            "approved" if !share_bindings || matches!(self, Self::Propose { .. }) => (),
            "approved" => {
                // Imported .env variable names may also contain lowercase letters.
                let bindings = raw["bindings"].as_object()?;
                if !(1..=512).contains(&bindings.len())
                    || !bindings.iter().all(|(name, path)| {
                        valid_name(&name.to_ascii_uppercase())
                            && path.as_str().is_some_and(|s| authorized(prefix, s))
                    })
                {
                    return None;
                }
                result["bindings"] = Value::Object(bindings.clone());
            }
            _ => return None,
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "44444444-3333-4222-a111-000000000000";
    const PREFIX: &str = "/local/";

    #[test]
    fn receipts_never_forward_internal_records_or_unapproved_paths() {
        let mut data = json!({
            "id":ID, "status":"pending", "expires":42, "value":"private", "dir":"/private",
            "file":"/private/.env", "diagnostic":"private", "bindings":{"Api_Key":"/local/shared/key"}
        });
        let request = Request::Status(ID);
        for status in [
            "pending",
            "processing",
            "rejected",
            "expired",
            "stale",
            "failed",
        ] {
            data["status"] = json!(status);
            assert_eq!(
                request.receipt(&data, PREFIX, true),
                Some(json!({"id":ID,"status":status,"expires":42}))
            );
        }
        data["status"] = json!("approved");
        assert_eq!(
            request.receipt(&data, PREFIX, false),
            Some(json!({"id":ID,"status":"approved","expires":42}))
        );
        assert_eq!(
            request.receipt(&data, PREFIX, true),
            Some(json!({
                "id":ID,"status":"approved","expires":42,"bindings":{"Api_Key":"/local/shared/key"}
            }))
        );
        assert!(Request::Status("another")
            .receipt(&data, PREFIX, true)
            .is_none());
        for bad in [
            json!({}),
            json!({"KEY":"/other/path"}),
            json!({"KEY":"private"}),
            json!({"KEY":{"value":"private"}}),
            json!({"KEY=private":"/local/key"}),
        ] {
            data["bindings"] = bad;
            assert!(request.receipt(&data, PREFIX, true).is_none());
        }
        data["status"] = json!("private");
        assert!(request.receipt(&data, PREFIX, true).is_none());
    }
}
