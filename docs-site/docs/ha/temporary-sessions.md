---
title: Zaman AWS na wucin gadi
---

# Zaman AWS na wucin gadi don aikin gida

`vaultcenter-session` yana ba da shaidar shiga ta wucin gadi ga shirin da mai ma'ajiya ya zaɓa. Yana amfani da bayanin martaba, asusu da yankin [sarari na AWS da aka riga aka haɗa](aws.md). Yana aiki a tasha, ba tare da kayan aikin gudanarwa a MCP ba kuma ba tare da ƙirƙirar maɓalli a ma'ajiya, a SSM ko a fayil `.env` ba.

## Lokacin amfani {#quando-usar}

Yi amfani da shi don gajeren aiki da za a iya tabbatar da sakamakonsa ta lambar fita ko tasirin da ake tsammani a sabis. Shirin yana gudana a babban fayil na yanzu, ba tare da shigarwa ta asali, fitarwa ta asali ko fitarwar kuskure ba. VaultCenter yana ba da lambar fita. Kada ka yi amfani da sabis da suke buƙatar aiki ba tare da tsayawa ba ko buɗe tasha ta hulɗa.

Haɗa da `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Misalan suna amfani da sunayen ƙirƙira. Maye gurbin sarari, rawa da hanya da shirin da aka shigar.

### Ɗaukar rawa na minti 15 {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Dole rawar ta kasance a asusun sarari kuma ta ba babban mai riƙe bayanin martaba damar ɗaukarta. Zaɓi rawa da mafi ƙarancin izinin aikin. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) yana ba da sabon zama bayan amincewa. A wannan umarni, na asali shi ne minti 15 kuma iyaka ita ce 60. Shaidar shiga ta dindindin ta bayanin martaba za ta iya sa hannu kan buƙatar zuwa STS, amma ba a taɓa ba wa shirin ita ba. Babu ƙirƙirar rawa ko canza manufar IAM.

### Sake amfani da lokacin da ya rage na zaman bayanin martaba {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Ba tare da `--role-arn` ba, bayanin martaba dole ya ba da shaidar shiga ta wucin gadi da token, wa'adi da aka sani kuma wa'adi da ya rage tsakanin daƙiƙa 30 da minti 60. Idan zaman SSO yana ɗaukar tsawon lokaci, yi amfani da rawa mai ɗan gajeren lokaci. Umarnin ba ya buɗe mai bincike, ba ya sabunta shiga ta hulɗa kuma ba ya karɓar shaidar shiga ta dindindin a madadin.

## Abin da za a duba kafin amincewa {#o-que-conferir-antes-de-aprovar}

1. Duba asusu, bayanin martaba, yanki, rawa ko yanayin zama, babban fayil, fayil mai gudana, SHA-256 da hujjoji. Kada ka sanya sirri a hujjoji. Suna bayyana a bita kuma za su iya zama a tarihin tasha.
2. Rubuta `EXECUTAR` da kalmar sirri ta gida ta VaultCenter. Bitar tana ƙarewa cikin minti biyar kuma tana aiki sau ɗaya. Ana sake duba shirin kafin farawa. Sabuwar gudanarwa tana buƙatar wani izini.
3. Duba lambar fita. Abin da ya faru `awsSession` yana rubuta sarari, yanki, lokaci da sakamako bayan ƙoƙari, ba tare da hujjoji ko ƙimomin shaidar shiga ba.

Abokin ciniki yana tambayar [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) don tabbatar da asusun asali. Idan akwai rawa, yana kuma tabbatar da asalin sabon zama da shaidar shiga da aka bayar. Asusu daban, rawa mai bambanci, rashin token, maɓalli na dindindin, wa'adi da ba a sani ba ko tsawon lokaci a wajen tazara suna katse aikin.

Shirin yana karɓar `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` da `AWS_DEFAULT_REGION` a muhalli mai tsabta. Binciken bayanan EC2 da maye gurbin endpoint ta saiti ba su aiki. Ba a saka bayanin martaba na asali da sauran maɓallan ma'ajiya ba. Mai ƙaddamarwa yana iyakance jira zuwa lokacin da ya rage na zaman kuma yana ƙoƙarin ƙare aikin idan ya kai wannan iyaka. AWS ce ke aiwatar da ƙarewa ta gaske.

**Shirin da zuriyarsa za su iya amfani da shaidar shiga ko su kwafe ta.** Gudanar da lamba mai amana kaɗai. Duba fayil mai gudana ba ya tabbatar da dogaro, rubutun da aka ba a matsayin hujjoji ko samun damar da shirin da kansa yake yi. Prefix na SSM na sarari yana taƙaita ayyukan VaultCenter, ba izinin zaman a IAM ba. Kawo ƙarshen aiki ba ya soke zaman a AWS. Shaidar shiga na iya ci gaba da aiki har ta ƙare.

## Amazon Bedrock {#amazon-bedrock}

Shirin da yake amfani da SDK na AWS da tabbatarwar SigV4 zai iya amfani da zaman da ke sama, muddin rawar ta ba da damar aikin da samfurin. Abokin ciniki da yake buƙatar `AWS_BEARER_TOKEN_BEDROCK` yana buƙatar wani tsari. AWS tana ba da [mai ƙirƙirar gajerun tokens na hukuma don Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) ga Python, JavaScript da Java. Mai amfani mai dacewa zai iya kiran mai ƙirƙirar a ƙwaƙwalwa daga zaman na wucin gadi. Token yana gado izinin babban mai riƙewa kuma yana ƙarewa a mafi yawa tare da zaman asali. VaultCenter ba ya canza maɓallin Bedrock na dindindin kuma ba ya rubuta token da aka ƙirƙira.
