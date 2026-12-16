---
title: Mga pansamantalang AWS session
---

# Mga pansamantalang AWS session para sa lokal na gawain

Nagbibigay ang `vaultcenter-session` ng mga pansamantalang credential sa programang pinili ng may-ari ng vault. Gumagamit ito ng profile, account at region ng isang [AWS workspace na nakakonekta na](aws.md). Gumagana ito sa terminal, walang execution tool sa MCP at walang paggawa ng key sa vault, sa SSM o sa isang `.env` file.

## Kailan gagamitin {#quando-usar}

Gamitin para sa maikling gawain na ang resulta ay mapapatunayan sa exit code o sa inaasahang epekto sa serbisyo. Tumatakbo ang programa sa kasalukuyang folder, walang standard input, standard output o standard error. Iniuulat ng VaultCenter ang exit code. Huwag gamitin sa mga serbisyong kailangang tumakbo nang tuloy-tuloy o magbukas ng interactive na terminal.

Mag-compile gamit ang `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Gumagamit ng mga kathang-isip na pangalan ang mga halimbawa. Palitan ang workspace, ang role at ang path ng naka-install na programa.

### Mag-assume ng role sa loob ng 15 minuto {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Dapat umiiral ang role sa account ng workspace at payagan ang principal ng profile na i-assume ito. Pumili ng role na may pinakamababang pahintulot para sa gawain. Nag-iisyu ang [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) ng bagong session pagkatapos ng pag-apruba. Sa command na ito, 15 minuto ang default at 60 ang limitasyon. Maaaring lumagda ng kahilingan sa STS ang permanenteng credential ng profile, pero hindi ito kailanman ibinibigay sa programa. Walang paggawa ng role o pagbabago ng patakaran ng IAM.

### Gamitin muli ang natitirang oras ng session ng profile {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Kapag walang `--role-arn`, dapat magbigay ang profile ng pansamantalang credential na may token, kilalang pag-expire at natitirang bisa na 30 segundo hanggang 60 minuto. Kung mas matagal ang SSO session, gumamit ng role na mas maikli ang tagal. Hindi nagbubukas ng browser ang command, hindi nagre-renew ng login nang interactive at hindi tumatanggap ng permanenteng credential bilang alternatibo.

## Ano ang susuriin bago mag-apruba {#o-que-conferir-antes-de-aprovar}

1. Suriin ang account, ang profile, ang region, ang role o ang mode ng session, ang folder, ang executable, ang SHA-256 at ang mga argumento. Huwag maglagay ng mga secret sa mga argumento. Lumalabas ang mga ito sa pagsusuri at maaaring maitago sa kasaysayan ng terminal.
2. I-type ang `EXECUTAR` at ang lokal na password ng VaultCenter. Nag-e-expire sa limang minuto ang pagsusuri at minsan lang may bisa. Sinusuri muli ang programa bago magsimula. Nangangailangan ng ibang pahintulot ang bagong takbo.
3. Suriin ang exit code. Itinatala ng event na `awsSession` ang workspace, ang region, ang oras at ang resulta pagkatapos ng pagsubok, walang mga argumento o halaga ng credential.

Kino-query ng client ang [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) para kumpirmahin ang account ng pinagmulan. Kapag may role, sinusuri rin nito ang pagkakakilanlan ng bagong session gamit ang mga naisyung credential. Ang ibang account, hindi tugmang role, kawalan ng token, permanenteng key, hindi kilalang pag-expire o tagal na wala sa saklaw ay nagpapahinto sa operasyon.

Tumatanggap ang programa ng `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` at `AWS_DEFAULT_REGION` sa malinis na environment. Naka-disable ang query sa EC2 metadata at ang mga pagpapalit ng endpoint sa pamamagitan ng configuration. Hindi ini-inject ang source profile at ang iba pang key ng vault. Nililimitahan ng launcher ang paghihintay sa natitirang palugit ng session at sinusubukang tapusin ang gawain pagdating sa limitasyong iyon. Ang AWS ang nagpapatupad ng aktuwal na pag-expire.

**Maaaring gamitin o kopyahin ng programa at ng mga descendant nito ang mga credential.** Magpatakbo lang ng mapagkakatiwalaang code. Hindi sinusuri ng pagsusuri sa executable ang mga dependency, ang mga script na ipinasa bilang argumento o ang mga access na ginawa ng mismong programa. Nililimitahan ng SSM prefix ng workspace ang mga operasyon ng VaultCenter, hindi ang mga pahintulot ng session sa IAM. Hindi binabawi ng pagtatapos ng gawain ang session sa AWS. Maaaring manatiling may bisa ang credential hanggang mag-expire.

## Amazon Bedrock {#amazon-bedrock}

Maaaring gamitin ng programang gumagamit ng AWS SDK na may SigV4 authentication ang session sa itaas, basta pinapayagan ng role ang operasyon at ang modelo. Ibang format ang kailangan ng client na humihingi ng `AWS_BEARER_TOKEN_BEDROCK`. Nag-aalok ang AWS ng [opisyal na generator ng mga maikling token para sa Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) para sa Python, JavaScript at Java. Maaaring tawagin ng compatible na gumagamit ang generator sa memorya mula sa pansamantalang session. Namamana ng token ang mga pahintulot ng principal at nag-e-expire nang hindi lalampas sa source session. Hindi kino-convert ng VaultCenter ang permanenteng key ng Bedrock at hindi nito isinusulat ang nagawang token.
