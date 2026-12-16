# Contribuir

VaultCenter es de código abierto bajo la [licencia MIT](https://github.com/DanielMendesSensei/VaultCenter/blob/main/LICENSE). Usa datos ficticios y una carpeta temporal para probar. No adjuntes archivos `.env`, capturas de cuentas reales ni catálogos de SQLite. Para fallos de seguridad, usa el [canal privado](security.md#comunicar-problemas).

## Estructura del código {#estrutura-do-codigo}

| Carpeta | Contenido |
| --- | --- |
| `core/` | Núcleo en Rust: bóveda local, cifrado, AWS, autorizaciones, solicitudes, rotación y copia de seguridad. |
| `cli/` | La CLI `vaultcenter`, el servidor MCP y los binarios `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` y `vaultcenter-session`. |
| `src-tauri/` | La aplicación de escritorio en Tauri 2. |
| `src/` | La interfaz en React, los catálogos de idiomas y los estilos. |
| `scripts/` | Empaquetado para Linux, servicio de S3, unidades de systemd y pruebas del llavero. |
| `plugins/` | El plugin local con la tarjeta de revisión para clientes MCP. |
| `tests/` | Pruebas de interfaz con Playwright. |
| `docs-site/` | Esta documentación en MkDocs. |

## Verificación local {#verificacao-local}

Con los [requisitos de compilación](install.md#compilar) instalados, ejecuta en la raíz:

```sh
npm ci
npm run check:i18n
npm run build
npm run test:ui
cargo test --workspace --locked
```

Las pruebas del llavero usan una sesión desechable. No ejecutes nunca las pruebas contra tu bóveda real.

## Documentación {#documentacao}

El portugués de Brasil es la lengua de origen. Las páginas están en `docs-site/docs/pt-BR/` y cada traducción va en una carpeta con el código del idioma, con los mismos nombres de archivo. Las etiquetas de navegación y los textos del tema de cada idioma están en `docs-site/i18n/<código>.json`.

```sh
uv venv docs-site/.venv
uv pip install --python docs-site/.venv/bin/python -r docs-site/requirements.txt
docs-site/.venv/bin/python docs-site/tools/build_config.py
docs-site/.venv/bin/python docs-site/tools/build_site.py serve -f docs-site/mkdocs.yml
```

`build_config.py` genera el `mkdocs.yml` e incluye solo los idiomas con todas las páginas traducidas. Cuando cambies una página en portugués, actualiza las traducciones o indica en el pull request cuáles se han quedado atrás. Conserva los identificadores de título (`{#...}`), los bloques de código y las rutas sin traducir.

## Traducciones de la app {#traducoes-do-app}

El proceso para corregir o añadir un idioma de la interfaz está en [Idiomas](languages.md#como-contribuir).

## Marca {#marca}

La V combina dos bandas dobladas en verde y menta. En el centro, el recorte hexagonal recuerda al encaje del mecanismo de una caja fuerte. El archivo original es `public/vaultcenter.png`, un PNG de 1024 × 1024 con transparencia, y los iconos de distribución salen de `npm run tauri -- icon public/vaultcenter.png -o src-tauri/icons`. El diseño y el código usan la misma licencia MIT.

Los iconos de esta documentación proceden de [Lucide](https://lucide.dev/), el mismo conjunto que usa la app, bajo la licencia ISC.
