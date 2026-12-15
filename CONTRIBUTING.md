# Contribuir com o VaultCenter

Use dados fictícios e uma pasta temporária para testar. Não anexe arquivos `.env`, capturas de contas reais ou catálogos do SQLite. Para falhas de segurança, use o [canal privado](SECURITY.md).

## Estrutura

| Pasta | Responsabilidade |
| --- | --- |
| `core` | Chaveiro, criptografia, recuperação, SSM, vínculos, SQLite e execução |
| `src-tauri` | Sessão desktop, confirmação nativa, área de transferência e permissões |
| `src` | Interface React em português |
| `cli` | Terminal, manifesto e servidor MCP via stdio |
| `tests` | Testes da interface com a comunicação nativa simulada |

## Verificação local

Com os [pré-requisitos de compilação](README.md#compilar) instalados, execute na raiz.

```sh
npm ci
npm run build
npx playwright install chromium
npm run test:ui
node cli/tests/widget.mjs
cargo fmt --all --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Se já houver Chromium local, defina `PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH` com o caminho do executável. Os testes Rust usam diretórios temporários e um servidor HTTP local para conferir o protocolo do SDK com valores artificiais. Os testes da interface cobrem os temas claro e escuro em duas dimensões. Nenhum teste automatizado precisa de uma conta AWS.

O teste do cartão usa Chromium sem rede, recibos fictícios, um iframe MCP Apps e uma simulação da ponte da OpenAI. Verifique a integração no cliente de destino antes de afirmar que aquele cliente exibe o cartão.

Para testar a janela nativa com um catálogo descartável em Linux ou macOS, execute `VAULTCENTER_HOME="$(mktemp -d)" npm run desktop` e entre na demonstração. A mudança de pasta isola o catálogo e a senha local. O chaveiro e os perfis do usuário continuam disponíveis.

No Linux, com GNOME Keyring, D-Bus e o módulo Python `pexpect` do sistema, rode `cargo build --locked -p vaultcenter` e `bash scripts/test-keyring.sh target/debug/vaultcenter`. O teste inicia uma sessão D-Bus e um diretório pessoal descartáveis, usa valores aleatórios, troca a versão de uma chave, aprova e revoga uma tarefa, testa a falha do chaveiro e restaura uma cópia em outra instalação. Rode sempre pelo script de shell.

Envie um pull request com o problema, a mudança, o resultado dos testes e as limitações observadas. Para alterações de interface, inclua uma captura feita na demonstração. Preserve a separação entre metadados e valores em todos os canais de saída.
