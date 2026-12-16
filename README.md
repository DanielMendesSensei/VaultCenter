<p align="center"><img src="public/vaultcenter.png" width="104" height="104" alt="Símbolo do VaultCenter"></p>

<h1 align="center">VaultCenter</h1>
<p align="center">Uma chave para vários projetos, no seu computador ou no AWS Parameter Store.</p>
<p align="center"><a href="https://github.com/DanielMendesSensei/VaultCenter/releases">Downloads</a> · <a href="https://vaultcenter.pages.dev/">Documentação</a> · <a href="docs/cli.md">Terminal</a> · <a href="docs/agents.md">MCP</a> · <a href="docs/aws.md">AWS e IAM</a> · <a href="SECURITY.md">Segurança</a></p>

O VaultCenter é um aplicativo desktop em Rust e Tauri para organizar segredos de desenvolvimento. **O cofre local funciona offline e usa o chaveiro do sistema.** A conexão à AWS é opcional. Importe um `.env`, vincule a mesma chave a vários projetos e acompanhe qual versão cada um usou.

## Rotação e credenciais temporárias

Em **Cofre local → Chaves → Rotação e alertas**, configure lembretes de vencimento, veja o histórico e confira os aplicativos afetados. A [rotação automática](docs/rotation.md) exige ativação por chave. A versão 0.7.0 pode gerar segredos internos compatíveis e gerenciar referências novas de contas de serviço da OpenAI. Chaves pessoais e credenciais importadas de provedores externos ficam com lembretes.

O [iniciador de sessões temporárias AWS](docs/temporary.md) entrega uma sessão com prazo limitado a um programa aprovado no terminal. A IA não recebe os valores nem pode configurar a rotação. Veja [as opções de cada provedor](docs/providers.md).

## Backup automático no S3

No Linux, o [serviço opcional de backup](docs/portable-s3.md) salva uma nova cópia criptografada quando você cria ou altera uma chave. Você escolhe o bucket da sua conta e autoriza uma série no terminal. A frase de recuperação permanece com você. O serviço fica desligado até a configuração explícita e não depende de uma sessão com um agente de IA.

Os pacotes RPM, DEB e o arquivo completo para Linux incluem o gerador e o instalador. Se você já configurou o serviço, preserve a autorização que está em uso.

## Idiomas e informações do aplicativo

