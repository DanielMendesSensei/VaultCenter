---
title: Sessões AWS temporárias
---

# Sessões AWS temporárias para uma tarefa local

O `vaultcenter-session` entrega credenciais temporárias a um programa escolhido pelo dono do cofre. Ele usa o perfil, a conta e a região de um [espaço AWS já conectado](aws.md). Funciona pelo terminal, sem ferramenta de execução no MCP e sem criar uma chave no cofre, no SSM ou em um arquivo `.env`.

## Quando usar {#quando-usar}

Use para uma tarefa curta cujo resultado possa ser verificado pelo código de saída ou pelo efeito esperado no serviço. O programa roda na pasta atual, sem entrada padrão, saída padrão ou saída de erro. O VaultCenter informa o código de saída. Não use com serviços que precisem funcionar continuamente ou abrir um terminal interativo.

Compile com `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Os exemplos usam nomes fictícios. Substitua o espaço, a função e o caminho pelo programa instalado.

### Assumir uma função por 15 minutos {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

A função precisa existir na conta do espaço e permitir que o principal do perfil a assuma. Escolha uma função com as permissões mínimas da tarefa. O [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) emite uma nova sessão após a aprovação. Neste comando, o padrão é 15 minutos e o limite é 60. Uma credencial permanente do perfil pode assinar o pedido ao STS, mas nunca é entregue ao programa. Não há criação de função nem alteração de política IAM.

### Reutilizar o tempo restante de uma sessão de perfil {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Sem `--role-arn`, o perfil precisa fornecer uma credencial temporária com token, vencimento conhecido e entre 30 segundos e 60 minutos de validade restante. Se a sessão de SSO durar mais, use uma função de menor duração. O comando não abre o navegador, renova o login interativamente ou aceita uma credencial permanente como alternativa.

## O que conferir antes de aprovar {#o-que-conferir-antes-de-aprovar}

1. Revise a conta, o perfil, a região, a função ou o modo de sessão, a pasta, o executável, o SHA-256 e os argumentos. Não coloque segredos nos argumentos. Eles aparecem na revisão e podem ficar salvos no histórico do terminal.
2. Digite `EXECUTAR` e a senha local do VaultCenter. A revisão vence em cinco minutos e vale uma vez. O programa é conferido de novo antes do início. Uma nova execução exige outra autorização.
3. Confira o código de saída. O evento `awsSession` registra o espaço, a região, a hora e o resultado após a tentativa, sem os argumentos ou os valores das credenciais.

O cliente consulta [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) para confirmar a conta da origem. Quando há uma função, verifica também a identidade da nova sessão com as credenciais emitidas. Conta diferente, função divergente, falta do token, chave permanente, vencimento desconhecido ou duração fora do intervalo interrompem a operação.

O programa recebe `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` e `AWS_DEFAULT_REGION` em ambiente limpo. A consulta a metadados EC2 e as substituições de endpoint por configuração ficam desativadas. O perfil de origem e outras chaves do cofre não são injetados. O iniciador limita a espera ao prazo restante da sessão e tenta encerrar a tarefa ao atingir esse limite. O vencimento efetivo é aplicado pela AWS.

**O programa e seus descendentes podem usar ou copiar as credenciais.** Execute somente código de confiança. A revisão do executável não verifica dependências, scripts passados como argumentos nem acessos feitos pelo próprio programa. O prefixo de SSM do espaço restringe as operações do VaultCenter, não as permissões da sessão no IAM. Encerrar a tarefa não revoga a sessão na AWS. A credencial pode continuar válida até expirar.

## Amazon Bedrock {#amazon-bedrock}

Um programa que usa um SDK da AWS com autenticação SigV4 pode usar a sessão acima, desde que a função permita a operação e o modelo. Um cliente que exige `AWS_BEARER_TOKEN_BEDROCK` precisa de outro formato. A AWS oferece um [gerador oficial de tokens curtos para Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) para Python, JavaScript e Java. Um consumidor compatível pode chamar o gerador em memória a partir da sessão temporária. O token herda as permissões do principal e vence no máximo com a sessão de origem. O VaultCenter não converte a chave permanente de Bedrock nem grava o token gerado.
