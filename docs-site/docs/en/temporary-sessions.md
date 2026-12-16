---
title: Temporary AWS sessions
---

# Temporary AWS sessions for a local task

The `vaultcenter-session` command hands temporary credentials to a program chosen by the vault owner. It uses the profile, account and region of an [AWS workspace that is already connected](aws.md). It works from the terminal, with no run tool in MCP and without creating a key in the vault, in SSM or in a `.env` file.

## When to use it {#quando-usar}

Use it for a short task whose result can be checked through the exit code or the expected effect on the service. The program runs in the current folder, without standard input, standard output or standard error. VaultCenter reports the exit code. Do not use it with services that must run continuously or open an interactive terminal.

Build it with `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. The examples use fictitious names. Replace the workspace, the role and the path with those of your installed program.

### Assume a role for 15 minutes {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

The role must exist in the workspace's account and allow the profile's principal to assume it. Choose a role with the minimum permissions the task needs. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) issues a new session after approval. In this command, the default is 15 minutes and the maximum is 60. A permanent credential from the profile can sign the request to STS, but it is never handed to the program. No role is created and no IAM policy is changed.

### Reuse the remaining time of a profile session {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Without `--role-arn`, the profile must provide a temporary credential with a token, a known expiry and between 30 seconds and 60 minutes of remaining validity. If the SSO session lasts longer, use a role with a shorter duration. The command does not open the browser, does not renew the sign-in interactively and does not accept a permanent credential as a fallback.

## What to check before approving {#o-que-conferir-antes-de-aprovar}

1. Review the account, the profile, the region, the role or session mode, the folder, the executable, the SHA-256 and the arguments. Do not put secrets in the arguments. They appear in the review and may be saved in the terminal history.
2. Type `EXECUTAR` and the VaultCenter local password. The review expires in five minutes and can be used once. The program is checked again before it starts. A new run requires another authorization.
3. Check the exit code. The `awsSession` event records the workspace, the region, the time and the result after the attempt, without the arguments or the credential values.

The client calls [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) to confirm the source account. When a role is used, it also verifies the identity of the new session with the issued credentials. A different account, a mismatched role, a missing token, a permanent key, an unknown expiry or a duration outside the allowed range stops the operation.

The program receives `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` and `AWS_DEFAULT_REGION` in a clean environment. EC2 metadata lookups and endpoint overrides through configuration are disabled. The source profile and other vault keys are not injected. The launcher limits the wait to the time left in the session and tries to stop the task when that limit is reached. The actual expiry is enforced by AWS.

**The program and its descendants can use or copy the credentials.** Run only trusted code. Reviewing the executable does not check dependencies, scripts passed as arguments or access made by the program itself. The workspace's SSM prefix restricts VaultCenter's operations, not the session's IAM permissions. Ending the task does not revoke the session in AWS. The credential may remain valid until it expires.

## Amazon Bedrock {#amazon-bedrock}

A program that uses an AWS SDK with SigV4 authentication can use the session above, as long as the role allows the operation and the model. A client that requires `AWS_BEARER_TOKEN_BEDROCK` needs a different format. AWS provides an [official short-term token generator for Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) for Python, JavaScript and Java. A compatible consumer can call the generator in memory from the temporary session. The token inherits the principal's permissions and expires no later than the source session. VaultCenter does not convert the permanent Bedrock key and does not store the generated token.
