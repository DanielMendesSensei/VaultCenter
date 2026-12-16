---
title: Programas locais
---

# Programas locais no Linux

O binário opcional `vaultcenter-app` inicia programas ligados a projetos de desenvolvimento do cofre local. A revisão é feita pelo dono do cofre em um terminal. Essa permissão é independente das aprovações de comandos do MCP e não acrescenta ferramentas ao servidor MCP.

## Antes de usar {#antes-de-usar}

Use somente em uma sessão pessoal e com um adaptador cujo código você revisou. Cada adaptador é um programa Python local. Ele recebe os valores das variáveis pelo ambiente. O código do aplicativo e os processos filhos podem ter acesso às credenciais. Escolha apenas os nomes necessários e remova as variáveis do ambiente de subprocessos que não as usam. Qualquer processo do mesmo usuário que consiga executar o iniciador pode solicitar um perfil autorizado. Proteja também essa conta do sistema.

O iniciador verifica o caminho, a identidade da pasta, os vínculos, o interpretador, o adaptador e os arquivos listados no perfil. A verificação não cobre automaticamente todas as dependências nem impede trocas simultâneas de arquivos por outro processo da mesma conta. Use pastas privadas e evite projetos que executem código de terceiros sem revisão. O isolamento de rede precisa ser implementado no verificador de cada projeto. A opção `check` fecha a entrada padrão e descarta as saídas.

## Preparar um perfil {#preparar-um-perfil}

Compile com `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Instale o binário em uma pasta pessoal protegida. Crie uma pasta privada em `~/.local/lib/vaultcenter/consumers/` para seus adaptadores. Cada arquivo precisa ter permissão `0600` ou `0700`. O Python do sistema executa o arquivo com `-I -B`. Não há interpretador de comandos entre o iniciador e o adaptador.

Guarde o plano em um JSON privado, fora do repositório. Use caminhos absolutos reais. O exemplo pressupõe que o projeto já esteja cadastrado no ambiente `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

O campo `names` ausente ou vazio inclui todos os vínculos. O campo `source` indica o arquivo usado na comparação inicial. Com `forward` ligado, o adaptador deve validar os argumentos antes de usá-los. Nunca aceite um programa arbitrário, um comando de shell, um diretório de plugins ou um arquivo de configuração escolhido pelo chamador. Não inclua credenciais nos argumentos.

## Conferir e autorizar {#conferir-e-autorizar}

Na aprovação local, digite `ATIVAR` e use a senha do VaultCenter. A digitação fica oculta. Você pode tentar até três vezes por revisão ou pressionar Enter com o campo vazio para cancelar.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

A opção `--compare` confere os valores vinculados no cofre e no arquivo original antes de registrar as autorizações. Uma diferença cancela o lote. Um teste útil deve abrir o carregador do aplicativo com uma cópia privada da configuração sem as linhas migradas. Confira o resultado antes de retirar essas linhas do original. Guarde uma cópia criptografada e repita o teste após a troca.

Para incluir os perfis de uso normal, revise o mesmo plano e aprove sem `--checks-only`. A validade padrão é de 24 horas. A opção explícita `--until-revoked` mantém os perfis autorizados até a revogação ou mudança dos vínculos. Após a limpeza dos arquivos, omita `--compare` ao renovar. Uma alteração em arquivo fixado impede a execução até uma nova revisão.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

A revogação afeta novas execuções. Processos existentes podem continuar com as credenciais anteriores até um reinício. Os perfis não viajam na cópia portátil do cofre. Conserve o plano e os adaptadores separadamente e revise as permissões ao recuperar uma instalação.

## Acrescentar identificadores depois da migração {#acrescentar-identificadores-depois-da-migracao}

Quando um identificador público tem o mesmo texto que uma credencial de teste, mantenha referências distintas. Assim, trocar a credencial não altera o identificador. Prepare um plano com todos os perfis de um único projeto, a mesma pasta e o mesmo arquivo de origem. Use `review` antes de `approve` com a opção `--add-id=EXAMPLE_CLIENT_ID`. A opção pode ser repetida para nomes terminados em `_CLIENT_ID` ou `_ACCESS_KEY_ID`. Cada variável ganha uma referência própria em `/local/<projeto>/dev/`.

A revisão mostra os nomes e os destinos. O arquivo deve continuar igual até a confirmação. A nova revisão do projeto invalida as autorizações anteriores e registra somente os perfis aprovados. A operação não remove linhas do arquivo de origem. Repita os testes com a configuração limpa antes de editar o arquivo. Atualize os manifestos e as cópias após a mudança.
