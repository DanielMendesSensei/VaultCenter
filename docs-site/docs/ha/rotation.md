---
title: Sauya maɓalli da faɗakarwa
---

# Sauya maɓalli da faɗakarwa a ma'ajiyar gida

Sabuntawar tana kiyaye maɓallan da ke akwai. **Babu canji na atomatik da aka kunna.** VaultCenter yana nuna shekarun maɓallan gida kuma yana ba ka damar zaɓar manufa ga kowane nassi. Haɗawa da Parameter Store kaɗai ba ya ba da izinin bayarwa ko soke shaidar shiga.

## Bin diddigin wa'adi {#acompanhar-vencimentos}

1. Buɗe **Ma'ajiyar sirri ta na'ura → Maɓallai → Sauya maɓalli da faɗakarwa** a maɓallin da kake so. Duba hanya, sigar da manhajojin da aka haɗa.
2. Kunna jadawali ka yi amfani da tunatarwa ga shaidar shiga da sabis na waje suka bayar. Saita tazara daga kwana 1 zuwa 365 da sanarwa ta farko da ta fi tazarar ƙanƙanta. Za ka iya kuma bayyana wa'adin sigar yanzu a wajen mai samarwa.
3. Duba bitar, rubuta kalmar sirri ta gida ka amince da tabbatarwar asali. Tarihin manufar yana nuna abubuwa 50 na kwanan nan da kwanan wata, sakamako da sigogi. Tarihin ƙimomi yana nan daban.

Sanarwa ta gaba tana la'akari da wa'adin da ya fara zuwa tsakanin shekarun sigar gida da kwanan watan da aka bayyana. Lissafin shekaru yana farawa daga rubutun gida, wanda ya yiwu ya faru bayan bayarwa. Wa'adin da aka bayyana yana aiki har ƙarshen rana a yankin lokaci na gida kuma yana daina aiki idan sigar ta canza. Kada ka jira ranar ƙarshe don canza shaidar shiga da za ta iya ƙarewa da wuri. Allon yana kuma nuna nassoshi marasa manufa daga kwana 83, da dubawa a kwana 90. Gargaɗin shekaru ne kawai, ba tare da share ko canza ƙimomi ba.

## Ƙirƙiri sirri na amfanin ciki {#gerar-um-segredo-de-uso-interno}

Yi amfani da **Ƙirƙiri sabon sirri na ciki** kawai idan dukkan ɓangarorin haɗin kai suna karanta nassi ɗaya kuma za ka iya sake kunna su cikin daidaito. Sashen ƙarshe na hanyar dole ya zama `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` ko `landing_bff_service_token`. Sunan tace ne na farko kaɗai. Tabbatar da manufa da tsarin da shirin yake buƙata.

Zaɓin yana ƙirƙirar bytes 32 bazuwar da ake wakilta da haruffan hexadecimal 64. Ma'ajiya tana tabbatar da sigar yanzu, tana rubuta ɗan takara, tana karantawa kuma tana tabbatar da ƙima a aiki ɗaya. Kuskure yana soke rubutun. Bitar tana ƙunshe da ayyuka, muhalli da masu canji da aka haɗa. Canje-canje a sigar ko haɗe-haɗe suna buƙatar sabuwar bita. Don gaggauta canjin, yi amfani da **Sauya maɓalli yanzu** a manufar ƙirƙira da aka riga aka amince da ita.

**Sake kunna masu amfani.** Tsare-tsaren da ke akwai suna riƙe tsohon muhalli. Binciken gida yana kare rubutu, amma ba ya gwada sabis na waje. Ka guji sarrafa haɗin kai ta atomatik idan ba ya jure canji tsakanin sigogi. Ga JWT, ɓoye bayanai, webhooks, bayanai da kalmomin sirri na wasu, yi amfani da tunatarwa da tsarin mai bayarwa.

## OpenAI da asusun sabis {#openai-com-conta-de-servico}

