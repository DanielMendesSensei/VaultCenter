<p align="center"><img src="public/vaultcenter.png" width="104" height="104" alt="Símbolo do VaultCenter"></p>

<h1 align="center">VaultCenter</h1>
<p align="center">Uma chave no AWS Parameter Store, vários projetos com seus próprios nomes de variável.</p>
<p align="center"><a href="https://github.com/DanielMendesSensei/VaultCenter/releases">Downloads</a> · <a href="docs/cli.md">Terminal</a> · <a href="docs/agents.md">MCP</a> · <a href="docs/aws.md">AWS e IAM</a> · <a href="SECURITY.md">Segurança</a></p>

O VaultCenter é um aplicativo desktop em Rust e Tauri para organizar segredos de desenvolvimento. Importe variáveis de um `.env`, associe o mesmo parâmetro a vários aplicativos e veja quem ainda usou a versão antiga na última execução.

![Demonstração do VaultCenter com uma chave compartilhada. Um projeto já usa a versão 2 e o outro ainda usa a versão 1.](docs/vaultcenter.png)

## Experimente sem credenciais

Baixe o [aplicativo para Linux x86-64](https://github.com/DanielMendesSensei/VaultCenter/releases) ou [compile a partir do código](#compilar). Na primeira tela, escolha **Experimentar com dados de exemplo**.

1. Selecione **OpenAI**. Os dois projetos usam a mesma chave com nomes diferentes.
2. Clique em **Simular troca**. A versão da chave avança e os dois projetos ficam marcados como desatualizados.
3. Clique em **Reiniciar** em apenas um projeto. Compare as versões e abra **Histórico** para simular uma restauração.

A demonstração guarda o estado local entre sessões. Ela usa valores sintéticos, sem chamar a AWS, abrir arquivos de segredos ou iniciar programas. Para contas reais, a tela apresenta as tarefas autorizadas do projeto. O aplicativo não interrompe serviços que já estão rodando.

## Conecte um projeto

1. Configure um perfil da AWS CLI v2 com [acesso limitado ao prefixo do projeto](docs/aws.md). Crie a senha local da janela e escolha o perfil e a região.
2. Confira a conta que o STS identificou. Dê um nome ao cofre e informe uma pasta, por exemplo `/equipe/dev`. Use cofres diferentes para a conta pessoal e a organização.
3. Em **Chaves**, escolha um parâmetro existente ou crie um `SecureString`. Em **Projetos**, cadastre a pasta e o ambiente. Use **Vincular** para associar o caminho ao nome esperado pelo programa.
4. Para migrar de um arquivo, abra **Importar .env**. Revise os nomes, duplicatas e destinos. O arquivo original é preservado. A importação recusa substituir um valor diferente.
5. Autorize um comando de confiança e execute-o. O processo recebe as variáveis no ambiente. Na próxima execução, ele recebe as versões atualizadas.

Um único parâmetro pode atender a mais de um projeto no mesmo cofre.

| Projeto | Variável recebida | Origem no SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexador | `API_KEY` | `/equipe/dev/shared/model` |

A comparação de duplicatas é opcional e ocorre em memória. A consulta normal de chaves recupera metadados. O histórico permite restaurar uma versão anterior em uma nova versão. A troca no SSM não emite nem revoga uma chave junto ao provedor externo.

## Terminal e agentes

A CLI é um binário separado. O comando abaixo instala a CLI a partir do código-fonte e testa a demonstração.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

A [CLI](docs/cli.md) também cria um `vault.toml` com referências portáveis. O [servidor MCP](docs/agents.md) oferece diagnóstico, pedidos de acesso e a execução opcional de uma única tarefa configurada pelo dono, sem retornar os valores nem a saída do programa.

## Onde ficam os dados

- **AWS** guarda os parâmetros reais como `SecureString`. O VaultCenter confere a conta antes de acessar o SSM. Novos parâmetros usam a camada Standard e a chave KMS padrão do SSM.
- **Neste computador**, o SQLite guarda perfis por nome, conta, região, caminhos, vínculos, versões observadas, autorizações e eventos locais. No Linux, o padrão é `~/.local/share/vaultcenter` se `XDG_DATA_HOME` não estiver definido. Use `VAULTCENTER_HOME` com um caminho absoluto para separar instalações.
- **A senha local protege a janela**. A CLI, o MCP e outros processos do mesmo usuário dependem das permissões do sistema e da sessão AWS. Um programa autorizado pode ler e transmitir as variáveis recebidas. A exportação explícita cria texto simples. Leia o [modelo de segurança](SECURITY.md) antes de conectar dados reais.

## Compilar

Instale Rust estável, Node.js 22.12 ou superior da série 22 e os [pré-requisitos do Tauri 2](https://v2.tauri.app/start/prerequisites/) para o seu sistema. No Linux, eles incluem WebKitGTK 4.1 e GTK 3. Para desenvolver com dados de exemplo, não é preciso configurar um perfil AWS.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Para gerar os dois binários com a interface incorporada e empacotar o desktop em Linux, execute na raiz do projeto.

```sh
npm run build
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
npm run tauri -- bundle --ci --no-binary-patching --bundles rpm,deb
```

Os executáveis ficam em `target/release/vaultcenter-desktop` e `target/release/vaultcenter`. O desktop foi testado no Fedora 44 x86-64. Os pacotes Linux desta versão exigem glibc 2.39 ou posterior e as bibliotecas gráficas correspondentes. Windows e macOS ainda não foram validados.

## Contribuir

Veja o [guia de contribuição e testes](CONTRIBUTING.md), a [origem da marca](docs/brand.md) e a [licença MIT](LICENSE).
