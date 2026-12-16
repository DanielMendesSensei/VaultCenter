---
title: Ba session ya AWS ya mwa ntango
---

# Ba session ya AWS ya mwa ntango mpo na mosala ya local

`vaultcenter-session` epesaka ba identifiant ya mwa ntango na programɛ oyo mokonzi ya kofre aponi. Esalelaka profil, compte mpe région ya [espace ya AWS ekangani já](aws.md). Esalaka na terminal, na esaleli ya kosala na MCP te mpe na kosala fungola na kofre, na SSM to na fichier `.env` te.

## Ntango ya kosalela {#quando-usar}

Salelá mpo na mosala ya mokuse oyo ebimeli na yango ekoki kotalama na code ya kobima to na ntina oyo ezali kozelama na service. Programɛ esalaka na folda ya sikoyo, na entrée ya ebandeli te, sorti ya ebandeli te to sorti ya libunga te. VaultCenter elakisaka code ya kobima. Salelá yango te na ba service oyo esengeli kosala ntango nyonso to kofungola terminal ya boyokani.

Salá na `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Bandakisa esalelaka bankombo ya lokuta. Bongolá espace, mosala mpe nzela na programɛ oyo etiami.

### Kozwa mosala mpo na miniti 15 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Mosala esengeli kozala na compte ya espace mpe kondima ete principal ya profil azwa yango. Poná mosala na ndingisa ya moke mpo na mosala. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) ebimisaka session ya sika nsima ya ndimisi. Na commande oyo, ya ebandeli ezali miniti 15 mpe mokangami ezali 60. Elembo ya ntango nyonso ya profil ekoki kokoma masɛngi na STS, kasi epesami na programɛ ata mbala moko te. Kosala mosala to kobongola politique ya IAM ezali te.

### Salelá lisusu ntango oyo etikali ya session ya profil {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Soki `--role-arn` ezali te, profil esengeli kopesa elembo ya mwa ntango na token, ntango ya kosila eyebani mpe kati na bisekondi 30 mpe miniti 60 ya ntango etikali. Soki session ya SSO eumeli koleka, salelá mosala ya ntango moke. Commande efungolaka navigatɛr te, ebongisaka login na ndenge ya boyokani te mpe endimaka elembo ya ntango nyonso te lokola nzela mosusu.

## Oyo ositala liboso ya kondima {#o-que-conferir-antes-de-aprovar}

1. Talá compte, profil, région, mosala to ndenge ya session, folda, fichier ya kosala, SHA-256 mpe ba argument. Tiá bisekele na ba argument te. Emonanaka na botali mpe ekoki kotikala na lisolo ya terminal.
2. Komá `EXECUTAR` mpe mot de passe ya local ya VaultCenter. Botali esilaka na miniti mitano mpe ezali mpo na mbala moko. Programɛ etalami lisusu liboso ya kobanda. Kosala ya sika esɛngi ndingisa mosusu.
3. Talá code ya kobima. Likambo `awsSession` ekomaka espace, région, ngonga mpe ebimeli nsima ya komeka, na ba argument to ntalo ya ba identifiant te.

Client etuni [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) mpo na kotala compte ya ebandeli. Soki mosala ezali, etalaka mpe identité ya session ya sika na ba identifiant oyo ebimisami. Compte ekeseni, mosala oyo ekokani te, token oyo ezali te, fungola ya ntango nyonso, ntango ya kosila oyo eyebani te to ntango libanda ya bokangami ekangaka mosala.

Programɛ ezwaka `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` mpe `AWS_DEFAULT_REGION` na environnement ya pɛtɛ. Botuni ya metadonnées ya EC2 mpe bobongoli ya endpoint na bobongisi ekangami. Profil ya ebandeli mpe bafungola mosusu ya kofre etiamaka te. Mobandisi akangaka kozela na ntango oyo etikali ya session mpe ezali komeka kosilisa mosala ntango bokangami yango ekoki. Ntango ya kosila ya solo ekotisami na AWS.

**Programɛ mpe bana na yango bakoki kosalela to kokopa ba identifiant.** Salá kaka code ya motema. Botali ya fichier ya kosala etalaka ba dépendance te, bascripte oyo epesami lokola ba argument to kokɔta oyo programɛ moko esalaka. Préfixe ya SSM ya espace ekangaka misala ya VaultCenter, ndingisa ya session na IAM te. Kosilisa mosala elongolaka session na AWS te. Elembo ekoki kotikala malamu kino esili.

## Amazon Bedrock {#amazon-bedrock}

Programɛ oyo esalelaka SDK ya AWS na botali SigV4 ekoki kosalela session ya likolo, soki mosala endimi misala mpe modèle. Client oyo esɛngi `AWS_BEARER_TOKEN_BEDROCK` esɛngi ndenge mosusu. AWS epesi [mosali ya ofisiɛlɛ ya ba token ya mokuse mpo na Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) mpo na Python, JavaScript mpe Java. Mosaleli oyo ekokani akoki kobenga mosali yango na mémoire uta na session ya mwa ntango. Token ezwaka ndingisa ya principal mpe esilaka mingi mingi na session ya ebandeli. VaultCenter ebongolaka fungola ya Bedrock ya ntango nyonso te mpe ekomaka token oyo esalemi te.
