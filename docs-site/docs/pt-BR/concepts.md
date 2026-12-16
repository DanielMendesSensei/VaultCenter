# Conceitos

O VaultCenter separa três coisas que costumam ficar misturadas num `.env`: o valor secreto, o nome que cada programa espera e a permissão para usar o valor. Esta página explica os termos que aparecem no app, na CLI e no MCP.

## Cofre {#cofre}

Um cofre (na CLI, um espaço, escolhido com `-w`) é o lugar onde as chaves ficam. Há três tipos:

| Cofre | Onde ficam os valores | Quando usar |
| --- | --- | --- |
| **Cofre local** | No arquivo `local.sqlite3` deste computador, criptografados com uma chave guardada no chaveiro do sistema | Padrão. Funciona offline. Caminhos começam com `/local/`. |
| **Conta AWS** | No AWS Systems Manager Parameter Store, como `SecureString` | Para dividir chaves com uma equipe. Cada cofre AWS fica preso a um perfil, uma conta, uma região e um prefixo. |
| **Demonstração** | Em lugar nenhum: os valores são sintéticos | Para conhecer o app sem credenciais. |

Na CLI, omitir `-w` sempre escolhe o cofre local. A pasta atual nunca escolhe uma conta AWS sozinha.

## Chave e versão {#chave-e-versao}

Uma chave é um valor secreto guardado num caminho, como `/local/shared/model` ou `/equipe/dev/shared/model`. Cada gravação cria uma versão nova (`v1`, `v2`...). O histórico guarda as versões anteriores, e uma restauração copia uma versão antiga como versão nova, sem apagar nada.

Trocar o valor no VaultCenter não emite nem revoga a credencial no serviço de origem. Essa parte depende do provedor; veja [Provedores](providers.md).

## Projeto, ambiente e vínculo {#projeto-ambiente-e-vinculo}

- **Projeto** é uma pasta cadastrada com um nome, como `editor`.
- **Ambiente** separa configurações do mesmo projeto, como `dev` e `prod`. O padrão é `dev`.
- **Vínculo** associa o nome de uma variável ao caminho de uma chave, por exemplo `MODEL_KEY=/local/shared/model`.

Vários projetos podem apontar para a mesma chave com nomes diferentes. Quando a chave muda, todos recebem a versão nova na próxima execução, e o diagnóstico mostra quem ainda rodou com a anterior.

## Autorização {#autorizacao}

Uma autorização libera um comando exato (executável, argumentos e pasta) a receber os valores de um projeto e ambiente. Ela tem prazo e cai quando a pasta, os vínculos ou o executável mudam. O núcleo confere o SHA-256 do executável antes de cada execução.

Existem três trilhas de autorização, independentes entre si:

| Trilha | Quem usa | Onde é aprovada |
| --- | --- | --- |
| Tarefas da CLI | `vaultcenter run` | Senha e confirmação no terminal, de 1 a 1440 minutos |
| Tarefa fixa do MCP | Um agente de IA, com `vaultcenter_run` | Aprovação da mesma tarefa pela CLI |
| Programas locais | `vaultcenter-app` no Linux | Revisão no terminal, 24 horas por padrão |

## Pedidos da IA {#pedidos-da-ia}

Um agente conectado pelo MCP pode pedir para gerar, salvar, importar ou vincular chaves. O pedido entra na fila **Pedidos da IA** do app e expira em 15 minutos. Você aprova com a senha local e a confirmação do sistema. O agente recebe só o resultado: nomes e caminhos aprovados, nunca valores. Veja [Agentes e MCP](agents.md).

## Backup portátil e manifesto {#backup-portatil-e-manifesto}

- O **backup portátil** (`.vcbackup`) leva todas as versões das chaves locais, protegido por uma frase de recuperação. Ele não leva projetos, vínculos nem autorizações.
- O **manifesto** (`vault.toml`) leva só as referências de um projeto: nomes de variáveis e caminhos, sem valores. Serve para recriar os vínculos em outra máquina.

## Onde ficam os dados {#onde-ficam-os-dados}

- **Cofre local:** cada versão fica em `local.sqlite3`, com o valor criptografado por XChaCha20-Poly1305. A chave aleatória de 256 bits fica no chaveiro do sistema.
- **AWS:** os parâmetros ficam no Parameter Store como `SecureString`. O VaultCenter confere a conta pelo STS antes de acessar o SSM. Parâmetros novos usam a camada Standard e a chave KMS configurada para escrita, ou a padrão do SSM.
- **Neste computador:** o SQLite guarda perfis por nome, conta, região, caminhos, vínculos, versões observadas, autorizações e eventos. O histórico guarda até 200 eventos por cofre. No Linux, a pasta padrão é `~/.local/share/vaultcenter`.
- **A senha local** protege a janela e as operações privilegiadas no terminal. Autorizações vigentes continuam funcionando com a janela bloqueada.

Um programa autorizado pode ler e transmitir as variáveis que recebe. A exportação explícita cria um arquivo de texto simples. Os limites completos estão no [modelo de segurança](security.md).
