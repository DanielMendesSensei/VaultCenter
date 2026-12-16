---
title: አቅራቢዎች
---

# በአቅራቢ የቁልፍ ለውጥ እና ጊዜያዊ መዳረሻ

በ15/12/2026 የተጠና። ሰንጠረዡ **አቅራቢዎች** ምን እንደሚያቀርቡ ይገልጻል። አንድ ቁልፍ በማከማቻው ውስጥ መኖሩ የቁልፉን ዓይነት፣ ያወጣው ሰው ያለውን ፈቃድ ወይም የአንድ ውህደት መኖርን አያረጋግጥም።

**የቁልፍ ለውጥ** ማለት ሌላ የመግቢያ ማረጋገጫ ማውጣት፣ ተጠቃሚዎቹን ማዘመን፣ መሞከር እና የቀደመውን በምንጩ አገልግሎት ላይ ዋጋ ማሳጣት ነው። በማከማቻው ውስጥ የተቀመጠውን እሴት መቀየር ብቻ የቀደመውን ቁልፍ በአቅራቢው ዘንድ ልክ ሆኖ ይተዋል። **ጊዜያዊ መዳረሻ** የሚያበቃ የመግቢያ ማረጋገጫ ይጠቀማል። በማንነት ፌዴሬሽን (WIF) አገልግሎቱ የታመነ የማንነት ማረጋገጫን በአጭር ቶከን ይለውጣል።

**በVaultCenter 0.7.0** መተግበሪያው [በቁልፍ ማንቂያዎችንና የውስጥ ሚስጥሮች መፍጠርን](rotation.md) ያቀርባል። ተርሚናሉ ለአዳዲስ የOpenAI የአገልግሎት መለያ ማጣቀሻዎች የቁልፍ ለውጥ እና [ጊዜያዊ የAWS ክፍለ ጊዜዎችን](temporary-sessions.md) ያቀርባል። በሰንጠረዡ ውስጥ ያሉ ሌሎች አቅሞች የአቅራቢዎቹ አማራጮች ናቸው፤ በዚህ ስሪት ቤተኛ አውቶሜሽን የላቸውም። ውህደት ከመምረጥዎ በፊት አገልግሎቱንና የመግቢያ ማረጋገጫውን ያወጣውን ማንነት ማረጋገጥ ያስፈልጋል።