Escolha o idioma na tela de entrada ou em **Configurações**. O aplicativo usa o idioma do sistema na primeira abertura e inclui [50 opções de idioma](docs/languages.md) para uso offline. Em **Configurações → Sobre o VaultCenter**, confira a versão, a licença MIT, o código-fonte e o site do autor, [Daniel Mendes](https://senseidanielmendes.com/). No Linux, os links usam o navegador padrão via `gio` do GLib.

## Comece no seu computador

1. Abra o VaultCenter e crie uma senha de pelo menos 12 caracteres. Se já usava a versão 0.1, entre com a mesma senha.
2. No **Cofre local**, clique em **Criar chave** ou **Importar arquivo .env**. O chaveiro da sessão precisa estar disponível. No Linux, use um serviço compatível com Secret Service, como o GNOME Keyring.
3. Em **Projetos**, escolha a pasta e vincule cada variável ao seu caminho, por exemplo `MODEL_KEY` a `/local/shared/model`. Confira o aplicativo e os argumentos antes de autorizar a execução.
4. Em **Configurações**, crie um [backup criptografado](docs/local.md) e guarde a frase de recuperação separadamente. Sem o chaveiro original ou uma cópia recuperável, a senha do VaultCenter sozinha não recupera os valores.

Na atualização para a versão 0.2, os espaços AWS e os vínculos continuam cadastrados. Nenhum segredo é transferido entre os cofres. As autorizações antigas de programas reais expiram na migração. Revise as tarefas e autorize novamente as que ainda precisar. O histórico local guarda até 200 eventos por cofre.

![Demonstração do VaultCenter com uma chave compartilhada. Um projeto já usa a versão 2 e o outro ainda usa a versão 1.](docs/vaultcenter.png)

## Experimente sem credenciais

Baixe o [aplicativo para Linux x86-64](https://github.com/DanielMendesSensei/VaultCenter/releases) ou [compile a partir do código](#compilar). Na primeira tela, escolha **Experimentar com dados de exemplo**.

1. Selecione **OpenAI**. Os dois projetos usam a mesma chave com nomes diferentes.
2. Clique em **Simular troca**. A versão da chave avança e os dois projetos ficam marcados como desatualizados.
3. Clique em **Reiniciar** em apenas um projeto. Compare as versões e abra **Histórico** para simular uma restauração.

A demonstração guarda o estado local entre sessões. Ela usa valores sintéticos, sem chamar a AWS, abrir arquivos de segredos ou iniciar programas. Para contas reais, a tela apresenta as tarefas autorizadas do projeto. O aplicativo não interrompe serviços que já estão rodando.

## Conecte a AWS se precisar compartilhar com uma equipe

1. Configure um perfil da AWS CLI v2 com [acesso limitado ao prefixo do projeto](docs/aws.md). Abra o seletor de cofres e escolha conectar uma conta. Selecione o perfil e a região.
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

A [CLI](docs/cli.md) também cria um `vault.toml` com referências portáveis. Para conectar uma IA, [configure o MCP de um projeto e ambiente](docs/agents.md). O servidor oferece diagnóstico e, se você habilitar, a execução de uma tarefa fixa já autorizada.

Para usar o mesmo cliente com várias pastas, há um [mapa privado de projetos](docs/agents.md#usar-vários-projetos-locais-com-uma-configuração). Nesse modo, o servidor fica limitado ao cofre local de desenvolvimento, sem executar comandos. Em clientes sem pasta fixa, o seletor opcional do Linux exige o Zenity. O primeiro pedido de cada projeto mostra o diretório e pede autorização no aplicativo antes do cadastro.

### Pedidos da IA

Experimente pedir “Gere uma `JWT_SECRET` para este projeto pelo VaultCenter e aguarde minha aprovação”. Abra **Pedidos da IA** no cofre correspondente e confira o projeto, a pasta, o ambiente e o destino. O pedido expira em 15 minutos. Para aprovar, informe sua senha local e confirme na janela do sistema.

- **Gerar** cria um segredo aleatório de 256 bits dentro do VaultCenter.
- **Salvar** abre um campo protegido para uma credencial que você já possui. Cole o valor só no aplicativo.
- **Importar** permite escolher um `.env` do projeto, revisar nomes e reaproveitar chaves iguais. Você decide quais variáveis entram.
- **Vincular** permite selecionar uma chave já guardada ou confirmar uma referência sugerida.

A IA consulta o resultado por identificador. Só os nomes e as referências aprovadas entram no recibo. A prévia do arquivo permanece no app. A mudança de vínculos invalida as autorizações de comandos desse ambiente. Reinicie a sessão MCP para usar a nova revisão.

### Revisar em lote pelo chat

Peça “Solicite a importação do meu `.env` pelo VaultCenter, sem ler o arquivo”. Nos clientes com suporte ao [widget local para Codex, ChatGPT e Claude](docs/agents.md#widget-e-revisão-em-lote), clique em **Revisar neste computador**. Se o cartão não aparecer, abra **Cofre local → Pedidos da IA → Revisar lote**.

Confira os arquivos e clique em **Selecionar sugestões**. Marque manualmente cada vínculo a uma chave existente. Antes de confirmar, confira o total de projetos e os destinos. O aplicativo pede a senha e a confirmação do sistema uma vez para até 20 projetos de desenvolvimento. O cartão acompanha o resultado sem exibir os valores. Os arquivos originais permanecem onde estavam.

## Onde ficam os dados

- **Cofre local** guarda cada versão em `local.sqlite3`, com o valor criptografado por XChaCha20-Poly1305. A chave aleatória de 256 bits fica no chaveiro do sistema.
- **AWS** guarda os parâmetros dos espaços conectados como `SecureString`. O VaultCenter confere a conta antes de acessar o SSM. Novos parâmetros usam a camada Standard e a chave KMS configurada para escrita ou a padrão do SSM.
- **Neste computador**, o SQLite guarda perfis por nome, conta, região, caminhos, vínculos, versões observadas, autorizações e eventos locais. No Linux, o padrão é `~/.local/share/vaultcenter` se `XDG_DATA_HOME` não estiver definido. Use `VAULTCENTER_HOME` com um caminho absoluto para separar instalações.
- **A senha local** protege a janela e operações privilegiadas no terminal. Autorizações temporárias permitem execuções com a janela bloqueada. Um programa autorizado pode ler e transmitir as variáveis recebidas. A exportação explícita cria texto simples. Leia o [modelo de segurança](SECURITY.md) antes de conectar dados reais.

## Compilar

Instale Rust estável, Node.js 22.12 ou superior da série 22 e os [pré-requisitos do Tauri 2](https://v2.tauri.app/start/prerequisites/) para o seu sistema. No Linux, instale também os arquivos de desenvolvimento do D-Bus, WebKitGTK 4.1 e GTK 3. Para a execução, tenha Zenity e um chaveiro com Secret Service na sessão gráfica.

```sh
git clone https://github.com/DanielMendesSensei/VaultCenter.git
cd VaultCenter
npm ci
npm run desktop
```

Para compilar a interface e preparar os pacotes Linux x86-64, execute na raiz do projeto.

```sh
npm run build
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export CFLAGS="-ffile-prefix-map=$HOME=/build"
export CXXFLAGS="$CFLAGS"
cargo build --workspace --release --locked --features vaultcenter-desktop/custom-protocol
out="$(mktemp -d)"
bash scripts/package-linux.sh "$out"
```

Os executáveis `vaultcenter-desktop`, `vaultcenter`, `vaultcenter-app`, `vaultcenter-backup`, `vaultcenter-rotate` e `vaultcenter-session` ficam em `target/release`. A pasta `$out` recebe os quatro pacotes e o arquivo de checksums. O desktop foi testado no Fedora 44 x86-64. Windows e macOS ainda não foram validados. Veja como [conferir a procedência dos pacotes](SECURITY.md#distribuição).

## Contribuir

Veja o [guia de contribuição e testes](CONTRIBUTING.md), a [origem da marca](docs/brand.md) e a [licença MIT](LICENSE).
