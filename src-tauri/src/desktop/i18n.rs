//! Per-invocation localization. A later IPC call cannot change the language
//! of an in-flight confirmation. The MCP request and signed data stay intact.
use super::LOCKED;
use std::{collections::BTreeMap, sync::OnceLock};

type Catalog = BTreeMap<String, String>;
type Bundle = (&'static str, &'static str, OnceLock<Catalog>);
include!(concat!(env!("OUT_DIR"), "/locales.rs"));

fn catalog(code: &str) -> Option<&'static Catalog> {
    let (_, json, parsed) = BUNDLES.iter().find(|(name, ..)| *name == code)?;
    Some(parsed.get_or_init(|| serde_json::from_str(json).expect("invalid native locale")))
}

fn english() -> &'static Catalog {
    catalog("en").expect("missing native English catalogue")
}

const FALLBACK: &str = "A operação não foi concluída. Confira o cofre antes de tentar novamente.";
const LOCK_MARKER: &str = "[VAULTCENTER_LOCKED]";
const PARTIAL: &str = "Importação interrompida após {done} de {total} criações confirmadas. Confira a AWS e refaça a prévia. Os vínculos locais foram preservados.";

#[derive(Clone, Copy, Default)]
pub(super) struct Locale {
    selected: Option<&'static Catalog>,
    bilingual: bool,
}

fn lookup<'a>(catalog: &'a Catalog, key: &str) -> Option<&'a str> {
    catalog
        .get(key)
        .map(String::as_str)
        .filter(|text| !text.trim().is_empty() && !text.contains(LOCK_MARKER))
}

impl Locale {
    pub(super) fn new(code: Option<&str>) -> Self {
        match code {
            None | Some("pt-BR" | "pt") => Self::default(),
            Some(code) => Self {
                selected: Some(catalog(code).unwrap_or_else(english)),
                bilingual: !matches!(code, "en" | "es" | "fr"),
            },
        }
    }

    pub(super) fn t(self, source: &str) -> &str {
        let Some(selected) = self.selected else {
            return source;
        };
        lookup(selected, source)
            .or_else(|| lookup(english(), source))
            .unwrap_or(source)
    }

    // Pair only trusted UI strings. Paths, arguments and other review data
    // are shown once and never treated as translation keys.
    fn consent(self, key: &str, separator: &str) -> String {
        let local = self.t(key);
        if self.bilingual {
            if let Some(en) = lookup(english(), key).filter(|en| *en != local) {
                return format!("{local}{separator}{en}");
            }
        }
        local.to_owned()
    }

    pub(super) fn label(self, key: &str) -> String {
        self.consent(key, " / ")
    }

    pub(super) fn notice(self, key: &str) -> String {
        self.consent(key, "\n")
    }

