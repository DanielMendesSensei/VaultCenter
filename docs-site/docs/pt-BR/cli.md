---
title: Terminal
---

# VaultCenter no terminal

O binário `vaultcenter` usa o mesmo catálogo, senha e vínculos do desktop. Sem `-w`, o destino é o cofre local. Para operações protegidas, a senha é lida pelo terminal sem eco. O primeiro uso protegido permite configurar a senha. Metadados e a execução de tarefas com autorização vigente continuam disponíveis com a janela bloqueada.

O pacote completo inclui dois programas opcionais. Use [`vaultcenter-rotate`](rotation.md) para processar políticas já aprovadas e gerenciar uma conta de serviço OpenAI. Use [`vaultcenter-session`](temporary-sessions.md) para autorizar uma tarefa com credenciais temporárias AWS. Nos pacotes RPM e DEB, esses programas ficam em `/usr/lib/vaultcenter/bin`.

## Cofre local {#cofre-local}

Execute na pasta do projeto. A cópia inclui todas as versões das chaves locais. Escolha um arquivo novo fora do projeto.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Em uma instalação com o cofre vazio, use `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Consulte o [guia de recuperação](local-vault.md) antes de trocar de computador.

## Teste sem conta AWS {#teste-sem-conta-aws}

Na raiz do repositório, instale a CLI com Rust estável.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

O perfil `demo` guarda somente versões e dados fictícios. O comando `simular` atualiza a versão consumida sem iniciar um processo. A demonstração ignora a entrada de `save` e recusa a leitura e a exportação de arquivos de segredos.

Cada comando aceita `--help`. Use `--json` para uma linha de JSON por resultado. O ambiente padrão é `dev`. Selecione contas AWS e a demonstração explicitamente com `-w` e o projeto com `-p`. O diretório atual nunca determina uma conta por conta própria.

## Conectar uma conta {#conectar-uma-conta}

Os exemplos seguintes usam nomes fictícios. Configure um perfil na AWS CLI v2 com as permissões mínimas para o seu prefixo. Use `--sso` com IAM Identity Center. Remova essa opção se o perfil usar `aws login`. Defina `ACCOUNT_ID` com os 12 dígitos da conta esperada e compare com o resultado de `identify` antes de conectar.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

O VaultCenter valida a identidade no STS e restringe as referências ao prefixo escolhido. O perfil AWS e a política IAM precisam seguir essa separação também. Use espaços diferentes para contas pessoais, empresas e ambientes que exigem níveis diferentes de acesso.

## Criar e compartilhar uma chave {#criar-e-compartilhar-uma-chave}

O comando `save` pede o valor sem eco. Não coloque o segredo nos argumentos. Com `--stdin`, forneça o valor diretamente por um canal privado de outro processo. O leitor retira uma quebra de linha final e aceita até 4096 bytes. Uma criação comum falha se o caminho já existe.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Dentro da pasta de cada projeto, use `init` uma vez por ambiente. Abaixo, o primeiro bloco se aplica à pasta do editor e o segundo à do indexador.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Os aplicativos podem usar nomes diferentes para um mesmo parâmetro. `bind` mescla referências. Para mudar o caminho de um vínculo existente, revise a origem e use `bind --replace NOME=/caminho`. Para remover só o vínculo local, use `unbind NOME`. Uma alteração de pasta ou vínculos invalida as autorizações de execução daquele ambiente.

Para investigar duplicatas já salvas em caminhos distintos, use `vaultcenter -w equipe compare --confirm`. A confirmação autoriza a leitura descriptografada de até 60 parâmetros vinculados nessa conta. A comparação acontece na memória e retorna somente os grupos de caminhos iguais. Nenhuma referência é trocada automaticamente.

## Importar e exportar {#importar-e-exportar}

Na raiz do projeto, use `scan` para listar nomes de arquivos locais e `import` sem `--apply` para ler a prévia. Revise os nomes, os indícios de dados sensíveis e as duplicatas. A classificação por nome é uma ajuda para a revisão.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- O leitor aceita arquivos regulares UTF-8 de até 1 MiB, com até 512 variáveis, nos formatos `.env`, `.env.sufixo` e `nome.env`. A importação exige um arquivo dentro do projeto. Não há execução de shell nem expansão de variáveis.
- Repita `--map` para selecionar várias variáveis. Com `--apply`, a CLI lê novamente o arquivo, confere a consistência dessa leitura durante a gravação e usa os valores presentes nessa execução. Uma prévia anterior não reserva a versão do arquivo.
- Um valor igual no destino pode ser reutilizado. Um valor diferente impede a importação. Uma falha de rede no meio de várias criações pode deixar parte dos parâmetros no SSM. Confira `list` e `audit` antes de repetir. O arquivo original fica intacto.
- Exporte apenas se o programa exigir dados em disco. `vaultcenter -w equipe -p editor export .env.local --confirm` cria um arquivo novo de texto simples na pasta do projeto, com modo `0600` em Unix. Arquivos existentes não são substituídos. Confira as permissões do diretório e as regras de exclusão do Git.

## Autorizar e executar {#autorizar-e-executar}

Revise o executável, o diretório, os scripts e as dependências. Use um caminho absoluto quando possível. Aprovar um gerenciador de pacotes também dá acesso ao código que ele iniciar. Os argumentos fazem parte do cadastro local e nunca devem conter segredos.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

A aprovação pede a senha e uma confirmação no terminal. Vale por 60 minutos por padrão, de 1 a 1440 minutos. A chamada precisa repetir o comando e os argumentos exatos depois de `--`. O núcleo confere a revisão, a pasta, os vínculos e o SHA-256 do executável. Scripts carregados por um interpretador e dependências continuam sob sua responsabilidade.

Quando os três fluxos estão conectados a um terminal interativo, o programa recebe esse terminal. Se algum fluxo estiver redirecionado, vale o modo restrito dos [agentes](agents.md), sem entrada ou saída e com limite de cinco minutos. O comando `run` devolve o código de saída do programa quando ele está entre 0 e 255.

## Trocar a chave e encontrar os consumidores {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Use os números reais do histórico. Uma restauração cria outra versão no SSM. O serviço não fornece uma troca condicional atômica entre a conferência e a gravação. Diante de divergência ou falha, consulte o histórico antes de repetir. Atualizar o parâmetro não cria nem revoga a credencial no provedor externo.

O diagnóstico compara os parâmetros disponíveis com a última execução registrada pelo VaultCenter. Uma chave nova só chega ao programa na próxima inicialização. `doctor` sai com 0 quando está tudo em dia, 2 se houver nomes ausentes ou versões antigas e 1 se a consulta falhar.

## Transportar apenas referências {#transportar-apenas-referencias}

Para criar um `vault.toml` novo na pasta atual, rode `vaultcenter -w equipe -p editor manifest write`. O manifesto inclui os ambientes cadastrados do projeto. Para um projeto com um único ambiente, o arquivo pode ser assim.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Revise a sensibilidade dos nomes e caminhos antes de compartilhar o arquivo. Ele não inclui valores, caminhos locais de execução ou autorizações. Em outra máquina, cadastre o espaço, entre na pasta do projeto e faça a conferência.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

A segunda linha substitui os vínculos locais **daquele ambiente** pelos que estiverem no arquivo nesse momento. Nenhum comando lê o manifesto automaticamente. Revise novamente a tarefa antes de autorizar a execução.

## Referência de comandos {#referencia-de-comandos}

Opções que valem para todos os comandos:

| Opção | Efeito |
| --- | --- |
| `-w`, `--workspace` | Escolhe o cofre. Sem ela, vale o cofre local. Para a AWS e a demonstração, a escolha é sempre explícita. |
| `-p`, `--project` | Projeto cadastrado no VaultCenter. |
| `-e`, `--env` | Ambiente do projeto. O padrão é `dev`. |
| `--json` | Uma linha de JSON por resultado, para scripts. |

| Comando | O que faz |
| --- | --- |
| `demo` | Prepara a demonstração isolada, sem acessar a AWS. |
| `profiles` | Lista os perfis locais da AWS CLI. |
| `login --profile P --region R [--sso]` | Abre a autenticação do perfil no navegador. |
| `identify --profile P --region R` | Confere pelo STS a conta do perfil. |
| `workspaces` | Lista os cofres cadastrados. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Liga o cofre de `-w` a uma conta, região e prefixo, depois de validar a sessão. |
| `list` | Lista só os metadados das chaves. |
| `compare --confirm` | Compara em memória até 60 chaves vinculadas e mostra só os caminhos duplicados. |
| `save CAMINHO [--expected-version N] [--stdin]` | Cria uma chave ou grava uma versão nova. Lê o valor sem eco. |
| `history CAMINHO` | Lista as versões, sem os valores. |
| `restore CAMINHO --version N --expected-version M --confirm` | Copia uma versão antiga como versão nova. |
| `projects` | Lista os projetos e os vínculos. |
| `init` | Cadastra a pasta atual para `-w`, `-p` e `-e`. |
| `bind NOME=/caminho... [--replace]` | Acrescenta vínculos. Mudanças revogam as autorizações do ambiente. |
| `unbind NOME...` | Remove o vínculo local sem apagar a chave. |
| `manifest write` / `manifest apply [--confirm]` | Grava ou aplica o `vault.toml` da pasta atual. |
| `scan` | Lista os arquivos `.env` da pasta atual, sem abri-los. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Mostra a prévia da importação. Só grava com `--map` e `--apply`. |
| `doctor` | Aponta nomes ausentes e versões antigas. Sai com 2 se houver pendências. |
| `export ARQUIVO --confirm` | Grava os valores em texto simples num arquivo novo, com permissão restrita. |
| `backup ARQUIVO` | Cria uma cópia criptografada de todas as versões do cofre local. |
| `recover ARQUIVO` | Restaura uma cópia num cofre local vazio. |
| `approve [--ttl-minutes N] -- COMANDO...` | Autoriza um comando exato, de 1 a 1440 minutos (60 por padrão). |
| `revoke -- COMANDO...` | Revoga a autorização de um comando exato. |
| `run -- COMANDO...` | Executa uma tarefa autorizada. |
| `audit` | Mostra os eventos locais, sem valores. |
| `request NOME` | Registra um pedido na atividade local, sem conceder acesso. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Inicia o servidor MCP por stdio. Veja [Agentes e MCP](agents.md). |

Cada comando aceita `--help` com a descrição completa das opções.
