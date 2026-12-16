---
title: AWS Parameter Store
---

# AWS Parameter Store

Esika ya kobomba bafungola eleki mpo na moto oyo asalaka ye moko. Mpo na kokabola bafungola na etuluku, kangisá préfixe ya AWS Systems Manager Parameter Store. VaultCenter esalaka na ba paramètre ya ndenge ya `SecureString` ya milongo mpe etindaka ntalo na katikati ya esika ya kobomba bafungola mpe AWS te ata mbala moko.

## Kokangisa na app {#conectar-pelo-app}

1. Bongisá profil ya AWS CLI v2 na [nzela ekangami na préfixe ya mosala](#exemplo-de-politica-de-leitura). Fungolá sélécteur ya bakofre mpe poná kokangisa compte. Poná profil mpe région.
2. Talá compte oyo STS eyebi. Pesá kofre nkombo mpe tiá folda, na ndakisa `/equipe/dev`. Salelá bakofre ekeseni mpo na compte ya moto moko mpe ya organisation.
3. Na **Bafungola**, poná paramètre oyo ezali já to salá `SecureString`. Na **Misala**, komisá folda mpe mabele ya mosala. Salelá **Liyanganisi** mpo na kokangisa nzela na nkombo oyo programɛ ezali kozela.
4. Mpo na kolongwa na fichier, fungolá **Kotinda dossier .env**. Talá bankombo, oyo ezali mbala mibale mpe bisika ya kokende. Fichier ya ebandeli etikali, mpe kotinda ekoboya kobongola ntalo ekeseni.
5. Ndimá commande ya motema mpe sálá yango. Processus ezwaka ba variable na environnement mpe, na kosala oyo ekoya, bakopi ya sika.

Paramètre moko ekoki kosalela misala ebele na kofre moko.

| Mosala | Variable oyo ezwami | Ebandeli na SSM |
| --- | --- | --- |
| Éditɛr | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexɛr | `API_KEY` | `/equipe/dev/shared/model` |

Kokokanisa ya bambala mibale ezali na soki olingi mpe esalemaka na mémoire. Botuni ya bafungola ya mbala nyonso ezwaka kaka metadonnées. Lisolo epesaka nzela ya kozongisa kopi ya kala lokola kopi ya sika. Kobongola na SSM ebimisaka to elongolaka fungola na mopesi ya libanda te. Matambi moko na terminal ezali na [VaultCenter na terminal](cli.md#conectar-uma-conta).

## Zwá ba paramètre na console {#encontrar-os-parametros-no-console}

Parameter Store ezali eteni ya AWS Systems Manager (SSM). Na [console ya Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), poná compte moko mpe région moko na kofre mpe fungolá **Parameter Store**.

## Ba profil {#perfis}

Salelá identité ya développement na ndingisa moke. Mpo na IAM Identity Center, bongisá profil na `aws configure sso` mpe bongisá session na `aws sso login --profile equipe-dev`. Ba profil ya login na console esalelaka `aws login --profile equipe-dev` soki ebongi na installation ya AWS CLI v2.

Desktop esalelaka AWS CLI ya `PATH` mpo na kotánga ba profil mpe kofungola login. SDK Rust ezwaka profil oyo eponami mpe etalaka compte na STS. Ba profil oyo etalelaka `credential_process` endimami te. Salelá ba région ya mombongo ya partition `aws`. Ba endpoint ya STS mpe SSM etiami na application. Salelá ba endpoint ya moko to ba région ya Chine te.

## Ndakisa ya politique ya kotanga {#exemplo-de-politica-de-leitura}

Ndakisa esalelaka compte ya lokuta. Bongolá région, compte mpe préfixe liboso ya kopesa ndingisa. Banda na mabele ya botali. Talá ndingisa oyo politique mosusu epesi já.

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

Action [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) esɛngi `Resource: "*"`. Ata ecran esaleli ebimeli, ndingisa oyo epesi nzela ya kotala metadonnées ya ba paramètre mosusu ya région libanda ya application. Tiá bisekele na bankombo to bolimbisi te. Soki bankombo yango moko esengeli na bokabwani, kabolá ba compte.

- Mpo na kotala mpe kozongisa bakopi, bakisá `ssm:GetParameterHistory` na eteni ya mibale. Ndingisa oyo ekoki mpe kolakisa kopi ya sikoyo. Tálá yango lokola nzela ya kotanga bisekele.
- Mpo na kosala, kotinda, kobongisa to kozongisa, bakisá `ssm:PutParameter` na eteni ya mibale. Botali ya kokoma esɛngi kotanga. Mosala moko te esɛngi ndingisa ya kolongola.
- Kokokanisa mpe kosala esalelaka `GetParameter` moko na moko. Esengeli te kopesa `GetParametersByPath`, to nzela ya monene na banzela nyonso.
- Mpo na ba paramètre oyo ebatelami na fungola ya KMS oyo mosaleli akambi, talá mpe politique ya fungola yango. Kangá ndingisa na fungola ya malamu. Kotanga esɛngi `kms:Decrypt`, kokoma ya Standard esalelaka `kms:Encrypt` mpe ya avancé esalelaka `kms:GenerateDataKey`. Tálá [bolimbisi ya kobomba mabombi ya Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Ba paramètre ya sika esalelaka niveau Standard. Mpo na kosɛnga fungola ya yo moko na kokoma, pesá ARN mobimba ya fungola ya KMS ntango okangisi espace, to salelá `connect --kms-key-id ARN`. Fungola esengeli kozala ya région mpe compte oyo eponami. Soki ARN ezali te, ya ebandeli ntango ya kosala ezali `alias/aws/ssm`. Kobongisa ebatelaka fungola mpe niveau oyo ezali já mpe eboyami soki identifiant ekeseni na ARN oyo esɛngami. Option ekomisaka ba paramètre oyo ezali já na esika mosusu te mpe ekangaka kotanga na KMS te. Kangá kotanga na IAM mpe politique ya fungola. Mokangami ya kokoma ya application ezali bytes 4096.

Application esalaka bamosaleli te, ebongolaka ba politique IAM te, epesaka nzela kati na ba compte te mpe etiaka bafungola ya KMS te. Tálá [toli ya kokɔta na Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) liboso ya kopesa nzela ya kokoma.
