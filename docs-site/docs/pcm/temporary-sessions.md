---
title: Temporary AWS sessions
---

# Temporary AWS sessions for local task

Di `vaultcenter-session` dey give temporary credentials to program wey di owner of di vault choose. E dey use di profile, di account and di region of [AWS workspace wey you don already connect](aws.md). E dey work through terminal, without tool to run commands for MCP and without e create key inside di vault, SSM or `.env` file.

## When to use am {#quando-usar}

Use am for short task wey you fit check di result through di exit code or di effect wey you expect for di service. Di program dey run for di current folder, without standard input, standard output or standard error. VaultCenter dey tell you di exit code. No use am with services wey need to run continuously or open interactive terminal.

Compile am with `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Di examples dey use sample names. Replace di workspace, di role and di path with di program wey you install.

### Assume role for 15 minutes {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Di role must dey inside di account of di workspace and e must allow di principal of di profile to assume am. Choose role wey get di minimum permissions for di task. Di [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) dey issue new session after approval. For dis command, di default na 15 minutes and di limit na 60. Permanent credential of di profile fit sign di request to STS, but dem no dey ever give am to di program. Dem no dey create role or change IAM policy.

### Reuse di time wey remain for profile session {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Without `--role-arn`, di profile must provide temporary credential wey get token, known expiry and between 30 seconds and 60 minutes of validity wey remain. If di SSO session go last longer, use role wey get shorter duration. Di command no dey open di browser, renew di login interactively or accept permanent credential as alternative.

## Wetin to check before you approve {#o-que-conferir-antes-de-aprovar}

1. Check di account, di profile, di region, di role or di session mode, di folder, di executable file, di SHA-256 and di arguments. No put secrets inside di arguments. Dem dey show for di review and dem fit remain inside di history of di terminal.
2. Type `EXECUTAR` and di local password of VaultCenter. Di review dey expire after five minutes and e dey valid once. Dem dey check di program again before e start. New run need another approval.
3. Check di exit code. Di event `awsSession` dey record di workspace, di region, di time and di result after di attempt, without di arguments or di values of di credentials.

Di client dey call [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) to confirm di account of di origin. If role dey, e dey also check di identity of di new session with di credentials wey dem issue. If account different, role no match, token no dey, permanent key dey, expiry no known or duration dey outside di interval, di action go stop.

Di program dey receive `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` and `AWS_DEFAULT_REGION` inside clean environment. Di query to EC2 metadata and di replacement of endpoint through configuration dey turned off. Dem no dey inject di source profile and other keys of di vault. Di launcher dey limit di wait to di time wey remain for di session and e dey try to end di task wen e reach dat limit. AWS dey enforce di real expiry.

**Di program and im descendants fit use or copy di credentials.** Run only code wey you trust. Di review of di executable file no dey check dependencies, scripts wey you pass as arguments or access wey di program itself make. Di SSM prefix of di workspace dey restrict di operations of VaultCenter, no be di permissions of di session for IAM. If di task end, e no dey cancel di session for AWS. Di credential fit still dey valid until e expire.

## Amazon Bedrock {#amazon-bedrock}

Program wey dey use AWS SDK with SigV4 authentication fit use di session for top, as long as di role allow di operation and di model. Client wey need `AWS_BEARER_TOKEN_BEDROCK` need another format. AWS dey offer [official generator of short tokens for Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) for Python, JavaScript and Java. Compatible consumer fit call di generator inside memory from di temporary session. Di token dey inherit di permissions of di principal and e dey expire at most with di source session. VaultCenter no dey convert di permanent Bedrock key and e no dey save di token wey e generate.
