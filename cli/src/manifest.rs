//! Portable references only. A repository cannot register commands, move the
//! project, choose a local profile, or switch the caller's environment.
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::Path;

pub type Bindings = BTreeMap<String, String>;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Project {
    name: String,
    workspace: String,
}

#[derive(Serialize, Deserialize)]
struct File {
    project: Project,
    #[serde(flatten)]
    environments: BTreeMap<String, Bindings>,
}

pub fn parse_bindings(pairs: &[String]) -> Result<Bindings> {
    let mut out = Bindings::new();
    for pair in pairs {
        let (key, path) = pair.split_once('=').context("Use NOME=/caminho.")?;
        ensure!(
            !key.is_empty() && path.starts_with('/') && !path.contains('='),
            "Use NOME=/caminho."
        );
        ensure!(
            out.insert(key.to_owned(), path.to_owned()).is_none(),
            "Vínculo repetido."
        );
    }
    Ok(out)
}

pub fn write(dir: &Path, workspace: &str, project: &str, projects: &[Value]) -> Result<usize> {
    let mut environments = BTreeMap::new();
    for row in projects.iter().filter(|r| r["project"] == project) {
        let name = row["env"].as_str().context("Ambiente inválido.")?;
        ensure!(
            name != "project",
            "Nome de ambiente reservado pelo manifesto."
        );
        environments.insert(
            name.to_owned(),
            serde_json::from_value::<Bindings>(row["bindings"].clone())?,
        );
    }
    ensure!(!environments.is_empty(), "Projeto não cadastrado.");
    let n = environments.len();
    let text = toml::to_string_pretty(&File {
        project: Project {
            name: project.to_owned(),
            workspace: workspace.to_owned(),
        },
        environments,
    })
    .map_err(|_| anyhow::anyhow!("Não foi possível gerar o manifesto."))?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(text.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(dir.join("vault.toml"))
        .map_err(|_| {
            anyhow::anyhow!(
                "Não foi possível criar vault.toml. Um arquivo existente não será sobrescrito."
            )
        })?;
    Ok(n)
}

pub fn read(dir: &Path, workspace: &str, project: &str, env: &str) -> Result<Bindings> {
    let path = dir.join("vault.toml");
    let meta = path
        .symlink_metadata()
        .context("Não foi possível localizar vault.toml.")?;
    ensure!(meta.is_file(), "Escolha um vault.toml regular, sem links.");
    let mut text = String::new();
    std::fs::File::open(&path)?
        .take(1_048_577)
        .read_to_string(&mut text)?;
    ensure!(text.len() <= 1_048_576, "O manifesto ultrapassa 1 MiB.");
    // TOML errors may contain arbitrary file contents. Never forward their text.
    let mut manifest: File =
        toml::from_str(&text).map_err(|_| anyhow::anyhow!("vault.toml inválido."))?;
    ensure!(
        manifest.project.name == project && manifest.project.workspace == workspace,
        "O projeto ou espaço informado não corresponde ao manifesto."
    );
    let refs = manifest
        .environments
        .remove(env)
        .context("O ambiente não consta no manifesto.")?;
    for (k, v) in &refs {
        if k.is_empty()
            || !k.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || !v.starts_with('/')
            || !v
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"/_.-".contains(&c))
        {
            bail!("O manifesto deve conter somente referências NOME=/caminho.")
        }
    }
    Ok(refs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn portable_references_never_carry_approval() {
        let dir = tempfile::tempdir().unwrap();
        let data = [
            json!({"project":"client", "env":"dev", "bindings":{"API_KEY":"/client/dev/key"}, "commands":[["other"]], "dir":"/private", "versions":{"API_KEY":5}}),
        ];
        write(dir.path(), "one", "client", &data).unwrap();
        let bytes = std::fs::read_to_string(dir.path().join("vault.toml")).unwrap();
        for field in ["commands", "versions", "other", "/private"] {
            assert!(!bytes.contains(field));
        }
        assert_eq!(
            read(dir.path(), "one", "client", "dev").unwrap()["API_KEY"],
            "/client/dev/key"
        );
        assert!(read(dir.path(), "two", "client", "dev").is_err());
        assert!(read(dir.path(), "one", "client", "prod").is_err());
        assert!(write(dir.path(), "one", "client", &data).is_err());
    }

    #[test]
    fn reject_untrusted_config_and_hide_source_text() {
        let dir = tempfile::tempdir().unwrap();
        for source in [
            "malformed 'sensitive'",
            "[project]\nname='a'\nworkspace='b'\ncommands=['sensitive']\n[dev]\nA='/x'",
            "[project]\nname='a'\nworkspace='b'\n[dev]\nA='sensitive'",
        ] {
            std::fs::write(dir.path().join("vault.toml"), source).unwrap();
            let e = read(dir.path(), "b", "a", "dev").unwrap_err();
            assert!(!format!("{e:?}").contains("sensitive"));
        }
        assert!(parse_bindings(&["K=/a".into(), "K=/b".into()]).is_err());
    }
}
