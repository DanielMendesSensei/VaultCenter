---
title: AWS ယာယီ session များ
---

# စက်တွင်းလုပ်ငန်းတစ်ခုအတွက် AWS ယာယီ session များ

`vaultcenter-session` သည် လုံခြုံသေတ္တာပိုင်ရှင် ရွေးထားသော ပရိုဂရမ်တစ်ခုထံ ယာယီအထောက်အထားများ ပေးအပ်သည်။ ၎င်းသည် [ချိတ်ဆက်ပြီးသား AWS workspace](aws.md) ၏ profile၊ အကောင့်နှင့် region ကို သုံးသည်။ တာမီနယ်မှ အလုပ်လုပ်ပြီး MCP ထဲတွင် run ရန် ကိရိယာမပါ၊ လုံခြုံသေတ္တာ၊ SSM သို့မဟုတ် `.env` ဖိုင်ထဲတွင် သော့ မဖန်တီးပါ။

## ဘယ်အချိန်သုံးမလဲ {#quando-usar}

exit code သို့မဟုတ် ဝန်ဆောင်မှုတွင် မျှော်လင့်ထားသော အကျိုးသက်ရောက်မှုဖြင့် ရလဒ်ကို စစ်နိုင်သော တိုတောင်းသည့်လုပ်ငန်းအတွက် သုံးပါ။ ပရိုဂရမ်သည် လက်ရှိဖိုလ်ဒါထဲတွင် standard input၊ standard output နှင့် error output မပါဘဲ run သည်။ VaultCenter က exit code ကို ပြောသည်။ အဆက်မပြတ် အလုပ်လုပ်ရမည့် ဝန်ဆောင်မှုများ သို့မဟုတ် အပြန်အလှန်ဆက်သွယ်သော တာမီနယ်ဖွင့်ရမည့်အရာများနှင့် မသုံးပါနှင့်။

`cargo build --release --locked -p vaultcenter --bin vaultcenter-session` ဖြင့် compile လုပ်ပါ။ ဥပမာများတွင် စိတ်ကူးယဉ်အမည်များ သုံးထားသည်။ workspace၊ function နှင့် လမ်းကြောင်းကို ထည့်သွင်းထားသော ပရိုဂရမ်ဖြင့် အစားထိုးပါ။

### Function တစ်ခုကို 15 မိနစ် assume လုပ်ခြင်း {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

function သည် workspace ၏ အကောင့်ထဲတွင် ရှိရမည်ဖြစ်ပြီး profile ၏ principal အား ၎င်းကို assume လုပ်ခွင့်ပြုရမည်။ လုပ်ငန်း၏ အနည်းဆုံးခွင့်ပြုချက်များပါသော function ကို ရွေးပါ။ [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) သည် ခွင့်ပြုပြီးနောက် session အသစ်တစ်ခု ထုတ်ပေးသည်။ ဤ command တွင် မူလတန်ဖိုးမှာ 15 မိနစ်ဖြစ်ပြီး ကန့်သတ်ချက်မှာ 60 ဖြစ်သည်။ profile ၏ အမြဲတမ်း အထောက်အထားက STS သို့ တောင်းဆိုမှုကို လက်မှတ်ထိုးနိုင်သော်လည်း ပရိုဂရမ်ထံ ဘယ်တော့မှ မပေးပါ။ function ဖန်တီးခြင်း သို့မဟုတ် IAM မူဝါဒ ပြောင်းခြင်း မရှိပါ။

### Profile session ၏ ကျန်ရှိသောအချိန်ကို ပြန်သုံးခြင်း {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

`--role-arn` မပါလျှင် profile က token၊ သိရှိသော သက်တမ်းကုန်ချိန်နှင့် ကျန်ရှိသော သက်တမ်း 30 စက္ကန့်မှ 60 မိနစ်အကြား ရှိသော ယာယီအထောက်အထားတစ်ခု ပေးရမည်။ SSO session က ပိုကြာလျှင် ပိုတိုသောကာလ၏ function တစ်ခုကို သုံးပါ။ command သည် browser ကို မဖွင့်ပါ၊ login ကို အပြန်အလှန်ဆက်သွယ်၍ မသက်တမ်းတိုးပါ၊ အမြဲတမ်းအထောက်အထားကို အစားထိုးအဖြစ် မလက်ခံပါ။

## ခွင့်မပြုမီ စစ်ရန် {#o-que-conferir-antes-de-aprovar}