Wannan haɗin kai na zaɓi ne kuma yana buƙatar asusun sabis na musamman a aikin OpenAI. Fi son [haɗin kan asali](https://developers.openai.com/api/docs/guides/workload-identity-federation) idan muhallinka zai iya yi ba tare da shaidar shiga ta gudanarwa ta dindindin ba. VaultCenter 0.7.0 yana amfani da [Admin API](https://developers.openai.com/api/docs/guides/api-keys) don ƙirƙirar sabon nassi. Ba ya ɗaukar maɓallan kai ko waɗanda suka riga suke. Duba izinin ƙungiya da iyakokin wa'adi kafin ka kunna.

Misalin yana amfani da masu ganowa na ƙirƙira kuma yana ba da karanta samfura kaɗai. Don manhaja ta gaske, duba iyakokin da ake buƙata ka maimaita `--scope` ga kowane ƙarin izini. Rawar asusu da maɓalli dole su ba da damar `api.model.read`. Kada ka taɓa sanya shaidar gudanarwa a hujjoji, fayilolin aiki ko hira.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Duba shirin a tashar gida. Amincewa da `ATIVAR` da kalmar sirrin ma'ajiya tana ba da izinin bayarwa ta farko nan take da canje-canje masu zuwa. Shigar da maɓallin gudanarwa a filin ɓoyayye kaɗai. Yana nan a ɓoye a wannan shigarwa, a wajen haɗe-haɗe, MCP da madadin mai ɗaukuwa.
2. Abokin ciniki yana buƙatar tabbatar da wa'adi, yana duba aikin, mai shi da yanayi kuma yana gwada tabbatarwa ta lissafa samfura. Wannan bincike ba ya gudanar da ƙididdiga. Mai samarwa na iya barin iyakoki a amsa. Duba izini a allon sarrafawa kafin ka canza manufar samun dama.
3. Haɗa `/local/managed/openai/exemplo` a manhajar. Gwada umarni mai izini a kowane aiki da muhalli da da gaske yake amfani da haɗin kai. A mai ƙaddamar da gida, yi amfani da dubawa da take karɓar dukkan haɗe-haɗe. Zagaye na farko yana jira aƙalla haɗi ɗaya da rajistar nasara da sigar yanzu.
4. A wa'adi, VaultCenter yana bayarwa, yana tabbatarwa kuma yana rubuta wata sigar. Ta baya tana jira. Sake kunna sauran tsare-tsare kafin ka kammala dubawa. **Umarni mai fitar da sifili ga kowane aiki da muhalli ba ya tabbatar da cewa dukkan tsare-tsare sun ƙaura.** Sabon binciken tabbatarwa da haɗe-haɗe yana gaban soke maɓallin da ya gabata da VaultCenter ya ƙirƙira kaɗai.
5. Wa'adin a wajen mai samarwa yana ci gaba da aiki idan kwamfuta a kashe take, hanyar sadarwa ta gaza, keyring a kulle yake ko mai amfani ɗaya yana jira. Zaɓi wa'adi da ya fi tazara, da isasshen sarari don gwaji. Ba za a yi wani bayarwa ba muddin canjin da ya gabata yana jira.

### Dakatarwa ko daidaita gazawa {#interromper-ou-reconciliar-uma-falha}

Idan mai samarwa bai tabbatar da bayarwa ko gogewa ba, aiki da kai yana dakatar da sababbin ƙoƙarin wannan aiki. Duba a allon sarrafawa asusun sabis da sunan `VaultCenter-<alias>-v<N>`. Amsa mara cikawa na iya nufin an ƙirƙiri maɓalli. Gano wace sigar ake amfani da ita kafin ka janye shaidar shiga. Kada ka taɓa maimaita bayarwa a makance.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Kashewa tana buƙatar tabbatarwa da kalmar sirri. Tana cire izinin gudanarwa na gida kuma tana kiyaye maɓallan da aka riga aka bayar. Don sake farawa bayan kashewa, duba mai samarwa, yi amfani da wani alias ka ƙaura haɗe-haɗe. Bayan dawo da madadin a wata shigarwa, tarihin da aka ɓoye yana nan ba tare da shigo da manufofi ko izinin na'urar da ta gabata ba.

## Lokacin da mai tsara lokaci yake gudana {#quando-o-agendador-roda}

Idan tebur a buɗe yake, mai tsara lokaci yana bincika manufofi a farawa sannan kowane minti 15. Taga na iya kasancewa a kulle. Keyring na zaman dole ya kasance a shirye. Rufe manhajar yana dakatar da wannan mai tsara lokaci. A Linux, timer na mai amfani na zaɓi yana dubawa kowace awa, har da lokacin da tebur a rufe yake. Sabuntawar ba ta shigar ko kunna wani timer ba.

Umarnin `vaultcenter-rotate tick --notify` yana sarrafa ayyukan da aka ba izini waɗanda wa'adinsu ya riga ya zo. **Zai iya yin canje-canje na gaske.** Fitarwar tana ɗauke da adadi kaɗai. Sanarwar zaɓi tana amfani da `/usr/bin/notify-send`. Hanyoyin gudanarwa biyu suna amfani da kulle ɗaya don hana zagaye a lokaci guda.

Don shigar da timer na zaɓi da fayilolin fakitin RPM ko DEB, duba abin da ke cikin rukunan kafin ka kunna su. A fakiti mai ɗaukuwa, maye gurbin layi na farko da babban fayil ɗin da aka cire. Idan akwai fayil mai gudana mai suna ɗaya a `~/.local/bin`, tabbatar da asalinsa kafin ka maye gurbinsa.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Don dakatar da timer, gudanar `systemctl --user disable --now vaultcenter-rotate.timer`. Kashe manufar kowane maɓalli ma don dakatar da gudanarwa ta tebur. Timer da aka rarraba yana ɗauka cewa babban fayil ɗin bayanai na asali a Linux ake amfani da shi.

Duba kuma [zaman AWS na wucin gadi](temporary-sessions.md), [ƙarfin kowane mai samarwa](providers.md) da [iyakokin tsaro](security.md).
