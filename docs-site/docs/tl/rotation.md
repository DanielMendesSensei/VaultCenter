---
title: Pagpapalit at mga alerto
---

# Pagpapalit at mga alerto sa lokal na vault

Pinapanatili ng update ang mga umiiral na key. **Walang awtomatikong pagpapalit na naka-on.** Ipinapakita ng VaultCenter ang edad ng mga lokal na key at hinahayaan kang pumili ng patakaran para sa bawat reference. Ang koneksyon sa Parameter Store, sa sarili nito, ay hindi nagbibigay ng pahintulot na mag-isyu o magbawi ng mga credential.

## Subaybayan ang mga takdang petsa {#acompanhar-vencimentos}

1. Buksan ang **Lokal na vault → Mga key → Pagpapalit at mga alerto** sa gustong key. Suriin ang path, ang bersyon at ang mga naka-link na application.
2. I-on ang iskedyul at gamitin ang paalala para sa mga credential na inisyu ng mga panlabas na serbisyo. Magtakda ng agwat na 1 hanggang 365 araw at paunang abiso na mas maikli kaysa sa agwat. Maaari mo ring ilagay ang petsa ng pag-expire ng kasalukuyang bersyon sa provider.
3. Suriin ang rebisyon, i-type ang lokal na password at aprubahan ang native na kumpirmasyon. Ipinapakita ng talaan ng patakaran ang 50 pinakabagong event na may petsa, resulta at mga bersyon. Hiwalay ang talaan ng mga halaga.

Isinasaalang-alang ng susunod na abiso ang unang takdang petsang darating sa pagitan ng edad ng lokal na bersyon at ng ibinigay na petsa. Nagsisimula ang pagkuwenta ng edad sa lokal na pagsulat, na maaaring nangyari pagkatapos ng pag-isyu. May bisa ang inilagay na petsa ng pag-expire hanggang sa katapusan ng araw sa lokal na time zone at nawawala ito kapag nagbago ang bersyon. Huwag hintayin ang huling araw para magpalit ng credential na maaaring mag-expire nang mas maaga. Binibigyang-senyales din ng screen ang mga reference na walang patakaran mula 83 araw, na may pagsusuri sa 90 araw. Abiso lang ito tungkol sa edad, walang pagbura o pagbabago ng mga halaga.

## Gumawa ng secret para sa panloob na gamit {#gerar-um-segredo-de-uso-interno}

Gamitin ang **Gumawa ng bagong panloob na secret** kung ang lahat ng panig ng integration ay nagbabasa ng parehong reference at kaya mong i-restart ang mga ito nang magkakoordina. Dapat `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` o `landing_bff_service_token` ang huling bahagi ng path. Panimulang filter lang ang pangalan. Suriin ang layunin at ang format na hinihingi ng programa.

Gumagawa ang opsyon ng 32 random na byte na kinakatawan ng 64 hexadecimal na character. Pinapatunayan ng vault ang kasalukuyang bersyon, isinusulat ang kandidato, binabasa at sinusuri ang halaga sa loob ng iisang transaksyon. Kinakansela ng error ang pagsulat. Kasama sa pagsusuri ang mga naka-link na proyekto, kapaligiran at variable. Nangangailangan ng bagong pagsusuri ang mga pagbabago sa bersyon o sa mga link. Para pabilisin ang pagpapalit, gamitin ang **Palitan ngayon** sa patakaran ng paggawa na naaprubahan na.

**I-restart ang mga gumagamit.** Pinananatili ng mga umiiral na process ang lumang environment. Pinoprotektahan ng lokal na pagsusuri ang pagsulat, pero hindi nito sinusubok ang mga panlabas na serbisyo. Iwasang i-automate ang integration na hindi kayang tumanggap ng paglipat sa pagitan ng mga bersyon. Para sa JWT, data encryption, webhook, database at mga password ng ibang tao, gumamit ng mga paalala at ng pamamaraan ng nag-isyu.

## OpenAI gamit ang service account {#openai-com-conta-de-servico}

