---
title: AWS Parameter Store
---

# AWS Parameter Store

አካባቢያዊው ማከማቻ ብቻቸውን ለሚሠሩ በቂ ነው። ቁልፎችን ከቡድን ጋር ለማጋራት የAWS Systems Manager Parameter Store ቅድመ ቅጥያን ያገናኙ። VaultCenter በ`SecureString` ዓይነት ተዋረዳዊ መለኪያዎች ላይ ይሠራል፤ በአካባቢያዊው ማከማቻና በAWS መካከል እሴቶችን በጭራሽ አያስተላልፍም።

## በመተግበሪያው ማገናኘት {#conectar-pelo-app}

1. የAWS CLI v2 መገለጫን [ለፕሮጀክቱ ቅድመ ቅጥያ በተገደበ መዳረሻ](#exemplo-de-politica-de-leitura) ያዋቅሩ። የማከማቻ መራጩን ከፍተው መለያ ማገናኘትን ይምረጡ። መገለጫውንና ክልሉን ይምረጡ።
2. STS የለየውን መለያ ያመሳክሩ። ለማከማቻው ስም ይስጡና አቃፊ ያስገቡ፤ ለምሳሌ `/equipe/dev`። ለግል መለያና ለድርጅቱ መለያ የተለያዩ ማከማቻዎችን ይጠቀሙ።
3. በ**ቁልፎች** ውስጥ ያለ መለኪያ ይምረጡ ወይም `SecureString` ይፍጠሩ። በ**ፕሮጀክቶች** ውስጥ አቃፊውንና አካባቢውን ያስመዝግቡ። መንገዱን ፕሮግራሙ ከሚጠብቀው ስም ጋር ለማያያዝ **አገናኝ** ን ይጠቀሙ።
4. ከፋይል ለመሸጋገር **.env ፋይል ማስመጣት** ን ይክፈቱ። ስሞቹን፣ ድግግሞሾቹንና መድረሻዎቹን ይገምግሙ። ዋናው ፋይል ይቆያል፤ ማስመጣቱም የተለየ እሴት መተካት እምቢ ይላል።
5. የሚታመን ትዕዛዝ ይፍቀዱና ያስኬዱት። ሂደቱ ተለዋዋጮቹን በአካባቢው ውስጥ ይቀበላል፤ በሚቀጥለው ሩጫ ደግሞ የዘመኑትን ስሪቶች።

አንድ መለኪያ በአንድ ማከማቻ ውስጥ ከአንድ በላይ ፕሮጀክት ማገልገል ይችላል።

| ፕሮጀክት | የሚቀበለው ተለዋዋጭ | በSSM ውስጥ ያለው ምንጭ |
| --- | --- | --- |
| አርታዒ | `MODEL_KEY` | `/equipe/dev/shared/model` |
| ጠቋሚ | `API_KEY` | `/equipe/dev/shared/model` |

የድግግሞሽ ንጽጽር አማራጭ ሲሆን በማስታወሻ ውስጥ ይከናወናል። መደበኛው የቁልፎች ጥያቄ ሜታዳታ ብቻ ያመጣል። ታሪኩ የቀደመ ስሪትን እንደ አዲስ ስሪት መልሶ ለማግኘት ያስችላል። በSSM ውስጥ መቀየር በውጫዊው አቅራቢ ላይ ቁልፉን አያወጣም ወይም አይሰርዝም። በተርሚናል ተመሳሳይ እርምጃዎች በ[VaultCenter በተርሚናል](cli.md#conectar-uma-conta) ውስጥ አሉ።

## መለኪያዎቹን በኮንሶሉ ውስጥ ማግኘት {#encontrar-os-parametros-no-console}

Parameter Store የAWS Systems Manager (SSM) አካል ነው። በ[Systems Manager ኮንሶል](https://console.aws.amazon.com/systems-manager/parameters/) ውስጥ የማከማቻውን ተመሳሳይ መለያና ክልል ይምረጡና **Parameter Store** ን ይክፈቱ።

## መገለጫዎች {#perfis}

የተገደበ ፈቃድ ያለው የልማት ማንነት ይጠቀሙ። ለIAM Identity Center መገለጫውን በ`aws configure sso` ያዋቅሩና ክፍለ ጊዜውን በ`aws sso login --profile equipe-dev` ያድሱ። በኮንሶል የሚገቡ መገለጫዎች ከAWS CLI v2 ጭነት ጋር ሲስማሙ `aws login --profile equipe-dev` ይጠቀማሉ።

ዴስክቶፑ መገለጫዎችን ለመዘርዘርና መግቢያውን ለመክፈት በ`PATH` ውስጥ ያለውን AWS CLI ይጠቀማል። የRust SDK የተመረጠውን መገለጫ ይፈታል፤ መለያውንም በSTS ያረጋግጣል። በ`credential_process` ላይ የሚመሰረቱ መገለጫዎች አይደገፉም። የ`aws` ክፍልፋይ የንግድ ክልሎችን ይጠቀሙ። የSTS እና የSSM መድረሻዎች በመተግበሪያው ይወሰናሉ። ብጁ መድረሻዎችን ወይም የቻይና ክልሎችን አይጠቀሙ።

## የንባብ ፖሊሲ ምሳሌ {#exemplo-de-politica-de-leitura}

ምሳሌው ምናባዊ መለያ ይጠቀማል። ፈቃዶችን ከመመደብዎ በፊት ክልሉን፣ መለያውንና ቅድመ ቅጥያውን ያስተካክሉ። በሙከራ አካባቢ ይጀምሩ። በሌሎች ፖሊሲዎች አስቀድመው የተሰጡ ፈቃዶችን ያመሳክሩ።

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

[DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) እርምጃ `Resource: "*"` ይፈልጋል። ገጹ ውጤቶቹን ቢያጣራም ይህ ፈቃድ ከመተግበሪያው ውጭ በክልሉ ውስጥ ያሉ ሌሎች መለኪያዎችን ሜታዳታ ለመጠየቅ ያስችላል። ሚስጥሮችን በስሞች ወይም በመግለጫዎች ውስጥ አያስገቡ። ስሞቹ ራሳቸው መገለል ካለባቸው መለያዎቹን ይለዩ።

- ስሪቶችን ለመጠየቅና መልሶ ለማግኘት `ssm:GetParameterHistory` ን ወደ ሁለተኛው ብሎክ ይጨምሩ። ይህ ፈቃድ የአሁኑን ስሪትም ሊያጋልጥ ይችላል። እንደ ሚስጥሮች የንባብ መዳረሻ ይቁጠሩት።
- ለመፍጠር፣ ለማስመጣት፣ ለማዘመን ወይም መልሶ ለማግኘት `ssm:PutParameter` ን ወደ ሁለተኛው ብሎክ ይጨምሩ። የጽሑፍ ማረጋገጫው ንባብ ይፈልጋል። የትኛውም ሂደት የመሰረዝ ፈቃድ አይጠይቅም።
- ንጽጽሩና ማስኬዱ `GetParameter` ን በተናጠል ይጠቀማሉ። `GetParametersByPath` ን ወይም ወደ ሁሉም መንገዶች ሰፊ መዳረሻ መልቀቅ አያስፈልግም።
- በደንበኛ በሚተዳደር የKMS ቁልፍ ለተጠበቁ መለኪያዎች የዚያን ቁልፍ ፖሊሲም ያመሳክሩ። ፈቃዶቹን ለትክክለኛው ቁልፍ ብቻ ይገድቡ። ንባብ `kms:Decrypt` ይፈልጋል፤ የStandard ጽሑፍ `kms:Encrypt` ይጠቀማል፤ የAdvanced ደግሞ `kms:GenerateDataKey` ይጠቀማል። [የParameter Store ምስጠራ ሰነዶችን](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html) ይመልከቱ።
- አዳዲስ መለኪያዎች የStandard ደረጃን ይጠቀማሉ። በጽሑፎች ላይ የራስዎን ቁልፍ ለማስገደድ ቦታውን ሲያገናኙ የKMS ቁልፉን ሙሉ ARN ያስገቡ፤ ወይም `connect --kms-key-id ARN` ይጠቀሙ። ቁልፉ የተመረጠው መለያና ክልል መሆን አለበት። ARN ከሌለ የፍጥረት ነባሪው `alias/aws/ssm` ነው። ዝማኔዎች ያለውን ቁልፍና ደረጃ ይጠብቃሉ፤ መታወቂያው ከሚፈለገው ARN ቢለይ ውድቅ ይሆናሉ። አማራጩ ያሉ መለኪያዎችን አያሸጋግርም፤ ንባብንም በKMS አይገድብም። የንባብ ገደቡን በIAM እና በቁልፉ ፖሊሲ ይተግብሩ። የመተግበሪያው የጽሑፍ ገደብ 4096 ባይት ነው።

መተግበሪያው ተጠቃሚዎችን አይፈጥርም፣ የIAM ፖሊሲዎችን አይቀይርም፣ በመለያዎች መካከል መዳረሻ አይሰጥም፣ የKMS ቁልፎችንም አያዘጋጅም። መጻፍን ከማንቃትዎ በፊት [የParameter Store መዳረሻ መመሪያዎችን](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) ይከልሱ።
