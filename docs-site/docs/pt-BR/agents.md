---
title: Agentes e MCP
---

# VaultCenter para agentes via MCP

O servidor fala [MCP por stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Você fixa o espaço, o projeto, o ambiente e, se necessário, uma única tarefa na configuração do cliente. A IA pode pedir mudanças nos vínculos. A aprovação acontece no aplicativo. Nunca envie uma credencial pelo chat.

A [rotação](rotation.md) e as [sessões STS](temporary-sessions.md) exigem aprovação local fora do MCP. O agente não pode configurar agendamentos, emitir uma sessão AWS ou receber a chave administrativa. Uma tarefa previamente autorizada usa a versão vigente na próxima execução. Revise o programa e suas dependências antes de permitir esse acesso.

## Usar vários projetos locais com uma configuração {#usar-varios-projetos-locais-com-uma-configuracao}

Se o cliente inicia o processo MCP na pasta do projeto, registre um servidor com `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Esse modo usa apenas o cofre local, no ambiente `dev`, sem execução de comandos. O servidor recusa `-w`, `-p`, outro ambiente e tarefas depois de `--`.

Guarde o mapa em uma pasta privada fora dos repositórios. Em Unix, o arquivo deve pertencer ao seu usuário, ter permissão `0600` e ser um arquivo regular sem links. Use caminhos absolutos canônicos, como os de `pwd -P`, e um identificador exclusivo por pasta. Inclua só as raízes que quer autorizar. O limite do arquivo é 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Em clientes com a seção `mcpServers`, a configuração fica assim.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

O processo escolhe a raiz mais específica ao iniciar. No exemplo, `editor/api/src` usa `editor-api`, `editor/docs` usa `editor` e `editor-old` fica fora do mapa. Sem correspondência, o MCP conecta com a lista de ferramentas vazia, sem abrir o catálogo. Nenhum arquivo dentro do repositório escolhe o escopo. O agente não pode alterá-lo por argumentos. Um cadastro com a mesma identidade em outra pasta interrompe a conexão.

Por padrão, cada entrada inclui suas subpastas. Use `"exact": true` em pastas que agrupam projetos independentes. No exemplo, `site` é autorizado e `site/cliente` fica sem ferramentas, mesmo que haja uma raiz mais ampla no mapa. Uma entrada explícita mais profunda continua valendo. Se uma pasta for removida, as outras rotas permanecem disponíveis. Remova a entrada antiga para evitar que o caminho volte a ser usado.

Antes do primeiro cadastro, ficam disponíveis os quatro tipos de pedido da fila, a consulta de recibo e a revisão local. Confira no app a criação do projeto, a pasta e o primeiro vínculo. Ao aprovar, o app grava o projeto e os vínculos juntos. Recusar ou deixar expirar mantém a pasta sem cadastro. Depois da aprovação, a sessão original ainda consulta o recibo. Reconecte para trabalhar com os novos vínculos.

O escopo acompanha a pasta do processo na inicialização. Ao mudar de projeto ou editar o mapa, encerre o processo e reconecte. Se o cliente sempre inicia em uma pasta fixa ou reutiliza o mesmo processo entre projetos, use o seletor local ou configure um servidor explícito por projeto.

### Escolher o projeto a cada pedido no Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Em um cliente sem pasta de trabalho confiável, como o Claude Desktop, use os seguintes argumentos no lugar dos anteriores.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

O seletor ignora a pasta atual. Para cada pedido de geração, cadastro de chave, importação ou vínculo, o VaultCenter abre uma lista local de projetos pelo `/usr/bin/zenity`. Confira o projeto e a pasta. Escolher o destino apenas coloca o pedido na fila. A aprovação continua no aplicativo. Cancelar, deixar a janela aberta por 45 segundos ou tentar sem interface gráfica interrompe o pedido.

O cliente recebe o identificador, o estado e o prazo. O cartão também mostra a contagem após a aprovação. O mapa e os vínculos ficam fora da resposta. A consulta aceita somente os 50 identificadores mais recentes emitidos pela mesma conexão. Reconectar encerra essa consulta. Não há diagnóstico geral, solicitação de acesso avulsa ou execução de tarefas nesse modo.

## MCP App e revisão em lote {#widget-e-revisao-em-lote}

Desde a versão 0.5.0, o VaultCenter inclui um [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) no servidor local: um cartão de revisão que aparece dentro da conversa. Nas versões anteriores ele se chamava widget. O recurso `ui://vaultcenter/review.html` usa o protocolo MCP Apps e aceita a ponte de widgets da OpenAI, então o mesmo cartão serve ao Claude e ao Codex. Ele funciona sem servidor HTTP, túnel ou conta na nuvem. A exibição depende do cliente e da versão: num terminal, o pedido aparece como texto. A configuração local por `stdio` precisa estar no computador que tem o cofre. Ela não conecta um chat remoto ao computador.

O cartão usa as cores, a fonte e os ícones do aplicativo e acompanha o tema claro ou escuro do cliente. Ele mostra o estado do pedido, o prazo e a contagem aprovada, nunca nomes de variáveis, caminhos ou valores.

![Cartão do MCP App com um pedido fictício pendente e o botão Revisar neste computador](../assets/images/review-widget.png)

1. Solicite uma importação por projeto ou o vínculo de uma referência existente. O pedido expira em 15 minutos. Aponte a IA para o VaultCenter e peça que não abra o arquivo nem mostre seu conteúdo.
2. No cartão, clique em **Revisar neste computador**. Se o cliente mostrar somente texto, peça para chamar `vaultcenter_review` com o identificador do pedido ou abra **Cofre local → Pedidos da IA → Revisar lote**. Desbloqueie o cofre na janela nativa. Confira o projeto destacado e os demais pedidos incluídos.
3. A revisão reúne até 20 projetos locais distintos em `dev`. Para cada importação, o aplicativo tenta o `.env` da raiz e, na ausência dele, um único arquivo com final `.env`. Se houver dúvida, escolha o arquivo no aplicativo. Use **Selecionar sugestões** e confira os nomes. Um vínculo com referência explícita exige que você marque a caixa do projeto ou da variável. Para escolher uma referência diferente ou procurar chaves iguais no cofre, use a revisão individual.
4. Clique em **Revisar**, confira os projetos que ficarão de fora, os arquivos e os destinos. Marque a confirmação, digite a senha local e selecione **Aprovar lote**. Confira o diálogo do sistema. A operação para na primeira falha de gravação e preserva o que já foi aprovado. Pedidos fora da seleção continuam na fila até serem atendidos ou expirarem.
5. Atualize o cartão para consultar aquele pedido. A ferramenta `vaultcenter_review_status` devolve apenas o identificador, o estado, o prazo e a contagem aprovada. A consulta geral `vaultcenter_request_status` de um projeto fixo também pode devolver nomes e referências aprovados. Nenhuma dessas ferramentas fornece valores ou autoriza comandos.

![Revisão no aplicativo com um de três projetos fictícios selecionado](../assets/images/review-batch.png)

### Instalar nos clientes locais {#instalar-nos-clientes-locais}

- **Codex e Claude Code** podem usar o mapa por pasta descrito acima. Reinicie o processo MCP após atualizar os binários. Para a abertura automática, instale `vaultcenter` e `vaultcenter-desktop` da mesma versão na mesma pasta de confiança.
- **Claude Desktop** mostra o cartão com a configuração `mcpServers` e o seletor Linux acima. No Linux, o arquivo é `~/.config/Claude/claude_desktop_config.json`. Ele pode guardar segredos de outros servidores, então edite você mesmo e não cole o conteúdo numa conversa. Se o cliente reiniciar a conexão, acompanhe os pedidos anteriores diretamente no VaultCenter.
- **ChatGPT Desktop e Codex** com suporte a [plugins locais](https://developers.openai.com/plugins/deploy/desktop-only) usam o pacote `vaultcenter-widget` da página de versões, que traz o MCP App como plugin. Ele pede o projeto pelo Zenity a cada solicitação. Crie primeiro o mapa em `~/.config/vaultcenter/projects.json` com permissão `0600` e confira o pacote pelo `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.2-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.2"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Reabra o cliente e confira se o plugin está habilitado. Se já houver um servidor por pasta, escolha apenas um deles para enviar cada pedido. O pacote contém os binários e as configurações públicas do plugin. Mantenha o mapa privado fora dele. Instale o pacote novo a cada versão. Para gerar o pacote a partir do código, compile os dois executáveis conforme o [guia de compilação](install.md#compilar) e rode `bash scripts/package-widget.sh` com uma pasta nova, fora do repositório.

## Conectar um projeto local {#conectar-um-projeto-local}

Cadastre o projeto e o ambiente no aplicativo ou rode `vaultcenter -p editor -e dev init` na pasta do projeto. Configure o cliente MCP com o caminho absoluto do binário instalado. O exemplo usa o cofre local padrão, sem acesso a uma tarefa.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Use o mesmo usuário e diretório de dados do aplicativo. Para um espaço AWS já cadastrado, inclua `"-w", "equipe"` antes de `"-p"`. Crie uma configuração por projeto e ambiente.

## Aprovar um pedido {#aprovar-um-pedido}

Por exemplo, peça à IA para gerar `JWT_SECRET` pelo VaultCenter e aguardar sua aprovação. Para uma credencial emitida por outro serviço, peça que ela solicite o cadastro da variável pelo nome.

1. A IA recebe um identificador, o estado do pedido e um prazo em segundos Unix. A solicitação pode chegar com o aplicativo fechado.
2. Abra o espaço correspondente no aplicativo, entre em **Pedidos da IA** e confira a ação, o projeto, a pasta, o ambiente e os vínculos. Para recusar, use **Recusar**.
3. Para salvar uma credencial externa, digite o valor no campo protegido do app. Para importar, escolha um arquivo dentro do projeto e selecione as variáveis na prévia. Para vincular, escolha uma chave existente ou confira a referência sugerida.
4. Revise o destino e confirme a aprovação com sua senha e o diálogo do sistema. A IA pode consultar o recibo pelo identificador. Só a consulta de um pedido aprovado em uma sessão de projeto fixo inclui os nomes e caminhos dos vínculos autorizados.

| Ferramenta | Entrada de exemplo | Efeito após aprovação |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Gera 32 bytes aleatórios no VaultCenter, salva como 64 caracteres hexadecimais e vincula a variável. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Salva e vincula o valor informado por você no app. |
| `vaultcenter_import` | `{}` | Importa e vincula a seleção feita no app. O agente não informa o caminho do arquivo nem recebe a prévia. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Vincula uma chave do mesmo espaço. A IA pode sugerir uma referência conhecida, por exemplo `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Consulta o pedido no mesmo espaço, projeto e ambiente. Não aprova nem renova o pedido. |

Para gerar, salvar ou vincular uma chave, escolha um nome de variável ainda livre no ambiente. A importação preserva os vínculos existentes e permite reutilizar referências com o mesmo valor. No cofre local, a prévia compara até 60 chaves para sugerir duplicatas. No espaço AWS, a prévia não percorre o cofre à procura de valores iguais.

Na tela abaixo, a primeira variável reutiliza uma chave existente, a segunda cria uma chave e a terceira fica fora da importação. O cliente MCP só recebe os dois vínculos escolhidos depois da aprovação.

![Prévia da importação no aplicativo com um projeto fictício e valores ocultos](../assets/images/pedidos-da-ia.png)

O pedido pode estar pendente (`pending`), em execução (`processing`), aprovado (`approved`), recusado (`rejected`), expirado (`expired`), desatualizado (`stale`) ou com falha (`failed`). Pedidos pendentes expiram em 15 minutos. O limite é de 50 pedidos em aberto por espaço. O recibo fica disponível por até 24 horas após a criação. Se houver falha, confira o cofre antes de repetir a operação.

Alterar vínculos revoga autorizações de comandos naquele ambiente. Reinicie o servidor MCP para trabalhar com a nova revisão. A sessão anterior ainda pode consultar o recibo pelo identificador. Os pedidos não permitem ler valores, aprovar, listar chaves, escolher arquivos ou gravar valores recebidos pelo protocolo.

## Testar com dados fictícios {#testar-com-dados-ficticios}

Instale a [CLI](cli.md), execute `vaultcenter demo` uma vez e registre um servidor local no cliente MCP. O exemplo abaixo usa o formato de clientes com a seção `mcpServers`. Use o caminho absoluto da instalação de confiança do binário.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Peça ao agente para chamar `vaultcenter_status`. A demonstração começa com uma variável. Rode `vaultcenter -w demo save /demo/shared/openai --expected-version 1` em um perfil de demonstração novo para simular uma troca. O próximo diagnóstico identifica a referência desatualizada. `vaultcenter_run` atualiza a versão sintética. As cinco ferramentas da fila de aprovação só aparecem em espaços locais ou AWS.

## Outras ferramentas {#outras-ferramentas}

| Ferramenta | Entrada | Efeito |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Retorna `ok`, quantidade e os nomes das variáveis ausentes ou desatualizadas. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Registra um pedido nominal na atividade local. Não concede acesso nem envia mensagens. |
| `vaultcenter_run` | `{}` | Só aparece quando existe uma tarefa fixa na configuração. Retorna sucesso ou falha, sem saída do processo. |

Use identificadores como `MODEL_KEY` nas solicitações. A ferramenta antiga `vaultcenter_request_access` só cria um registro na atividade. Para pedir uma mudança com aprovação no aplicativo, use as ferramentas da fila.

## Vincular uma tarefa {#vincular-uma-tarefa}

Escolha um programa de duração limitada, sem entrada interativa. Confira o repositório, o executável, os scripts e as dependências. O comando recebe os valores no ambiente, assim como qualquer processo filho que os herde. Ele ainda poderá acessar arquivos e a rede segundo as permissões do sistema operacional.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Depois, use os mesmos argumentos na configuração do servidor.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Em cada execução, o núcleo verifica a revisão do projeto, a identidade da pasta, o executável e seu SHA-256, os argumentos, as variáveis e o prazo. A aprovação vale 60 minutos por padrão. Defina um intervalo de 1 a 1440 com `approve --ttl-minutes 15 -- ...`. O bloqueio da janela não cancela uma autorização em vigor. O servidor fixa a revisão na inicialização. Se os vínculos mudarem, reinicie o MCP e revise as permissões.

O processo inicia com o ambiente limpo, apenas as variáveis autorizadas e, em Unix, um `PATH` fixo. O modo de agente recusa variáveis de controle, descarta os três fluxos do processo e limita a execução a cinco minutos. O agente recebe apenas o resultado. A operação fica registrada no catálogo local.

Para impedir novas execuções, rode `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Revogar não encerra um processo que já recebeu as variáveis. Mudar os vínculos também invalida as aprovações anteriores.

## Fronteira de confiança {#fronteira-de-confianca}

- Configure o servidor em uma localização controlada pelo dono, fora de repositórios de terceiros. Use um processo por ambiente e uma identidade AWS com acesso mínimo.
- Se o agente também tiver acesso irrestrito ao terminal, ao perfil AWS ou aos arquivos do usuário, ele poderá agir fora das limitações do protocolo. Isole o agente do usuário que mantém as credenciais sempre que esse for o risco.
- Use `vaultcenter_run` apenas com tarefas de confiança. O servidor atende uma requisição por vez e aguarda o término da tarefa ou o limite de cinco minutos.
- A comunicação usa uma mensagem JSON-RPC por linha, com limite de 64 KiB por mensagem recebida. O cliente começa com `initialize` e `notifications/initialized`. O servidor não abre uma porta de rede.