Opsyonal ang integration na ito at nangangailangan ng nakalaang service account sa isang proyekto ng OpenAI. Mas mainam ang [identity federation](https://developers.openai.com/api/docs/guides/workload-identity-federation) kapag kaya ng kapaligiran mong hindi gumamit ng permanenteng administrative credential. Gumagamit ang VaultCenter 0.7.0 ng [Admin API](https://developers.openai.com/api/docs/guides/api-keys) para gumawa ng bagong reference. Hindi nito ginagamit ang mga personal o umiiral nang key. Suriin ang mga pahintulot ng organisasyon at ang mga limitasyon ng bisa bago i-activate.

Gumagamit ang halimbawa ng mga kathang-isip na identifier at nagbibigay lang ng pagbasa ng mga modelo. Para sa totoong application, suriin ang mga kinakailangang scope at ulitin ang `--scope` para sa bawat karagdagang pahintulot. Dapat payagan ng role ng account at ng key ang `api.model.read`. Huwag kailanman ilagay ang administrative credential sa mga argumento, file ng proyekto o chat.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Suriin ang plano sa lokal na terminal. Ang pag-apruba gamit ang `ATIVAR` at ang password ng vault ay nagpapahintulot sa unang pag-isyu agad at sa mga susunod na pagpapalit. Ilagay ang administrative key sa nakatagong field lang. Nananatili itong naka-encrypt sa installation na ito, sa labas ng mga link, ng MCP at ng portable na backup.
2. Humihingi ang client ng kumpirmasyon ng bisa, sinusuri ang proyekto, ang may-ari at ang estado, at sinusubok ang authentication sa pamamagitan ng pag-lista ng mga modelo. Hindi nagpapatakbo ng inference ang query na iyon. Maaaring hindi isama ng provider ang mga scope sa sagot. Suriin din ang mga pahintulot sa dashboard bago baguhin ang patakaran ng access.
3. I-link ang `/local/managed/openai/exemplo` sa app. Subukan ang awtorisadong command sa bawat proyekto at kapaligirang talagang gumagamit ng integration. Sa lokal na launcher, gumamit ng pagsusuring tumatanggap ng lahat ng link. Naghihintay ang unang cycle ng kahit isang link at ng mga tala ng tagumpay para sa kasalukuyang bersyon.
4. Sa takdang petsa, nag-iisyu, nagpapatunay at nagsusulat ang VaultCenter ng isa pang bersyon. Nakabinbin ang nauna. I-restart ang iba pang process bago tapusin ang mga pagsusuri. **Hindi pinatutunayan ng command na zero ang exit sa bawat proyekto at kapaligiran na lumipat na ang lahat ng process.** Bago ang eksklusibong pagbawi sa naunang key na ginawa ng VaultCenter, may bagong pagsusuri ng authentication at ng mga link.
5. Nananatiling may bisa ang pag-expire sa provider kung nakapatay ang computer, nabigo ang network, naka-lock ang keyring o may gumagamit na nakabinbin. Pumili ng bisang mas mahaba kaysa sa agwat, na may sapat na palugit para sa mga pagsubok. Walang ibang pag-isyu hangga't nakabinbin ang naunang pagpapalit.

### Itigil o ayusin ang pagkabigo {#interromper-ou-reconciliar-uma-falha}

Kung hindi makumpirma ng provider ang pag-isyu o pagbura, ihihinto ng automation ang mga bagong pagsubok sa operasyong iyon. Suriin sa dashboard ang service account at ang pangalang `VaultCenter-<alias>-v<N>`. Ang hindi kumpletong sagot ay maaaring nangangahulugang may nagawang key. Tukuyin kung aling bersyon ang ginagamit bago bawiin ang mga credential. Huwag kailanman ulitin nang pikit-mata ang pag-isyu.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Nangangailangan ng kumpirmasyon at password ang pag-disable. Inaalis nito ang lokal na administrative na pahintulot at pinapanatili ang mga key na naisyu na. Para magsimulang muli pagkatapos ng pag-disable, suriin ang provider, gumamit ng ibang alias at ilipat ang mga link. Pagkatapos magbawi ng backup sa ibang installation, nananatiling available ang naka-encrypt na talaan nang hindi ini-import ang mga patakaran o pahintulot ng naunang makina.

## Kailan tumatakbo ang scheduler {#quando-o-agendador-roda}

Kapag bukas ang desktop, sinusuri ng scheduler ang mga patakaran sa pagsisimula at pagkatapos ay kada 15 minuto. Maaaring naka-lock ang window. Dapat available ang keyring ng session. Itinitigil ng pagsasara ng application ang scheduler na ito. Sa Linux, sinusuri ng opsyonal na timer ng user kada oras, kahit nakasara ang desktop. Walang timer na ini-install o ino-on ng update.

Pinoproseso ng command na `vaultcenter-rotate tick --notify` ang mga awtorisadong aksyong lumampas na sa takdang petsa. **Maaari itong magsagawa ng mga totoong pagpapalit.** Mga bilang lang ang laman ng output. Gumagamit ng `/usr/bin/notify-send` ang mga opsyonal na notification. Gumagamit ng iisang lock ang dalawang paraan ng pagpapatakbo para maiwasan ang magkasabay na cycle.

Para i-install ang opsyonal na timer gamit ang mga file ng RPM o DEB package, suriin ang nilalaman ng mga unit bago i-enable ang mga ito. Sa portable na package, palitan ang unang linya ng na-extract na folder. Kung may executable nang may parehong pangalan sa `~/.local/bin`, suriin ang pinagmulan bago ito palitan.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Para ihinto ang timer, patakbuhin ang `systemctl --user disable --now vaultcenter-rotate.timer`. I-disable din ang patakaran ng bawat key para ihinto ang pagpapatakbo sa pamamagitan ng desktop. Ipinapalagay ng ipinamamahaging timer ang default na folder ng data sa Linux.

Tingnan din ang [mga pansamantalang AWS session](temporary-sessions.md), ang [mga kakayahan ayon sa provider](providers.md) at ang [mga limitasyon sa seguridad](security.md).
