//! Explicit, bounded comparison across the selected workspace only. Never
//! persist an equality index or fetch secrets in the background.
use crate::{
    check_bindings,
    provider::{Provider, Workspace},
    store::Project,
};
use anyhow::{ensure, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use zeroize::Zeroizing;

fn paths(w: &Workspace, projects: Vec<Project>) -> Result<BTreeSet<String>> {
    let mut paths = BTreeSet::new();
    for p in projects {
        check_bindings(w, &p.bindings)?;
        paths.extend(p.bindings.into_values());
        ensure!(paths.len() <= 60,
            "A comparação aceita até 60 caminhos distintos vinculados por conta. Nenhum valor foi lido.");
    }
    Ok(paths)
}

// Use a bounded linear scan, avoiding a persistent or externally visible
// digest. Keys are dropped and zeroized before encoding the response.
#[derive(Default)]
struct Groups(Vec<(Zeroizing<String>, Vec<String>)>);

impl Groups {
    fn insert(&mut self, path: String, value: Zeroizing<String>) {
        if let Some((_, paths)) = self.0.iter_mut().find(|(known, _)| **known == *value) {
            paths.push(path);
        } else {
            self.0.push((value, vec![path]));
        }
    }

    fn finish(self) -> Value {
        let groups: Vec<_> = self
            .0
            .into_iter()
            .filter_map(|(_, paths)| (paths.len() > 1).then_some(paths))
            .collect();
        json!({"groups": groups})
    }
}

pub async fn inspect(w: &Workspace, projects: Vec<Project>) -> Result<Value> {
    let paths = paths(w, projects)?;
    let mut groups = Groups::default();
    if paths.len() > 1 {
        let provider = Provider::new(w).await?;
        for path in paths {
            let value = provider.read(&path, None).await?;
            groups.insert(path, value);
        }
    }
    Ok(groups.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> Workspace {
        crate::proposed_workspace(&json!({"workspace":"demo","demo":true})).unwrap()
    }

    fn with_paths(n: usize) -> Project {
        Project {
            bindings: (0..n)
                .map(|i| (format!("VAR_{i}"), format!("/demo/key/{i}")))
                .collect(),
            ..Project::default()
        }
    }

    #[test]
    fn deduplicates_aliases_and_bounds_reads_before_contacting_provider() {
        assert_eq!(
            paths(&workspace(), vec![with_paths(60), with_paths(30)])
                .unwrap()
                .len(),
            60
        );
        assert!(paths(&workspace(), vec![with_paths(61)]).is_err());
        let mut outside = with_paths(1);
        outside
            .bindings
            .insert("FOREIGN".into(), "/other/path".into());
        assert!(paths(&workspace(), vec![outside]).is_err());
    }

    #[test]
    fn output_contains_only_paths_with_matching_values() {
        let mut groups = Groups::default();
        for (path, value) in [
            ("/demo/a", "one"),
            ("/demo/b", "two"),
            ("/demo/c", "one"),
            ("/demo/d", "three"),
        ] {
            groups.insert(path.to_owned(), Zeroizing::new(value.to_owned()));
        }
        assert_eq!(groups.finish(), json!({"groups":[["/demo/a","/demo/c"]]}));
    }
}
