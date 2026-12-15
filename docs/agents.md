# VaultCenter para agentes via MCP

O servidor fala [MCP por stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). O dono fixa o espaço, o projeto, o ambiente e, se necessário, uma única tarefa na configuração do cliente. A porta de entrada do agente não aceita comandos, argumentos, arquivos, perfis ou caminhos de parâmetros.

## Testar com dados fictícios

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

Peça ao agente para chamar `vaultcenter_status`. A demonstração começa com uma variável. Rode `vaultcenter -w demo save /demo/shared/openai --expected-version 1` em um perfil de demonstração novo para simular uma troca. O próximo diagnóstico identifica a referência desatualizada. `vaultcenter_run` atualiza a versão sintética.

## Limitar o acesso

Para uma conta real, comece sem a tarefa opcional, com os argumentos abaixo.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp"]
```

| Ferramenta | Entrada | Efeito |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Retorna `ok`, quantidade e os nomes das variáveis ausentes ou desatualizadas. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Registra um pedido nominal na atividade local. Não concede acesso nem envia mensagens. |
| `vaultcenter_run` | `{}` | Só aparece quando existe uma tarefa fixa na configuração. Retorna sucesso ou falha, sem saída do processo. |

Use apenas identificadores como `MODEL_KEY` nas solicitações. O dono consulta os pedidos em `vaultcenter -w equipe audit` ou na atividade do aplicativo. Se aprovar, ele próprio usa `bind` ou `approve` na [CLI](cli.md) ou a interface desktop. O servidor não oferece leitura de valores, exportação, cadastro, comparação, edição ou autorização.

## Vincular uma tarefa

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

## Fronteira de confiança

- Configure o servidor em uma localização controlada pelo dono, fora de repositórios de terceiros. Use um processo por ambiente e uma identidade AWS com acesso mínimo.
- Se o agente também tiver acesso irrestrito ao terminal, ao perfil AWS ou aos arquivos do usuário, ele poderá agir fora das limitações do protocolo. Isole o agente do usuário que mantém as credenciais sempre que esse for o risco.
- Use `vaultcenter_run` apenas com tarefas de confiança. O servidor atende uma requisição por vez e aguarda o término da tarefa ou o limite de cinco minutos.
- A comunicação usa uma mensagem JSON-RPC por linha, com limite de 64 KiB por mensagem recebida. O cliente começa com `initialize` e `notifications/initialized`. O servidor não abre uma porta de rede.
