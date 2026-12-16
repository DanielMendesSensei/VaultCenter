# Translating the VaultCenter documentation

This guide is for the agent that translates the MkDocs documentation into one or more
languages. Brazilian Portuguese is the source. Your languages and their codes are in the
request that sent you here. Work from the repository root.

## Inputs (read, never edit)

- Source pages: `docs-site/docs/pt-BR/*.md` (19 files). Read every file whole.
- App catalogs for your language: `src/locales/<code>.json` and `src/native-locales/<code>.json`.
  The keys are the Portuguese strings of the app and the values are the text the app shows in
  your language. When a bold label such as `**Cofre local → Pedidos da IA**` appears, look up
  each Portuguese part as a key and use its value, so readers find the same words on screen.
  For a label that is not a key, translate naturally and keep the same term on every page.
  In a right-to-left language (`"rtl": true` in `src/locales/languages.json`), write the
  arrow of these menu paths as `←`: Unicode does not mirror `→`, so it would point back to
  the first item.
  The catalogs also show the register (formal or informal address) to use.
- A finished English translation is in `docs-site/docs/en/`. You may read it to understand a
  sentence, but translate from the Portuguese source.
- English theme strings for reference: `docs-site/tools/theme-en.json`.

## Outputs (the only files you may create)

1. `docs-site/docs/<code>/<same file name>.md` for each of the 19 source pages.
2. `docs-site/i18n/<code>.json` with exactly these keys, all non-empty strings:
   - `site_description`: translation of "Segredos de desenvolvimento no seu computador ou no AWS Parameter Store, com aprovação do dono."
   - `ai_notice`: one or two short sentences that say, in your language: "This page was translated with AI and has not yet been reviewed by native speakers. If something is unclear, use the language selector to read it in English or Portuguese."
   - `theme_auto`, `theme_light`, `theme_dark`: "System theme", "Light theme", "Dark theme".
   - `Primeiros passos`, `Guias`, `Integrações`, `Referência`: the navigation section names ("Getting started", "Guides", "Integrations", "Reference").
   - every key of `docs-site/tools/theme-en.json`, translated. Keep `#` where it appears (it is a number placeholder).

Do not change any other file: not the pt-BR or en pages, not the tools, not `mkdocs.yml`.
Do not run `build_config.py` or MkDocs. Do not commit: the coordinator commits.

## What to translate and what to keep

Translate all prose: paragraphs, list items, table cells with words, headings, the `title:`
value in front matter, image alt text, admonition titles in quotes (`!!! tip "..."`), content
tab labels (`=== "..."`), and the Portuguese language names in the table of `languages.md`
(the "Idioma" column).

Keep exactly as in the source, byte for byte:

- every heading id suffix such as `{#criar-a-senha-local}`, even though the heading text changes;
- every fenced code block (```sh, ```json, ```toml ...), including comments and placeholder words inside;
- the prompt in the ```text block of `ai-setup.md`, which stays in English on every page;
- every inline code span in backticks (`vaultcenter`, `/local/shared/model`, `MODEL_KEY`, `--confirm`);
- every link and image target in parentheses, including `#anchors` and external URLs. Translate only the link text;
- HTML tags, their attributes and classes (`<div class="vc-hero" markdown>`, `<figure markdown>`), `{ .md-button }` attribute lists, `:lucide-...:` icon shortcodes, admonition types (`!!! tip`, `!!! warning`) and their indentation;
- product and service names: VaultCenter, MCP App, AWS, Parameter Store, Systems Manager, STS, SSM, KMS, IAM, S3, MCP, OpenAI, Codex, ChatGPT, Claude, GitHub, Linux, Fedora, GNOME Keyring, Secret Service, Zenity, Tauri, Rust, SQLite, XChaCha20-Poly1305, Argon2id, and similar.

"MCP App" is the name of the review card in every language. Do not call it widget, except in
file names and in the package name `vaultcenter-widget`.

Inside tables, keep cells that contain only code as they are. Dates like 15/12/2026 follow
your language's usual format. Numbers keep their value.

## Quality

- Write the way a careful technical writer native to the language would: natural word order,
  the usual technical vocabulary of that community, the same term for the same thing on every
  page. Do not translate word by word. Keep every fact, number, limit and warning.
- Language varieties: write in the variety itself, not in its standard neighbour, the same way
  the app catalog does. Egyptian, Levantine, Sudanese, Algerian and Moroccan Arabic in Arabic
  script; Western Punjabi in Shahmukhi; Nigerian Pidgin as written Naijá; Cantonese, Min Nan and
  Hakka in Traditional characters; Wu, Jin and Xiang in Simplified characters, each with its own
  written forms where they exist and shared written Chinese technical vocabulary otherwise.
- Right-to-left languages: write the text normally and do not add direction marks. Code, paths
  and English names stay in Latin script inside the sentence.
- Never use the characters U+2014 (em dash) or U+2013 (en dash). Use a comma, a colon,
  parentheses or two sentences.

## Check before you finish

For each of your languages, run from the repository root:

    python3 docs-site/tools/check_translation.py <code>

It compares your folder with the source: heading ids, code blocks, inline code, links, tags,
admonitions, tabs, titles, i18n keys and dashes. Fix every problem and run it again until it
prints `<code>: OK`. The same check runs as a test:

    LOCALES="<code> <code>" node --test docs-site/tools/translations.test.mjs

Then read two pages of each language whole again and fix anything that sounds unnatural.

## Report

In at most 6 lines per language: the checker's final line, the number of files written, any
term you were unsure about and what you chose, and anything you could not do.
