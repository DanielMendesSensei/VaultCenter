# Solução de problemas

Problemas comuns, o que significam e o que fazer. Se o seu caso não estiver aqui, abra uma [issue no GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) com dados fictícios. Para falhas de segurança, use o [canal privado](security.md#comunicar-problemas).

## Chaveiro indisponível {#chaveiro-indisponivel}

O cofre local guarda a chave de criptografia no chaveiro do sistema. No Linux, isso exige uma sessão gráfica com Secret Service, como o GNOME Keyring.

1. Confira se você entrou pela sessão gráfica, e não só por SSH.
2. Desbloqueie o chaveiro e tente de novo.
3. Se a entrada do chaveiro sumiu, não apague o catálogo nem reinstale o app: isso não recupera a chave. Preserve a pasta antiga e recupere um backup numa instalação separada, como mostra o [guia do cofre local](local-vault.md#recuperar-em-outro-computador).

## O app não abre: versão da glibc {#o-app-nao-abre-versao-da-glibc}

Os builds publicados exigem glibc 2.39 ou mais nova. Distribuições mais antigas mostram um erro com `GLIBC_2.39 not found`. Atualize a distribuição ou [compile a partir do código](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Os pacotes RPM e DEB colocam a CLI em `/usr/lib/vaultcenter/bin`, fora do `PATH`. Crie um link em `~/.local/bin`, como mostra a [instalação](install.md#instalar).

## O agente não vê as ferramentas do VaultCenter {#o-agente-nao-ve-as-ferramentas}

Com o mapa privado de projetos, o servidor MCP só oferece ferramentas quando o processo começa dentro de uma pasta cadastrada. Fora do mapa ele fica sem ferramentas, de propósito.

- Confira se o cliente abriu a sessão na pasta do projeto.
- Confira se a pasta está em `~/.config/vaultcenter/projects.json`.
- Depois de mudar vínculos, reinicie a sessão MCP. A sessão antiga continua com a revisão anterior.

Os detalhes estão em [Agentes e MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## O pedido da IA sumiu {#o-pedido-da-ia-sumiu}

Pedidos pendentes expiram em 15 minutos. Peça de novo ao agente e abra **Pedidos da IA** no cofre correspondente. Se o cartão de revisão não aparecer no chat, use **Cofre local → Pedidos da IA → Revisar lote**.

## O cartão aparece sem botões {#o-cartao-aparece-sem-botoes}

Nas versões 0.6.0 e 0.7.0, o cartão do MCP App fica parado em "Review in VaultCenter", sem **Revisar neste computador**. O cliente bloqueia o script do cartão porque o hash dele na política de segurança (CSP) do cartão ficou desatualizado nessas versões. A versão 0.7.1 corrige o defeito: atualize o VaultCenter e reinicie o cliente de IA. Até atualizar, o pedido continua válido: abra **Cofre local → Pedidos da IA** no app e aprove por lá.

## O seletor de projeto não aparece {#o-seletor-de-projeto-nao-aparece}

O modo `--choose-project`, usado em clientes sem pasta fixa como o Claude Desktop, abre o seletor pelo Zenity. Instale o Zenity e confira se o cliente roda na sua sessão gráfica.

## `doctor` termina com código 2 {#doctor-termina-com-codigo-2}

O diagnóstico usa três códigos de saída:

| Código | Significado |
| --- | --- |
| `0` | Tudo em dia. |
| `2` | Falta algum nome ou algum programa rodou com uma versão antiga. Reinicie o programa ou confira os vínculos. |
| `1` | A consulta falhou, por exemplo por sessão AWS expirada. |

## A execução foi recusada {#a-execucao-foi-recusada}

Uma autorização cai quando muda a pasta, um vínculo ou o executável. O núcleo compara o SHA-256 do executável a cada execução, então uma atualização do programa também pede nova aprovação. Revise o comando e autorize de novo.

Fora de um terminal interativo, a execução roda em modo restrito: sem entrada e sem saída, com limite de cinco minutos.

## A sessão AWS expirou {#a-sessao-aws-expirou}

Renove o login do perfil com `aws sso login --profile <perfil>` ou `aws login --profile <perfil>` e tente de novo. Perfis que dependem de `credential_process` não são suportados, nem regiões da China. Veja [AWS Parameter Store](aws.md#perfis).

## A importação recusou um valor {#a-importacao-recusou-um-valor}

A importação não substitui um valor diferente já guardado no destino. Escolha outro caminho ou confira qual dos dois está certo antes de gravar uma versão nova. Se uma falha de rede interromper várias criações na AWS, confira `list` e `audit` antes de repetir.

## Uma tradução parece errada {#uma-traducao-parece-errada}

As traduções do app e desta documentação foram feitas com IA e ainda não passaram por falantes nativos. Nos diálogos do app, o botão **English** mostra o texto de referência. Antes de aprovar algo, confira a pasta, o ambiente, a ação e o destino. Correções são bem-vindas; veja [Idiomas](languages.md#como-contribuir).