1. အကောင့်၊ profile၊ region၊ function သို့မဟုတ် session မုဒ်၊ ဖိုလ်ဒါ၊ executable၊ SHA-256 နှင့် argument များကို စစ်ပါ။ argument များထဲတွင် လျှို့ဝှက်ချက်များ မထည့်ပါနှင့်။ ၎င်းတို့သည် စစ်ဆေးမှုထဲတွင် ပေါ်ပြီး တာမီနယ်၏ မှတ်တမ်းထဲတွင် သိမ်းမိနိုင်သည်။
2. `EXECUTAR` နှင့် VaultCenter ၏ စက်တွင်းစကားဝှက်ကို ရိုက်ထည့်ပါ။ စစ်ဆေးမှုသည် ငါးမိနစ်တွင် သက်တမ်းကုန်ပြီး တစ်ကြိမ်သာ အသုံးဝင်သည်။ စတင်မီ ပရိုဂရမ်ကို ထပ်စစ်သည်။ run အသစ်တစ်ခုသည် ခွင့်ပြုချက်အသစ်ကို လိုသည်။
3. exit code ကို စစ်ပါ။ `awsSession` ဖြစ်ရပ်သည် ကြိုးစားပြီးနောက် workspace၊ region၊ အချိန်နှင့် ရလဒ်ကို argument များ သို့မဟုတ် အထောက်အထားတန်ဖိုးများ မပါဘဲ မှတ်တမ်းတင်သည်။

client သည် မူလအကောင့်ကို အတည်ပြုရန် [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) ကို မေးသည်။ function ရှိလျှင် ထုတ်ပေးသော အထောက်အထားများဖြင့် session အသစ်၏ identity ကိုလည်း စစ်သည်။ အကောင့်မတူခြင်း၊ function မကိုက်ခြင်း၊ token မရှိခြင်း၊ အမြဲတမ်းသော့၊ သက်တမ်းကုန်ချိန် မသိရခြင်း သို့မဟုတ် ကာလသည် အပိုင်းအခြားအပြင်ဘက်ရှိခြင်းတို့က လုပ်ငန်းကို ရပ်စေသည်။

ပရိုဂရမ်သည် `AWS_ACCESS_KEY_ID`၊ `AWS_SECRET_ACCESS_KEY`၊ `AWS_SESSION_TOKEN`၊ `AWS_REGION` နှင့် `AWS_DEFAULT_REGION` ကို သန့်ရှင်းသော ပတ်ဝန်းကျင်တွင် ရသည်။ EC2 metadata မေးမြန်းမှုနှင့် ဖွဲ့စည်းမှုအရ endpoint အစားထိုးမှုများကို ပိတ်ထားသည်။ မူလ profile နှင့် လုံခြုံသေတ္တာ၏ အခြားသော့များကို မထိုးသွင်းပါ။ initiator သည် session ၏ ကျန်ရှိသောကာလအထိ စောင့်ချိန်ကို ကန့်သတ်ပြီး ထိုကန့်သတ်ချက်ရောက်လျှင် လုပ်ငန်းကို အဆုံးသတ်ရန် ကြိုးစားသည်။ ထိရောက်သော သက်တမ်းကုန်ချိန်ကို AWS က အသုံးချသည်။

**ပရိုဂရမ်နှင့် ၎င်း၏ ဆက်ခံသူများသည် အထောက်အထားများကို သုံးနိုင်သည် သို့မဟုတ် ကူးယူနိုင်သည်။** ယုံကြည်ရသော ကုဒ်ကိုသာ run ပါ။ executable ကို စစ်ဆေးခြင်းသည် dependency များ၊ argument အဖြစ် ပေးသော script များ သို့မဟုတ် ပရိုဂရမ်ကိုယ်တိုင် ပြုလုပ်သော ဝင်ရောက်မှုများကို မစစ်ပါ။ workspace ၏ SSM prefix သည် VaultCenter ၏ လုပ်ဆောင်ချက်များကိုသာ ကန့်သတ်ပြီး IAM ထဲရှိ session ၏ ခွင့်ပြုချက်များကို မကန့်သတ်ပါ။ လုပ်ငန်းကို ပြီးဆုံးစေခြင်းသည် AWS ထဲတွင် session ကို မပယ်ဖျက်ပါ။ အထောက်အထားသည် သက်တမ်းမကုန်မချင်း ဆက်ကျန်နိုင်သည်။

## Amazon Bedrock {#amazon-bedrock}

SigV4 authentication ပါသော AWS SDK ကို သုံးသည့် ပရိုဂရမ်သည် function က လုပ်ဆောင်ချက်နှင့် မော်ဒယ်ကို ခွင့်ပြုလျှင် အထက်ပါ session ကို သုံးနိုင်သည်။ `AWS_BEARER_TOKEN_BEDROCK` ကို လိုအပ်သော client သည် အခြားပုံစံတစ်ခု လိုသည်။ AWS သည် Python၊ JavaScript နှင့် Java အတွက် [Bedrock တိုတောင်းသော token များ၏ တရားဝင် generator](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) ကို ပေးသည်။ ကိုက်ညီသော အသုံးပြုသူက ယာယီ session မှ memory ထဲတွင် generator ကို ခေါ်နိုင်သည်။ token သည် principal ၏ ခွင့်ပြုချက်များကို ဆက်ခံပြီး မူလ session နှင့်အတူ အများဆုံး ကုန်ဆုံးသည်။ VaultCenter သည် Bedrock ၏ အမြဲတမ်းသော့ကို မပြောင်းပါ၊ ထုတ်ပေးသော token ကိုလည်း မသိမ်းပါ။
