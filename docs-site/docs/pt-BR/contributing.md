# Contribuir

O VaultCenter é código aberto sob a [licença MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Use dados fictícios e uma pasta temporária para testar. Não anexe arquivos `.env`, capturas de contas reais nem catálogos do SQLite. Para falhas de segurança, use o [canal privado](security.md#comunicar-problemas).

## Estrutura do código {#estrutura-do-codigo}

| Pasta | Conteúdo |
| --- | --- |
| `core/` | Núcleo em Rust: cofre local, criptografia, AWS, autorizações, pedidos, rotação e backup. |
| `cli/` | A CLI `vaultcenter`, o servidor MCP e os binários `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` e `vaultcenter-session`. |
| `src-tauri/` | O desktop em Tauri 2. |
| `src/` | A interface em React, os catálogos de idioma e os estilos. |
| `scripts/` | Empacotamento Linux, serviço do S3, unidades do systemd e testes do chaveiro. |
| `plugins/` | O plugin local com o cartão de revisão para clientes MCP. |
| `tests/` | Testes de interface com Playwright. |
| `docs-site/` | Esta documentação em MkDocs. |

## Verificação local {#verificacao-local}

Com os [pré-requisitos de compilação](install.md#compilar) instalados, rode na raiz:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Os testes do chaveiro usam uma sessão descartável. Nunca rode testes contra o seu cofre real.

## Documentação {#documentacao}

O português do Brasil é a língua de origem. As páginas ficam em `docs-site/docs/pt-BR/` e cada tradução numa pasta com o código do idioma, com os mesmos nomes de arquivo. Os rótulos de navegação e os textos do tema de cada idioma ficam em `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

O `build_config.py` gera o `mkdocs.yml` e inclui só os idiomas com todas as páginas traduzidas. Ao mudar uma página em português, atualize as traduções ou avise no pull request quais ficaram para trás. Mantenha os identificadores de título (`{#...}`), os blocos de código e os caminhos sem tradução.

## Traduções do app {#traducoes-do-app}

O processo para corrigir ou acrescentar um idioma da interface está em [Idiomas](languages.md#como-contribuir).

## Marca {#marca}

O V combina duas faixas dobradas em verde e menta. No centro, o recorte hexagonal lembra o encaixe do mecanismo de um cofre. O arquivo original é `public/vaultcenter.png`, um PNG de 1024 × 1024 com transparência, e os ícones de distribuição saem de `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. O desenho e o código usam a mesma licença MIT.

Os ícones desta documentação vêm do [Lucide](https://lucide.dev/), o mesmo conjunto usado no app, sob a licença ISC.
