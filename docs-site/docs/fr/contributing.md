# Contribuer

VaultCenter est un logiciel open source sous [licence MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Utilisez des données fictives et un dossier temporaire pour tester. Ne joignez ni fichiers `.env`, ni captures de comptes réels, ni catalogues SQLite. Pour les failles de sécurité, utilisez le [canal privé](security.md#comunicar-problemas).

## Structure du code {#estrutura-do-codigo}

| Dossier | Contenu |
| --- | --- |
| `core/` | Noyau en Rust : coffre local, chiffrement, AWS, autorisations, demandes, rotation et sauvegarde. |
| `cli/` | La CLI `vaultcenter`, le serveur MCP et les binaires `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` et `vaultcenter-session`. |
| `src-tauri/` | Le bureau en Tauri 2. |
| `src/` | L’interface en React, les catalogues de langues et les styles. |
| `scripts/` | Empaquetage Linux, service S3, unités systemd et tests du trousseau. |
| `plugins/` | Le plugin local avec la carte de vérification pour les clients MCP. |
| `tests/` | Tests d’interface avec Playwright. |
| `docs-site/` | Cette documentation en MkDocs. |

## Vérification locale {#verificacao-local}

Avec les [prérequis de compilation](install.md#compilar) installés, exécutez à la racine :

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Les tests du trousseau utilisent une session jetable. N’exécutez jamais de tests contre votre vrai coffre.

## Documentation {#documentacao}

Le portugais du Brésil est la langue source. Les pages se trouvent dans `docs-site/docs/pt-BR/` et chaque traduction dans un dossier portant le code de la langue, avec les mêmes noms de fichiers. Les libellés de navigation et les textes du thème de chaque langue se trouvent dans `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` génère le `mkdocs.yml` et n’inclut que les langues dont toutes les pages sont traduites. Quand vous modifiez une page en portugais, mettez à jour les traductions ou indiquez dans la pull request lesquelles sont restées en retard. Conservez sans traduction les identifiants de titre (`{#...}`), les blocs de code et les chemins.

## Traductions de l’application {#traducoes-do-app}

Le processus pour corriger ou ajouter une langue de l’interface se trouve dans [Langues](languages.md#como-contribuir).

## Marque {#marca}

Le V combine deux bandes pliées en vert et en menthe. Au centre, la découpe hexagonale rappelle l’emboîtement du mécanisme d’un coffre-fort. Le fichier d’origine est `public/vaultcenter.png`, un PNG de 1024 × 1024 avec transparence, et les icônes de distribution sont générées par `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. Le dessin et le code sont sous la même licence MIT.

Les icônes de cette documentation viennent de [Lucide](https://lucide.dev/), le même ensemble que celui utilisé dans l’application, sous licence ISC.
