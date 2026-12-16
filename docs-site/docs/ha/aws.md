---
title: AWS Parameter Store
---

# AWS Parameter Store

Ma'ajiyar gida ta isa ga wanda yake aiki shi kaɗai. Don raba maɓallai da ƙungiya, haɗa prefix na AWS Systems Manager Parameter Store. VaultCenter yana aiki da sigogi masu matakai na nau'in `SecureString` kuma ba ya taɓa canja ƙimomi tsakanin ma'ajiyar gida da AWS.

## Haɗawa ta manhaja {#conectar-pelo-app}

1. Saita bayanin martaba na AWS CLI v2 da [damar da aka iyakance ga prefix ɗin aikin](#exemplo-de-politica-de-leitura). Buɗe mai zaɓen ma'ajiya ka zaɓi haɗa asusu. Zaɓi bayanin martaba da yankin.
2. Duba asusun da STS ya gano. Ba wa ma'ajiya suna ka ba da babban fayil, misali `/equipe/dev`. Yi amfani da ma'ajiya daban-daban don asusun kai da na ƙungiya.
3. A cikin **Maɓallai**, zaɓi sigar da ke akwai ko ƙirƙiri `SecureString`. A cikin **Ayyuka**, yi rajistar babban fayil da muhalli. Yi amfani da **Haɗin** don haɗa hanyar da sunan da shirin yake tsammani.
4. Don ƙaura daga fayil, buɗe **Shigo da fayil .env**. Duba sunaye, masu maimaituwa da makoma. Fayil ɗin asali yana nan lafiya, shigowar kuma tana ƙin maye gurbin wata ƙima daban.
5. Ba da izini ga umarni mai amana ka gudanar da shi. Tsarin yana karɓar masu canji a muhallinsa kuma, a gudanarwa ta gaba, sigogin da aka sabunta.

Sigar guda ɗaya za ta iya yi wa aiki fiye da ɗaya hidima a ma'ajiya ɗaya.

| Aiki | Mai canji da ake karɓa | Asali a SSM |
| --- | --- | --- |
| Edita | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Mai ƙididdiga | `API_KEY` | `/equipe/dev/shared/model` |

Kwatanta masu maimaituwa na zaɓi ne kuma yana faruwa a ƙwaƙwalwa. Binciken maɓallai na yau da kullun yana dawo da bayanan siffa kaɗai. Tarihi yana ba da damar dawo da sigar da ta gabata a matsayin sabuwar sigar. Canji a SSM ba ya bayar ko soke maɓalli a mai samarwa na waje. Matakai iri ɗaya a tasha suna a [VaultCenter a tasha](cli.md#conectar-uma-conta).

## Nemo sigogi a console {#encontrar-os-parametros-no-console}

Parameter Store wani ɓangare ne na AWS Systems Manager (SSM). A [console na Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), zaɓi asusu da yanki ɗaya da na ma'ajiya ka buɗe **Parameter Store**.

## Bayanan martaba {#perfis}

Yi amfani da asalin ci gaba mai izini iyakantacce. Don IAM Identity Center, saita bayanin martaba da `aws configure sso` ka sabunta zaman da `aws sso login --profile equipe-dev`. Bayanan martaba na shiga ta console suna amfani da `aws login --profile equipe-dev` idan sun dace da shigarwar AWS CLI v2.

Tebur yana amfani da AWS CLI da ke cikin `PATH` don lissafa bayanan martaba da buɗe shiga. SDK ɗin Rust yana warware bayanin martaba da aka zaɓa kuma yana tabbatar da asusu ta STS. Ba a goyon bayan bayanan martaba masu dogaro da `credential_process`. Yi amfani da yankunan kasuwanci na partition `aws`. Manhajar ce ke ƙayyade endpoints na STS da SSM. Kada ka yi amfani da endpoints na musamman ko yankunan China.

## Misalin manufar karantawa {#exemplo-de-politica-de-leitura}

Misalin yana amfani da asusun ƙirƙira. Daidaita yanki, asusu da prefix kafin ka sanya izini. Fara a muhallin gwaji. Duba izinin da wasu manufofi suka riga suka bayar.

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

Aikin [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) yana buƙatar `Resource: "*"`. Ko da allon yana tace sakamako, wannan izini yana ba da damar duba bayanan siffa na wasu sigogi na yankin a wajen manhajar. Kada ka sanya sirri a sunaye ko bayani. Idan sunayen da kansu suna buƙatar keɓewa, raba asusu.

- Don bincika da dawo da sigogi, ƙara `ssm:GetParameterHistory` a toshe na biyu. Wannan izini zai iya bayyana sigar yanzu ma. Ɗauke shi a matsayin damar karanta sirri.
- Don ƙirƙira, shigowa, sabuntawa ko dawowa, ƙara `ssm:PutParameter` a toshe na biyu. Tabbatar da rubutu yana buƙatar karantawa. Babu tsari da yake buƙatar izinin gogewa.
- Kwatantawa da gudanarwa suna amfani da `GetParameter` ɗaya-ɗaya. Ba lallai ba ne a ba da `GetParametersByPath`, ko faɗin dama ga dukan hanyoyi.
- Don sigogi da aka kare da maɓallin KMS da abokin ciniki ke sarrafawa, duba manufar wannan maɓalli ma. Iyakance izini ga maɓallin da ya dace. Karantawa yana buƙatar `kms:Decrypt`, rubutun Standard yana amfani da `kms:Encrypt`, na ci gaba kuma yana amfani da `kms:GenerateDataKey`. Duba [takardun ɓoyewa na Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Sabbin sigogi suna amfani da matakin Standard. Don buƙatar maɓalli naka a rubuce-rubuce, ba da cikakken ARN na maɓallin KMS lokacin haɗa sarari, ko yi amfani da `connect --kms-key-id ARN`. Dole maɓallin ya kasance na yankin da asusun da aka zaɓa. Idan babu ARN, na asali a ƙirƙira shi ne `alias/aws/ssm`. Sabuntawa suna kiyaye maɓalli da matakin da ke akwai kuma ana ƙin su idan mai ganowa ya bambanta da ARN da ake buƙata. Zaɓin ba ya ƙaura sigogin da ke akwai kuma ba ya taƙaita karantawa ta KMS. Aiwatar da taƙaita karantawa ta IAM da manufar maɓalli. Iyakar rubutu ta manhajar ita ce bytes 4096.

Manhajar ba ta ƙirƙirar masu amfani, ba ta canza manufofin IAM, ba ta ba da dama tsakanin asusu kuma ba ta samar da maɓallan KMS. Duba [jagorar samun damar Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) kafin ka kunna rubutu.
