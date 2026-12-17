---
title: መነሻ
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# ለብዙ ፕሮጀክቶች አንድ ቁልፍ፣ በዲስክ ላይ የተበተነ `.env` ሳይኖር

VaultCenter የልማት ሚስጥሮችን በኮምፒውተርዎ ላይ በስርዓቱ ቁልፍ ማስቀመጫ አመስጥሮ ያስቀምጣል፣ እያንዳንዱንም እሴት ለፈቀዱለት ፕሮግራም ብቻ ያስረክባል። ከቡድን ጋር ማጋራት ሲያስፈልግ AWS Parameter Store ን ያገናኙ።

<div class="vc-actions" markdown>
[:lucide-download: ጫን](install.md){ .md-button .md-button--primary }
[:lucide-bot: በ AI ረዳትዎ ጫን](ai-setup.md){ .md-button }
[:lucide-circle-play: የመጀመሪያ እርምጃዎች](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![የVaultCenter የቁልፎች ገጽ፦ የOpenAI ቁልፍ ስሪት 2 ላይ ሲሆን ሁለት ፕሮጀክቶችን ያገለግላል፤ አንዱ የዘመነ ሲሆን ሌላኛው አሁንም ስሪት 1 ላይ ነው።](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">ስሪት 0.7.2 · Linux x86-64 · የMIT ፈቃድ</span>

## ምን ማድረግ ይችላሉ {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **የመሣሪያው የሚስጥር ማከማቻ**

    ---

    ቁልፎችን ይፍጠሩ፣ `.env` ያስመጡ፣ እና እያንዳንዱን ስሪት በXChaCha20-Poly1305 ያስቀምጡ። ያለ በይነመረብ ይሠራል፣ የትኛውም ቦታ መለያ አይጠይቅም።

    [አካባቢያዊ ማከማቻ እና መልሶ ማግኛ](local-vault.md)

-   :lucide-folder:{ .lg } **ፕሮጀክቶች እና ማገናኛዎች**

    ---

    አንድን ቁልፍ ከብዙ ፕሮጀክቶች ጋር ያገናኙ፤ እያንዳንዱ ፕሮጀክት ፕሮግራሙ የሚጠብቀውን የተለዋዋጭ ስም ይጠቀማል። አሁንም የድሮውን ስሪት የሚጠቀም ማን እንደሆነ ይመልከቱ።

    [ጽንሰ ሐሳቦች](concepts.md)

-   :lucide-bot:{ .lg } **የAI ጥያቄዎች**

    ---

    ረዳቱ በMCP በኩል ቁልፍ እንዲፈጥር፣ እንዲያስቀምጥ፣ እንዲያስመጣ ወይም እንዲያገናኝ ይጠይቃል። እርስዎ በመተግበሪያው ውስጥ በይለፍ ቃልና በስርዓቱ ማረጋገጫ ያጸድቃሉ። እሴቱ በውይይቱ ውስጥ በጭራሽ አያልፍም።

    [ረዳቶች እና MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **የቁልፍ ለውጥ እና ማንቂያዎች**

    ---

    የጊዜ ማብቂያ ማስታወሻዎችን ይቀበሉ፣ አዳዲስ የውስጥ ሚስጥሮችን በየጊዜው ይፍጠሩ፣ እና የOpenAI የአገልግሎት መለያ ቁልፎችን ያድሱ።

    [የቁልፍ ለውጥ እና ማንቂያዎች](rotation.md)

-   :lucide-cloud:{ .lg } **አማራጭ AWS**

    ---

    የParameter Store ቅድመ ቅጥያን በመገለጫ፣ በመለያና በክልል ያገናኙ፤ ወይም ለፕሮግራም በደቂቃዎች ውስጥ የሚያበቃ የAWS ክፍለ ጊዜ ያስረክቡ።

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **የተመሰጠረ ምትኬ**

    ---

    በመልሶ ማግኛ ሐረግ የተጠበቀ ቅጂ ይፍጠሩ፤ በLinux ላይ ደግሞ በእያንዳንዱ ለውጥ አዲስ ቅጂ ወደ የራስዎ S3 ባልዲ ይላኩ።

    [ራስ-ሰር የS3 ምትኬ](s3-backup.md)

-   :lucide-terminal:{ .lg } **ተርሚናል**

    ---

    የ`vaultcenter` CLI ከመተግበሪያው ጋር አንድ ማከማቻ ይጠቀማል፦ ያስመጣል፣ ያገናኛል፣ ስሪቶችን ያመሳክራል እና የተፈቀዱ ተግባራትን ያስኬዳል።

    [VaultCenter በተርሚናል](cli.md)

-   :lucide-languages:{ .lg } **50 ቋንቋዎች**

    ---

    በይነገጹ የስርዓቱን ቋንቋ ይከተላል፣ ያለ በይነመረብም ይሠራል። ይህ ሰነድም ተመሳሳይ ቋንቋዎችን ይከተላል።

    [ቋንቋዎች](languages.md)

</div>

## እንዴት እንደሚሠራ {#como-funciona}

1. **ቁልፉን አንድ ጊዜ ያስቀምጣሉ።** እሴቱ በአካባቢያዊ ማከማቻው ውስጥ ተመስጥሮ ይቀመጣል። የምስጠራ ቁልፉ ከመረጃ ቋቱ ውጭ በስርዓቱ ቁልፍ ማስቀመጫ ውስጥ ይቀመጣል።
2. **እያንዳንዱ ፕሮጀክት ወደ ቁልፉ ያመለክታል።** አርታዒው `MODEL_KEY` ያገኛል፣ ጠቋሚውም `API_KEY` ያገኛል፤ ሁለቱም ከ`/local/shared/model` ይነበባሉ።
3. **የተፈቀደለት ፕሮግራም ብቻ እሴቱን ይቀበላል።** ተፈጻሚውን ፋይል፣ አቃፊውንና ነጋሪ እሴቶቹን ይመረምራሉ፣ ይፈቅዳሉ፣ ያስኬዳሉ። በሚቀጥለው ሩጫ ፕሮግራሙ አዲሱን የቁልፍ ስሪት ይቀበላል።

!!! tip "ለመሞከር መለያ አያስፈልግም"
    በመተግበሪያው የመጀመሪያ ገጽ ላይ **በናሙና ውሂብ ይሞክሩ** ን ይምረጡ። ማሳያው ምናባዊ እሴቶችን ይጠቀማል፣ AWS ን አይጠራም፣ ፕሮግራሞችንም አያስጀምርም። ደረጃ በደረጃ መመሪያው በ[የመጀመሪያ እርምጃዎች](quickstart.md#experimentar-com-dados-de-exemplo) ውስጥ ነው።

## በእውነተኛ ውሂብ ከመጠቀምዎ በፊት {#antes-de-usar-com-dados-reais}

ዴስክቶፑ በFedora 44 x86-64 ላይ ተፈትኗል። Windows እና macOS ገና አልተረጋገጡም። የተፈቀደለት ፕሮግራም የሚቀበላቸውን ተለዋዋጮች ማንበብና ማስተላለፍ ይችላል፤ ስለዚህ የመረመሩትን ብቻ ይፍቀዱ። የምርት ሚስጥሮችን በማከማቻው ውስጥ ከማስቀመጥዎ በፊት [የደህንነት ሞዴሉን](security.md) ያንብቡ።
