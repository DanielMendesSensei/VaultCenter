use crate::{
    dotenv::{self, Values},
    store::{Bindings, Project},
};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

const MAX_FILE_BYTES: u64 = 1024 * 1024;
const PREVIEW_TTL: Duration = Duration::from_secs(15 * 60);
type PreviewMap = HashMap<(String, PathBuf), (Instant, [u8; 32])>;
// Digests of the entire input live only for the lifetime of a preview. They
// never leave the process, including in logs or in the CLI's JSON response.
static PREVIEWS: LazyLock<Mutex<PreviewMap>> = LazyLock::new(Default::default);

fn checked_file(file: &str, project: Option<&Path>) -> Result<PathBuf> {
    let path = Path::new(file);
    ensure!(
        path.is_absolute(),
        "Selecione um arquivo com caminho absoluto."
    );
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .context("Nome de arquivo inválido.")?;
    ensure!(
        name == ".env" || name.starts_with(".env.") || name.ends_with(".env"),
        "Selecione um arquivo .env, .env.ambiente ou nome.env."
    );
    let parent = path
        .parent()
        .context("Pasta inválida.")?
        .canonicalize()
        .context("Pasta do arquivo não encontrada.")?;
    if let Some(dir) = project {
        ensure!(
            parent.starts_with(dir),
            "O arquivo precisa ficar na pasta do projeto."
        );
    }
    let checked = parent.join(name);
    if let Ok(md) = fs::symlink_metadata(&checked) {
        ensure!(
            md.is_file(),
            "O arquivo precisa ser regular e sem links simbólicos."
        );
    }
    Ok(checked)
}

fn read(file: &Path) -> Result<(Values, [u8; 32])> {
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let handle = opts
        .open(file)
        .context("Não consegui abrir o arquivo de variáveis.")?;
    let md = handle.metadata()?;
    ensure!(
        md.is_file() && md.len() <= MAX_FILE_BYTES,
        "Selecione um arquivo regular de até 1 MiB."
    );
    let mut input = Zeroizing::new(String::with_capacity(md.len() as usize));
    handle
        .take(MAX_FILE_BYTES + 1)
        .read_to_string(&mut input)
        .context("O arquivo precisa estar em UTF-8.")?;
    ensure!(
        (input.len() as u64) <= MAX_FILE_BYTES,
        "O arquivo mudou de tamanho. Refaça a prévia."
    );
    let digest = Sha256::digest(input.as_bytes()).into();
    let values = dotenv::parse(&input).map_err(anyhow::Error::msg)?;
    Ok((values, digest))
}

pub fn preview(slug: &str, file: &str) -> Result<Value> {
    Ok(preview_in(slug, file, None)?.0)
}

pub(crate) fn preview_in(slug: &str, file: &str, dir: Option<&Path>) -> Result<(Value, Values)> {
    let path = checked_file(file, dir)?;
    let (values, digest) = read(&path)?;
    let mut seen = HashMap::<&str, &str>::new();
    let mut result = Vec::with_capacity(values.len());
    for (name, value) in &values {
        let first = seen.entry(value.as_str()).or_insert(name);
        let upper = name.to_ascii_uppercase();
        let sensitive = [
            "KEY",
            "PASS",
            "TOKEN",
            "SECRET",
            "PRIVATE",
            "CREDENTIAL",
            "DATABASE",
            "DSN",
            "AUTH",
            "COOKIE",
            "SIGNATURE",
        ]
        .iter()
        .any(|token| upper.contains(token));
        result.push(json!({
            "name": name, "sensitive": sensitive,
            "duplicateOf": (*first != name && !value.is_empty()).then_some(*first)
        }));
    }
    let mut pending = PREVIEWS
        .lock()
        .map_err(|_| anyhow::anyhow!("Prévia indisponível."))?;
    pending.retain(|_, (when, _)| when.elapsed() < PREVIEW_TTL);
    if pending.len() >= 64 {
        if let Some(oldest) = pending
            .iter()
            .min_by_key(|(_, (when, _))| *when)
            .map(|(key, _)| key.clone())
        {
            pending.remove(&oldest);
        }
    }
    pending.insert((slug.to_owned(), path), (Instant::now(), digest));
    Ok((Value::Array(result), values))
}

pub fn selected(slug: &str, file: &str, dir: &str, bindings: &Bindings) -> Result<Values> {
    let path = checked_file(file, Some(Path::new(dir)))?;
    let (values, digest) = read(&path)?;
    let mut pending = PREVIEWS
        .lock()
        .map_err(|_| anyhow::anyhow!("Prévia indisponível."))?;
    let key = (slug.to_owned(), path);
    let preview = pending.remove(&key);
    drop(pending);
    ensure!(
        preview.is_some_and(|(when, previous)| when.elapsed() < PREVIEW_TTL && previous == digest),
        "O arquivo mudou ou a prévia expirou. Faça a prévia novamente."
    );
    ensure!(
        !bindings.is_empty(),
        "Selecione ao menos uma variável para importar."
    );
    let mut result: Values = BTreeMap::new();
    for (name, path) in bindings {
        let value = values
            .get(name)
            .context("A seleção contém uma variável ausente.")?;
        ensure!(
            !value.is_empty() && value.len() <= 4096,
            "Selecione apenas valores de 1 a 4096 bytes."
        );
        if let Some(old) = result.get(path) {
            ensure!(
                old == value,
                "Valores diferentes apontam para a mesma chave. Revise a seleção."
            );
        } else {
            result.insert(path.clone(), value.clone());
        }
    }
    Ok(result)
}

pub fn export(p: &Project, file: &str, values: &Values) -> Result<()> {
    crate::runtime::check_dir(p)?;
    let path = checked_file(file, Some(Path::new(&p.dir)))?;
    ensure!(
        !values.is_empty(),
        "O projeto não tem variáveis para exportar."
    );
    ensure!(
        !path.try_exists()?,
        "O arquivo já existe. Escolha outro nome para preservar a cópia atual."
    );
    let mut body = Zeroizing::new(String::new());
    for (name, value) in values {
        dotenv::encode(name, value, &mut body);
    }
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("Pasta inválida.")?)
        .context("Não consegui criar o arquivo protegido.")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    tmp.write_all(body.as_bytes())
        .context("A exportação falhou antes de salvar.")?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(&path)
        .map_err(|_| anyhow::anyhow!("Não foi possível salvar sem sobrescrever um arquivo."))?;
    Ok(())
}