| አገልግሎት | በምንጩ ላይ ማውጣት እና መሻር | ጊዜያዊ አማራጭ እና ገደቦች |
| --- | --- | --- |
| OpenAI API | [Admin API](https://developers.openai.com/api/docs/guides/api-keys) ከወሰን እና ከቆይታ ጋር [ለአገልግሎት መለያ ማውጣትን](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/service_accounts/subresources/api_keys/methods/create) እና [በመታወቂያ መሻርን](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/projects/subresources/api_keys/methods/delete) ይፈቅዳል። የግል ቁልፎች ማውጣት ሌላ ሂደት ይከተላል። | [WIF](https://developers.openai.com/api/docs/guides/workload-identity-federation) ለአገልግሎት መለያ አውጪና ካርታ ይፈልጋል። የCodex ማረጋገጫ የራሱ ውቅር አለው። |
| Anthropic API | [ኮንሶሉ አማራጭ የማብቂያ ጊዜ ያላቸው ቁልፎችን ያወጣል](https://platform.claude.com/docs/en/manage-claude/api-keys)። [Admin API](https://platform.claude.com/docs/en/manage-claude/admin-api) ያሉ ቁልፎችን ይጠይቃል፣ ያሰናክላል። ምትክ ማውጣት በዳሽቦርዱ ውስጥ ይቀጥላል። | ተኳሃኝ ማንነት ላላቸው የሥራ ጫናዎች [WIF](https://platform.claude.com/docs/en/manage-claude/authentication)። አስቀድሞ የተዋቀረ የማይለወጥ ቁልፍ በSDK ውስጥ ቅድሚያ ሊኖረው ይችላል። |
| AWS IAM እና S3 | [IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/id-credentials-access-keys-update.html) ሁለተኛውን ጥንድ መፍጠር፣ ተጠቃሚዎቹን ማሸጋገር፣ የመጀመሪያውን ማሰናከል እና ከዚያ ማስወገድ ያስችላል። ፈቃድና ለሁለተኛው ጥንድ ክፍት ቦታ ይጠይቃል። | [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) የተገደበ ቆይታ ያለው መታወቂያ፣ ሚስጥርና የክፍለ ጊዜ ቶከን ይሰጣል። መለያውንና የሚናውን የእምነት ፖሊሲ ያረጋግጡ። ከS3 ጋር የማከማቻ ተኳኋኝነት ብቻውን የIAM ወይም የSTS ድጋፍን አያረጋግጥም። |
| Amazon Bedrock | [የረጅም ጊዜ ቶከን](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-how.html) ከIAM ቁልፍ ጥንድ የተለየ የአገልግሎት-ተኮር የመግቢያ ማረጋገጫ ይጠቀማል። | [አጭሩ ቶከን](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) እስከ 12 ሰዓት ወይም የምንጩ ክፍለ ጊዜ እስኪያበቃ ድረስ፣ የቱ ቀድሞ ቢሆን፣ ይቆያል። SDK ጊዜያዊ የAWS የመግቢያ ማረጋገጫዎችንም ይቀበላል። |
| Vercel | [API እና CLI](https://vercel.com/docs/accounts/access-tokens) ቶከኖችን [መፍጠርና መሻርን](https://vercel.com/docs/cli/tokens) ይፈቅዳሉ። ሌሎችን ለማውጣት CLI ክላሲክ የግል ቶከን ይጠይቃል። የመግቢያ OAuth ክፍለ ጊዜ ወይም በፕሮጀክት የተገደበ ቶከን በቂ አይደለም። | የማብቂያ ጊዜ ያቀናብሩ ወይም በተዋቀረ ፖሊሲ [በCI ውስጥ OIDC](https://vercel.com/docs/cli/oidc) ይጠቀሙ። |
| Vercel AI Gateway | [የጌትዌይ ቁልፎች](https://vercel.com/docs/ai-gateway/authentication-and-byok) በዳሽቦርዱ ውስጥ ለየብቻ ይተዳደራሉ፤ እስኪሻሩ ድረስ ልክ ሆነው ይቆያሉ። | በVercel ላይ በተሰማሩ መተግበሪያዎች ውስጥ ጌትዌዩ OIDC ይቀበላል። ይህን ደንብ ለሌላ ጌትዌይ ከመተግበርዎ በፊት አውጪውን ያረጋግጡ። |
| Clerk | [Platform API](https://clerk.com/docs/reference/platform-api/tag/applications) በእርስዎ ለሚተዳደሩ መተግበሪያዎች የሽግግር መስኮት ያለው `rotate_secret_keys` ያቀርባል። ለተለመደው የጀርባ ክፍል ቁልፍ [ዳሽቦርዱ](https://clerk.com/docs/guides/secure/rotate-api-keys) ሌላ ማከል፣ ማረጋገጥና የቀደመውን ማንሳት ይፈቅዳል። | [መተግበሪያው ለተጠቃሚዎችና ለድርጅቶች የሚያወጣቸው ቁልፎች](https://clerk.com/docs/guides/development/machine-auth/api-keys) የጊዜ ገደብ ይቀበላሉ። የጀርባ ክፍሉን ሚስጥራዊ ቁልፍ አይተኩም። |
| Stripe | [ዳሽቦርዱ](https://docs.stripe.com/keys) ቁልፎችን መቀየርና የድሮውን ማብቂያ መርሐ ግብር ማስያዝ ይፈቅዳል። [የwebhook የፊርማ ሚስጥር](https://docs.stripe.com/webhooks#roll-endpoint-signing-secrets) አማራጭ መደራረብ ያለው የራሱ የቁልፍ ለውጥ አለው። | የተገደቡ ቁልፎች ፈቃዶችን ይቀንሳሉ። የwebhook የሽግግር ጊዜ ለክፍያ API ጊዜያዊ መዳረሻ አይሰጥም። |
| PostgreSQL እና Amazon RDS | [PostgreSQL](https://www.postgresql.org/docs/current/sql-alterrole.html) የይለፍ ቃል መቀየርንና የጊዜ ገደብ መተግበርን ይፈቅዳል። ለአንድ ተጠቃሚ አንድ የይለፍ ቃል የደንበኞችን ቅንጅት ይጠይቃል። [Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotation-strategy.html) በተኳሃኝ የመረጃ ቋቶች ውስጥ ተጠቃሚዎችን መለዋወጥ ይችላል። | [በIAM ማረጋገጫ RDS](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.IAMDBAuth.html) ውስጥ ቶከኑ ግንኙነት ለመክፈት ለ15 ደቂቃ ያገለግላል። ያሉ ክፍለ ጊዜዎች ሊቀጥሉ ይችላሉ። |
| Supabase | የManagement API የፕሮጀክት ቁልፎችን [ይፈጥራል](https://supabase.com/docs/reference/api/v1-create-project-api-key) እና [ያስወግዳል](https://supabase.com/docs/reference/api/v1-delete-project-api-key)። [የቆዩ ቁልፎች](https://supabase.com/docs/guides/getting-started/migrating-to-new-api-keys) የራሳቸው ሽግግር ይጠይቃሉ። | [ጊዜያዊ የመረጃ ቋት መዳረሻ](https://supabase.com/docs/guides/platform/database-token-access) በአልፋ ደረጃ ያለውን ባህሪ ማንቃት ይጠይቃል። ይህ የፕሮጀክቱን የAPI ቁልፍ ወደ ክፍለ ጊዜ ቶከን አይቀይረውም። |
| Google Cloud እና Gemini | [የቁልፍ አስተዳደር API](https://docs.cloud.google.com/docs/authentication/api-keys) ተኳሃኝ ቁልፎችን መፍጠርና ማስወገድ ይፈቅዳል። ከማሸጋገርዎ በፊት የቁልፉን ዓይነትና ፈቃዶች ያረጋግጡ። | [በGoogle Cloud WIF](https://docs.cloud.google.com/iam/docs/workload-identity-federation) እንደ Vertex AI ላሉ ተኳሃኝ አገልግሎቶች አጭር ቶከኖችን ይሰጣል። [የGemini Live አላፊ ቶከኖች](https://ai.google.dev/gemini-api/docs/ephemeral-tokens) የተወሰነ አጠቃቀም አላቸው። |
| SMTP | እድሳቱ የኢሜይል መለያውን በሚያስተዳድረው ሰው ላይ ይመሰረታል። | [Gmail](https://developers.google.com/workspace/gmail/imap/xoauth2-protocol) OAuth 2.0 ን በXOAUTH2 ያቀርባል። [የSES SMTP](https://docs.aws.amazon.com/ses/latest/dg/smtp-credentials.html) ከጊዜያዊ የAWS የመግቢያ ማረጋገጫዎች የተገኘ የይለፍ ቃል አይቀበልም። |
| Slaiky | [`tooling.tokens.rotate`](https://slaiky.xyz/docs/reference/methods/tooling.tokens.rotate) የ**መተግበሪያዎች ውቅር** የማደሻ ቶከንን በአዲስ ጥንድ ይለውጣል። ይህን ዘዴ ለተጫነ ቦት ቶከን አይጠቀሙ። | [የውቅር ቶከኑ](https://slaiky.xyz/docs/manifests) 12 ሰዓት ይቆያል። እድሳቱ ለ30 ቀን የሚያገለግል አንድ ጊዜ ብቻ የሚሠራ ቶከን ይጠቀማል። |

## የአሠራር ገደቦች {#limites-operacionais}

- [የParameter Store ፖሊሲዎች](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-policies.html) መለኪያን ሊያስጠነቅቁ ወይም ሊሰርዙ ይችላሉ። ምንጩንም ለማዘመን [Secrets Manager](https://docs.aws.amazon.com/secretsmanager/latest/userguide/rotating-secrets.html) የሚተዳደር ውህደት ወይም ተስማሚ የቁልፍ ለውጥ ተግባር ይፈልጋል።
- ለቦቶች፣ ለመተግበሪያ የይለፍ ቃሎች እና ለራስዎ አገልግሎቶች አውቶሜሽን ከማንቃትዎ በፊት የማውጣትና የመሻር API መኖሩን ያረጋግጡ። ለፊርማዎችና ለምስጠራ በእነሱ ላይ የተመሰረቱ ቶከኖች ወይም ውሂብ እስካሉ ድረስ የቀደሙትን ስሪቶች የማንበብ ችሎታ ያቆዩ።
- ለOpenAI [ሞዴሎችን መዘርዘር](https://developers.openai.com/api/reference/resources/models/methods/list) ማረጋገጫን ይፈትናል፤ የሞዴሎች ንባብ ፈቃድም ይጠይቃል። ፈተናው የማመንጨት ፈቃዶችን፣ የአንድ የተወሰነ ሞዴል መዳረሻን፣ ወይም አሁንም የድሮውን ቁልፍ የሚጠቀሙ ሂደቶች መሸጋገራቸውን አያረጋግጥም። የአስተዳደር መዳረሻን ከተጠቃሚው ሂደት ለይተው ያቆዩ።
