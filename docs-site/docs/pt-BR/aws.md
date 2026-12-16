---
title: AWS Parameter Store
---

# AWS Parameter Store

O cofre local basta para quem trabalha sozinho. Para dividir chaves com uma equipe, conecte um prefixo do AWS Systems Manager Parameter Store. O VaultCenter trabalha com parâmetros hierárquicos do tipo `SecureString` e nunca transfere valores entre o cofre local e a AWS.

## Conectar pelo app {#conectar-pelo-app}

1. Configure um perfil da AWS CLI v2 com [acesso limitado ao prefixo do projeto](#exemplo-de-politica-de-leitura). Abra o seletor de cofres e escolha conectar uma conta. Selecione o perfil e a região.
2. Confira a conta que o STS identificou. Dê um nome ao cofre e informe uma pasta, por exemplo `/equipe/dev`. Use cofres diferentes para a conta pessoal e a da organização.
3. Em **Chaves**, escolha um parâmetro existente ou crie um `SecureString`. Em **Projetos**, cadastre a pasta e o ambiente. Use **Vincular** para associar o caminho ao nome esperado pelo programa.
4. Para migrar de um arquivo, abra **Importar arquivo .env**. Revise os nomes, as duplicatas e os destinos. O arquivo original é preservado, e a importação recusa substituir um valor diferente.
5. Autorize um comando de confiança e execute-o. O processo recebe as variáveis no ambiente e, na próxima execução, as versões atualizadas.

Um único parâmetro pode atender a mais de um projeto no mesmo cofre.

| Projeto | Variável recebida | Origem no SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexador | `API_KEY` | `/equipe/dev/shared/model` |

A comparação de duplicatas é opcional e acontece em memória. A consulta normal de chaves recupera só metadados. O histórico permite restaurar uma versão anterior como versão nova. A troca no SSM não emite nem revoga a chave no provedor externo. Os mesmos passos pelo terminal estão em [VaultCenter no terminal](cli.md#conectar-uma-conta).

## Encontrar os parâmetros no console {#encontrar-os-parametros-no-console}

O Parameter Store faz parte do AWS Systems Manager (SSM). No [console do Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), escolha a mesma conta e a mesma região do cofre e abra **Parameter Store**.

## Perfis {#perfis}

Use uma identidade de desenvolvimento com permissões limitadas. Para IAM Identity Center, configure o perfil com `aws configure sso` e renove a sessão com `aws sso login --profile equipe-dev`. Perfis de login pelo console usam `aws login --profile equipe-dev` quando compatíveis com a instalação da AWS CLI v2.

O desktop usa a AWS CLI no `PATH` para enumerar perfis e abrir o login. O SDK Rust resolve o perfil selecionado e confere a conta pelo STS. Perfis que dependem de `credential_process` não são suportados. Use regiões comerciais da partição `aws`. Os endpoints de STS e SSM são definidos pelo aplicativo. Não use endpoints personalizados ou regiões da China.

## Exemplo de política de leitura {#exemplo-de-politica-de-leitura}

O exemplo usa uma conta fictícia. Ajuste região, conta e prefixo antes de atribuir permissões. Comece em um ambiente de teste. Confira permissões já concedidas por outras políticas.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

A ação [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) precisa de `Resource: "*"`. Mesmo que a tela filtre os resultados, essa permissão permite consultar metadados de outros parâmetros da região fora do aplicativo. Não ponha segredos nos nomes ou descrições. Se os próprios nomes precisarem de isolamento, separe as contas.

- Para consultar e restaurar versões, acrescente `ssm:GetParameterHistory` ao segundo bloco. Essa permissão também pode expor a versão atual. Trate-a como acesso de leitura a segredos.
- Para criar, importar, atualizar ou restaurar, acrescente `ssm:PutParameter` ao segundo bloco. A verificação de gravação requer leitura. Nenhum fluxo exige permissão de exclusão.
- A comparação e a execução usam `GetParameter` individualmente. Não é preciso liberar `GetParametersByPath`, nem acesso amplo a todos os caminhos.
- Para parâmetros protegidos com uma chave KMS gerenciada pelo cliente, confira também a política dessa chave. Limite as permissões à chave correta. A leitura requer `kms:Decrypt`, a gravação Standard usa `kms:Encrypt` e a avançada usa `kms:GenerateDataKey`. Consulte a [documentação de criptografia do Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Novos parâmetros usam a camada Standard. Para exigir uma chave própria nas escritas, informe o ARN completo da chave KMS ao conectar o espaço, ou use `connect --kms-key-id ARN`. A chave precisa pertencer à região e à conta selecionadas. Se o ARN estiver ausente, o padrão de criação é `alias/aws/ssm`. As atualizações preservam a chave e a camada existentes e são recusadas se o identificador divergir do ARN exigido. A opção não migra parâmetros existentes nem restringe leituras por KMS. Aplique a restrição de leitura pelo IAM e pela política da chave. O limite de gravação do aplicativo é 4096 bytes.

A aplicação não cria usuários, altera políticas IAM, concede acesso entre contas ou provisiona chaves KMS. Revise as [orientações de acesso ao Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) antes de habilitar a escrita.