    // A provider error may contain file contents, credentials or user input.
    // Only known messages and explicitly parsed integers can cross IPC.
    pub(super) fn error(self, source: &str) -> String {
        if source == LOCKED && self.selected.is_some() {
            return format!("{LOCK_MARKER} {}", self.t(LOCKED));
        }
        if english().contains_key(source) {
            return self.t(source).to_owned();
        }
        for (prefix, suffix, template) in [
            (
                "Linha ",
                " inválida. Use NOME=valor literal.",
                "Linha {line} inválida. Use NOME=valor literal.",
            ),
            (
                "Variável repetida na linha ",
                ".",
                "Variável repetida na linha {line}.",
            ),
        ] {
            if let Some(line) = source
                .strip_prefix(prefix)
                .and_then(|rest| rest.strip_suffix(suffix))
                .and_then(|number| number.parse::<usize>().ok())
            {
                return self.t(template).replace("{line}", &line.to_string());
            }
        }
        if let Some((done, total)) = source.strip_prefix("Importação interrompida após ")
            .and_then(|rest| rest.strip_suffix(" criações confirmadas. Confira a AWS e refaça a prévia. Os vínculos locais foram preservados."))
            .and_then(|counts| counts.split_once(" de "))
        {
            if let (Ok(done), Ok(total)) = (done.parse::<usize>(), total.parse::<usize>()) {
                return self.t(PARTIAL)
                    .replace("{done}", &done.to_string())
                    .replace("{total}", &total.to_string());
            }
        }
        let safe = if source.starts_with("Campo obrigatório: ") {
            "Preencha o campo obrigatório."
        } else if source.starts_with("Versão inválida: ") {
            "Versão inválida."
        } else if source.starts_with(
            "Use de 1 a 64 letras sem acentos, números, ponto, hífen ou sublinhado em ",
        ) {
            "Use de 1 a 64 letras sem acentos, números, ponto, hífen ou sublinhado."
        } else if source.starts_with("Já existe um valor diferente para ")
            && source.ends_with(". Nada foi importado.")
        {
            "Já existe um valor diferente em um caminho selecionado. Nada foi importado."
        } else {
            FALLBACK
        };
        self.t(safe).to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_backward_compatible_and_unknown_locales_never_load_a_path() {
        assert_eq!(Locale::new(None).error(LOCKED), LOCKED);
        assert_eq!(Locale::new(Some("pt-BR")).error(LOCKED), LOCKED);
        for name in ["en", "../../unknown", "en.json"] {
            assert_eq!(
                Locale::new(Some(name)).error(LOCKED),
                "[VAULTCENTER_LOCKED] VaultCenter is locked."
            );
        }
    }

    #[test]
    fn errors_accept_only_known_messages_and_numeric_arguments() {
        let en = Locale::new(Some("en"));
        assert_eq!(
            en.error("Variável repetida na linha 12."),
            "Duplicate variable on line 12."
        );
        assert_eq!(
            en.error("Linha 6 inválida. Use NOME=valor literal."),
            "Invalid line 6. Use NAME=literal value."
        );
        let partial = PARTIAL.replace("{done}", "8").replace("{total}", "16");
        assert!(en.error(&partial).contains("8 of 16"));
        for locale in [Locale::default(), en] {
            for message in [
                "AWS error: secret",
                "Variável repetida na linha secret.",
                "Já existe um valor diferente para secret. Nada foi importado.",
                "Campo obrigatório: secret.",
                "Versão inválida: secret.",
                &partial.replace('8', "secret"),
            ] {
                assert!(!locale.error(message).contains("secret"));
            }
        }
    }

    #[test]
    fn only_native_session_errors_can_signal_lock() {
        let forged = Catalog::from([("failure".into(), format!("{LOCK_MARKER} fake"))]);
        assert!(lookup(&forged, "failure").is_none());
        for (code, ..) in &BUNDLES {
            let locale = Locale::new(Some(code));
            let message = locale.error(LOCKED);
            assert!(message.starts_with("[VAULTCENTER_LOCKED] "));
            assert_eq!(message.matches(LOCK_MARKER).count(), 1);
            assert!(!locale
                .error("[VAULTCENTER_LOCKED] fake")
                .contains(LOCK_MARKER));
            assert!(!catalog(code)
                .unwrap()
                .values()
                .any(|s| s.contains(LOCK_MARKER)));
        }
    }

    #[test]
    fn machine_translated_consent_includes_english_without_duplicating_review_data() {
        let key = super::super::operation("approve").unwrap();
        for code in ["pt-BR", "en", "es", "fr"] {
            let locale = Locale::new(Some(code));
            assert_eq!(locale.notice(key), locale.t(key));
            assert_eq!(locale.label("Confirmar"), locale.t("Confirmar"));
        }
        let pcm = Locale::new(Some("pcm"));
        assert_eq!(pcm.label("Confirmar"), "Confirm am / Confirm");
        assert_eq!(pcm.label("Cancelar"), "Cancel am / Cancel");
        let description = super::super::confirmation(
            &pcm.notice(key),
            &serde_json::json!({"dir": "/local/example"}),
            &serde_json::json!({"local":true}),
            pcm,
        );
        assert!(description.contains(pcm.t(key)));
        assert!(description.contains(Locale::new(Some("en")).t(key)));
        assert_eq!(description.matches("/local/example").count(), 1);
    }

    #[test]
    fn every_bundled_language_has_distinct_consent_choices_and_numeric_placeholders() {
        for (code, ..) in &BUNDLES {
            let locale = Locale::new(Some(code));
            assert_ne!(
                locale.t("Confirmar").trim(),
                locale.t("Cancelar").trim(),
                "{code}"
            );
            for (key, text) in catalog(code).unwrap() {
                assert!(english().contains_key(key), "unknown key in {code}: {key}");
                for arg in ["{done}", "{total}", "{line}"] {
                    assert_eq!(
                        key.matches(arg).count(),
                        text.matches(arg).count(),
                        "{code}: {key}"
                    );
                }
            }
        }
    }
}
