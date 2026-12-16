---
title: AWS Parameter Store
---

# AWS Parameter Store

Hazina ya ndani inatosha kwa anayefanya kazi peke yake. Ili kushiriki funguo na timu, unganisha kiambishi cha AWS Systems Manager Parameter Store. VaultCenter hufanya kazi na vigezo vya kihierarkia vya aina ya `SecureString` na haihamishi thamani kamwe kati ya hazina ya ndani na AWS.

## Kuunganisha kupitia programu {#conectar-pelo-app}

1. Sanidi wasifu wa AWS CLI v2 wenye [ufikiaji uliopunguzwa kwa kiambishi cha mradi](#exemplo-de-politica-de-leitura). Fungua kichaguzi cha hazina na uchague kuunganisha akaunti. Chagua wasifu na eneo.
2. Kagua akaunti iliyotambuliwa na STS. Ipe hazina jina na uweke folda, kwa mfano `/equipe/dev`. Tumia hazina tofauti kwa akaunti binafsi na ya shirika.
3. Kwenye **Funguo**, chagua kigezo kilichopo au uunde `SecureString`. Kwenye **Miradi**, sajili folda na mazingira. Tumia **Unganisha** kuhusisha njia na jina analotarajia programu.
4. Ili kuhama kutoka kwenye faili, fungua **Ingiza faili ya .env**. Kagua majina, nakala mbili na mahali pa kwenda. Faili ya asili inahifadhiwa, na uingizaji unakataa kuchukua nafasi ya thamani tofauti.
5. Idhinisha amri unayoiamini na uiendeshe. Mchakato hupokea vigeu kwenye mazingira yake na, katika utekelezaji unaofuata, matoleo yaliyosasishwa.

Kigezo kimoja kinaweza kuhudumia miradi zaidi ya mmoja kwenye hazina ileile.

| Mradi | Kigeu kinachopokelewa | Chanzo kwenye SSM |
| --- | --- | --- |
| Kihariri | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Kiorodheshaji | `API_KEY` | `/equipe/dev/shared/model` |

Ulinganisho wa nakala mbili ni wa hiari na hufanyika kwenye kumbukumbu. Uchunguzi wa kawaida wa funguo hupata metadata tu. Historia hukuwezesha kurejesha toleo la awali kama toleo jipya. Kubadilisha kwenye SSM hakutoi wala hakubatilishi ufunguo kwa mtoa huduma wa nje. Hatua zilezile kwenye terminali ziko kwenye [VaultCenter kwenye terminali](cli.md#conectar-uma-conta).

## Kupata vigezo kwenye konsoli {#encontrar-os-parametros-no-console}

Parameter Store ni sehemu ya AWS Systems Manager (SSM). Kwenye [konsoli ya Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), chagua akaunti ileile na eneo lilelile la hazina na ufungue **Parameter Store**.

## Wasifu {#perfis}

Tumia utambulisho wa uundaji wenye ruhusa chache. Kwa IAM Identity Center, sanidi wasifu kwa `aws configure sso` na usasishe kipindi kwa `aws sso login --profile equipe-dev`. Wasifu wa kuingia kupitia konsoli hutumia `aws login --profile equipe-dev` pale unapooana na usakinishaji wa AWS CLI v2.

Desktop hutumia AWS CLI iliyo kwenye `PATH` kuorodhesha wasifu na kufungua kuingia. SDK ya Rust hutatua wasifu uliochaguliwa na kukagua akaunti kupitia STS. Wasifu unaotegemea `credential_process` hautumiki. Tumia maeneo ya kibiashara ya kizigeu `aws`. Programu ndiyo inayoamua endpoints za STS na SSM. Usitumie endpoints maalum wala maeneo ya China.

## Mfano wa sera ya kusoma {#exemplo-de-politica-de-leitura}

Mfano unatumia akaunti ya kubuni. Rekebisha eneo, akaunti na kiambishi kabla ya kutoa ruhusa. Anza kwenye mazingira ya majaribio. Kagua ruhusa ambazo tayari zimetolewa na sera nyingine.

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

Kitendo cha [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) kinahitaji `Resource: "*"`. Hata kama skrini inachuja matokeo, ruhusa hii inaruhusu kuuliza metadata za vigezo vingine vya eneo nje ya programu. Usiweke siri kwenye majina au maelezo. Ikiwa majina yenyewe yanahitaji kutengwa, tenganisha akaunti.

- Ili kuuliza na kurejesha matoleo, ongeza `ssm:GetParameterHistory` kwenye kizuizi cha pili. Ruhusa hii inaweza pia kufichua toleo la sasa. Ichukulie kama ufikiaji wa kusoma siri.
- Ili kuunda, kuingiza, kusasisha au kurejesha, ongeza `ssm:PutParameter` kwenye kizuizi cha pili. Ukaguzi wa uandishi unahitaji kusoma. Hakuna mtiririko unaohitaji ruhusa ya kufuta.
- Ulinganisho na utekelezaji hutumia `GetParameter` mmoja mmoja. Si lazima kuruhusu `GetParametersByPath`, wala ufikiaji mpana wa njia zote.
- Kwa vigezo vilivyolindwa kwa ufunguo wa KMS unaosimamiwa na mteja, kagua pia sera ya ufunguo huo. Punguza ruhusa kwa ufunguo sahihi. Kusoma kunahitaji `kms:Decrypt`, uandishi wa Standard hutumia `kms:Encrypt` na wa hali ya juu hutumia `kms:GenerateDataKey`. Rejea [nyaraka za usimbaji za Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Vigezo vipya hutumia daraja la Standard. Ili kuhitaji ufunguo wako kwenye uandishi, weka ARN kamili ya ufunguo wa KMS unapounganisha nafasi, au tumia `connect --kms-key-id ARN`. Ufunguo lazima uwe wa eneo na akaunti zilizochaguliwa. ARN ikikosekana, chaguo-msingi la uundaji ni `alias/aws/ssm`. Masasisho huhifadhi ufunguo na daraja lililopo na hukataliwa kitambulisho kikitofautiana na ARN inayohitajika. Chaguo hili halihamishi vigezo vilivyopo wala halizuii kusoma kupitia KMS. Weka kizuizi cha kusoma kupitia IAM na sera ya ufunguo. Kikomo cha uandishi cha programu ni baiti 4096.

Programu haiundi watumiaji, haibadilishi sera za IAM, haitoi ufikiaji kati ya akaunti wala haitoi funguo za KMS. Kagua [mwongozo wa ufikiaji wa Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) kabla ya kuwezesha uandishi.
