---
title: AWS Parameter Store
---

# AWS Parameter Store

Sapat na ang lokal na vault para sa nagtatrabahong mag-isa. Para magbahagi ng mga key sa isang team, ikonekta ang isang prefix ng AWS Systems Manager Parameter Store. Gumagana ang VaultCenter sa mga hierarchical na parameter na uri ng `SecureString` at hindi kailanman naglilipat ng mga halaga sa pagitan ng lokal na vault at ng AWS.

## Kumonekta mula sa app {#conectar-pelo-app}

1. Mag-configure ng profile ng AWS CLI v2 na may [access na limitado sa prefix ng proyekto](#exemplo-de-politica-de-leitura). Buksan ang tagapili ng vault at piliing magkonekta ng account. Piliin ang profile at ang region.
2. Suriin ang account na natukoy ng STS. Bigyan ng pangalan ang vault at maglagay ng folder, halimbawa `/equipe/dev`. Gumamit ng magkakaibang vault para sa personal na account at sa account ng organisasyon.
3. Sa **Mga key**, pumili ng umiiral na parameter o gumawa ng `SecureString`. Sa **Mga proyekto**, irehistro ang folder at ang kapaligiran. Gamitin ang **Mag-link** para iugnay ang path sa pangalang inaasahan ng programa.
4. Para lumipat mula sa isang file, buksan ang **Mag-import ng .env file**. Suriin ang mga pangalan, ang mga duplicate at ang mga destinasyon. Pinapanatili ang orihinal na file, at tumatanggi ang pag-import na palitan ang ibang halaga.
5. Pahintulutan ang isang mapagkakatiwalaang command at patakbuhin ito. Tumatanggap ang process ng mga variable sa environment at, sa susunod na takbo, ng mga na-update na bersyon.

Maaaring maglingkod sa higit sa isang proyekto sa parehong vault ang isang parameter.

| Proyekto | Natatanggap na variable | Pinagmulan sa SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexer | `API_KEY` | `/equipe/dev/shared/model` |

Opsyonal ang paghahambing ng mga duplicate at nangyayari ito sa memorya. Metadata lang ang kinukuha ng karaniwang query ng mga key. Pinapayagan ng talaan na ibalik ang naunang bersyon bilang bagong bersyon. Hindi nag-iisyu o nagbabawi ng key sa panlabas na provider ang pagpapalit sa SSM. Nasa [VaultCenter sa terminal](cli.md#conectar-uma-conta) ang parehong mga hakbang sa pamamagitan ng terminal.

## Hanapin ang mga parameter sa console {#encontrar-os-parametros-no-console}

Bahagi ng AWS Systems Manager (SSM) ang Parameter Store. Sa [console ng Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), piliin ang parehong account at parehong region ng vault at buksan ang **Parameter Store**.

## Mga profile {#perfis}

Gumamit ng pagkakakilanlang pang-development na may limitadong pahintulot. Para sa IAM Identity Center, i-configure ang profile gamit ang `aws configure sso` at i-renew ang session gamit ang `aws sso login --profile equipe-dev`. Gumagamit ng `aws login --profile equipe-dev` ang mga profile ng login sa console kapag compatible sa installation ng AWS CLI v2.

Ginagamit ng desktop ang AWS CLI sa `PATH` para maglista ng mga profile at magbukas ng login. Nireresolba ng Rust SDK ang napiling profile at sinusuri ang account sa pamamagitan ng STS. Hindi sinusuportahan ang mga profile na umaasa sa `credential_process`. Gumamit ng mga komersyal na region ng partition na `aws`. Itinatakda ng application ang mga endpoint ng STS at SSM. Huwag gumamit ng mga custom na endpoint o ng mga region ng China.

## Halimbawa ng patakaran sa pagbasa {#exemplo-de-politica-de-leitura}

Gumagamit ang halimbawa ng kathang-isip na account. Ayusin ang region, account at prefix bago magtalaga ng mga pahintulot. Magsimula sa test environment. Suriin ang mga pahintulot na ibinigay na ng ibang patakaran.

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

Nangangailangan ng `Resource: "*"` ang aksyong [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html). Kahit sinasala ng screen ang mga resulta, pinapayagan ng pahintulot na ito na i-query ang metadata ng ibang parameter sa region sa labas ng application. Huwag maglagay ng mga secret sa mga pangalan o paglalarawan. Kung kailangang ihiwalay ang mismong mga pangalan, paghiwalayin ang mga account.

- Para mag-query at magbalik ng mga bersyon, idagdag ang `ssm:GetParameterHistory` sa ikalawang block. Maaari ring ilantad ng pahintulot na ito ang kasalukuyang bersyon. Ituring itong access sa pagbasa ng mga secret.
- Para gumawa, mag-import, mag-update o magbalik, idagdag ang `ssm:PutParameter` sa ikalawang block. Nangangailangan ng pagbasa ang pagsusuri ng pagsulat. Walang daloy na nangangailangan ng pahintulot sa pagbura.
- Gumagamit ang paghahambing at ang pagpapatakbo ng `GetParameter` nang isa-isa. Hindi kailangang payagan ang `GetParametersByPath`, o ang malawak na access sa lahat ng path.
- Para sa mga parameter na protektado ng KMS key na pinamamahalaan ng customer, suriin din ang patakaran ng key na iyon. Limitahan ang mga pahintulot sa tamang key. Nangangailangan ng `kms:Decrypt` ang pagbasa, gumagamit ng `kms:Encrypt` ang Standard na pagsulat at ng `kms:GenerateDataKey` ang advanced. Tingnan ang [dokumentasyon ng encryption ng Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Gumagamit ng Standard tier ang mga bagong parameter. Para atasan ang sariling key sa mga pagsulat, ilagay ang buong ARN ng KMS key sa pagkonekta ng workspace, o gamitin ang `connect --kms-key-id ARN`. Dapat nasa napiling region at account ang key. Kung walang ARN, `alias/aws/ssm` ang default sa paglikha. Pinapanatili ng mga update ang umiiral na key at tier at tinatanggihan kung iba ang identifier sa kinakailangang ARN. Hindi inililipat ng opsyon ang mga umiiral na parameter at hindi nito nililimitahan ang mga pagbasa sa pamamagitan ng KMS. Ipatupad ang paghihigpit sa pagbasa sa pamamagitan ng IAM at ng patakaran ng key. 4096 byte ang limitasyon ng application sa pagsulat.

Hindi gumagawa ang application ng mga user, hindi nagbabago ng mga patakaran ng IAM, hindi nagbibigay ng access sa pagitan ng mga account at hindi nagpo-provision ng mga KMS key. Suriin ang [mga gabay sa access ng Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) bago i-enable ang pagsulat.
