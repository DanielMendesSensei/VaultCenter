---
title: Mbongwana ya fungola mpe mayebisi
---

# Mbongwana ya fungola mpe mayebisi na esika ya kobomba bafungola

Kobongisa etikaka bafungola oyo ezali já. **Kobongola ya otomatikɛ moko te ebandi.** VaultCenter emonisaka mbula ya bafungola ya local mpe epesaka nzela ya kopona politique mpo na référence moko na moko. Kokangana na Parameter Store, na yango moko, epesi ndingisa ya kobimisa to kolongola bilembo te.

## Landa ntango ya kosila {#acompanhar-vencimentos}

1. Fungolá **Esika ya kobomba bafungola → Bafungola → Mbongwana ya fungola mpe mayebisi** na fungola oyo olingi. Talá nzela, kopi mpe baapp ekangani.
2. Bandisá manaka mpe salelá bokundoli mpo na bilembo oyo ba service ya libanda ebimisi. Pesá ntango ya mikolo 1 kino 365 mpe mokolo ya kokebisa ya moke koleka ntango yango. Okoki mpe kopesa ntango ya kosila ya kopi ya sikoyo na mopesi.
3. Talá botali, komá mot de passe ya local mpe ndimá ndimisi ya natif. Lisolo ya politique emonisi makambo 50 ya sika na dati, ebimeli mpe bakopi. Lisolo ya ntalo ezali na bokabwani.

Mayebisi oyo ekoya etalelaka ntango ya liboso ekoya kati na mbula ya kopi ya local mpe dati oyo epesami. Kotánga mbula ebandaka na kokoma ya local, oyo ekoki kosalema nsima ya kobimisa. Ntango ya kosila oyo epesami ezali kino suka ya mokolo na fuseau ya local mpe esilaka ntango kopi ebongwani. Zelá mokolo ya suka te mpo na kobongola elembo oyo ekoki kosila noki. Ecran elakisi mpe ba référence oyo ezali na politique te uta mikolo 83, na botali na mikolo 90. Ezali mayebisi ya mbula, kolongola to kobongola ntalo te.

## Salá sekele ya kosalela ya kati {#gerar-um-segredo-de-uso-interno}

Salelá **Salá sekele ya sika ya kati** kaka soki bisika nyonso ya boyokani etángi référence moko mpe okoki kobandisa yango lisusu na ndenge ya kobongisana. Eteni ya suka ya nzela esengeli kozala `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` to `landing_bff_service_token`. Nkombo ezali kaka filtre ya liboso. Talá mosala mpe ndenge oyo programɛ esɛngi.

Option esalaka bytes 32 ya mbalakaka oyo emonisami na bilembo 64 ya hexadécimal. Kofre etalaka kopi ya sikoyo, ekomaka oyo ekoki kozwa esika, etángaka mpe etalaka ntalo na kati ya mosala moko. Libunga ekangaka kokoma. Botali ezali na misala, mabele ya mosala mpe ba variable ekangani. Mbongwana na kopi to na baliyanganisi esɛngi botali ya sika. Mpo na kobongola noki, salelá **Bongolá fungola sikoyo** na politique ya kosala oyo endimami já.

**Bandisá lisusu baoyo basalelaka yango.** Ba processus oyo ezali já etikaka environnement ya kala. Botali ya local ebatelaka kokoma, kasi etalaka ba service ya libanda te. Kosalela otomatisation na boyokani oyo endimaka mobembo kati na bakopi te. Mpo na JWT, kobomba mabombi ya ba données, ba webhook, ba base ya données mpe ba mot de passe ya moto mosusu, salelá bokundoli mpe mobembo ya mobimisi.

## OpenAI na compte ya service {#openai-com-conta-de-servico}

Boyokani oyo ezali ya soki olingi mpe esɛngi compte ya service ya sika na mosala ya OpenAI. Poná koleka [federation ya identité](https://developers.openai.com/api/docs/guides/workload-identity-federation) soki esika na yo ekoki kotika elembo ya bokambi ya ntango nyonso. VaultCenter 0.7.0 esalelaka [Admin API](https://developers.openai.com/api/docs/guides/api-keys) mpo na kosala référence ya sika. Endimaka bafungola ya moto moko to oyo ezali já te. Talá ndingisa ya organisation mpe bokangami ya ntango liboso ya kobandisa.

Ndakisa esalelaka ba identifiant ya lokuta mpe epesaka kaka nzela ya kotanga ba modèle. Mpo na application ya solo, talá ba portée oyo esɛngami mpe zongelá `--scope` mpo na ndingisa mosusu moko na moko. Mosala ya compte mpe fungola esengeli kondima `api.model.read`. Tiá elembo ya bokambi na ba argument, bafichier ya mosala to na lisolo te ata mbala moko.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Talá mwango na terminal ya local. Ndimisi na `ATIVAR` mpe mot de passe ya kofre epesaka nzela ya kobimisa ya liboso noki mpe ya kobongola oyo ekoya. Tiá fungola ya bokambi kaka na champ ebombami. Ebombami na kobomba mabombi na installation oyo, libanda ya baliyanganisi, MCP mpe sauvegarde oyo ekoki komema.
2. Client esɛngi ndimisi ya ntango, etalaka mosala, mokonzi mpe etat mpe ekomeka botali na kotánga ba modèle. Botuni yango esalaka inférence te. Mopesi ekoki kotika ba portée na eyano. Talá mpe ndingisa na panneau liboso ya kobongola politique ya nzela.
3. Kangisá `/local/managed/openai/exemplo` na app. Meká commande oyo endimami na mosala moko na moko mpe mabele moko na moko oyo mpenza esalaka na boyokani. Na mobandisi ya local, salelá botali oyo ezwi baliyanganisi nyonso. Mobembo ya liboso ezelaka baliyanganisi moko soko koleka mpe makomi ya litomba na kopi ya sikoyo.
4. Na ntango, VaultCenter ebimisaka, etalaka mpe ekomaka kopi mosusu. Ya liboso etikali kozela. Bandisá ba processus mosusu lisusu liboso ya kosilisa botali. **Commande na ebimeli ya zero mpo na mosala na mabele moko na moko elakisi te ete ba processus nyonso bakendeki.** Botali ya sika ya botali mpe ya baliyanganisi ezali liboso ya kolongola fungola ya liboso oyo VaultCenter esalaki.
5. Ntango ya kosila na mopesi ekobi kosalela soki komputɛr ekangami, réseau ebuki, chaveiro ekangami to mosaleli moko atikali kozela. Poná ntango oyo eleki ntango kati na bambongwana, na esika ebele mpo na botali. Kobimisa mosusu ekosalema te tango kobongola ya liboso ezali kozela.

### Kokanga to kobongisa libunga {#interromper-ou-reconciliar-uma-falha}

Soki mopesi andimi te kobimisa to kolongola, otomatisation ekangaka komeka lisusu mosala yango. Talá na panneau compte ya service mpe nkombo `VaultCenter-<alias>-v<N>`. Eyano ya mobimba te ekoki kolakisa ete fungola esalemi. Yeba kopi nini ezali kosalelama liboso ya kolongola bilembo. Zongelá kobimisa na miso ya moindo ata mbala moko te.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Kokanga esɛngi ndimisi mpe mot de passe. Elongolaka ndingisa ya bokambi ya local mpe etikaka bafungola oyo ebimisami já. Mpo na kobanda lisusu nsima ya kokanga, talá mopesi, salelá alias mosusu mpe bongolá baliyanganisi. Nsima ya kozongisa sauvegarde na installation mosusu, lisolo ebombami na kobomba mabombi etikalaka, kokɔtisa mibeko to bandingisa ya masini ya liboso te.

## Ntango oyo agendateur asalaka {#quando-o-agendador-roda}

Ntango desktop efungwami, agendateur etalaka mibeko ntango ebandi mpe na nsima na miniti 15 nyonso. Fenɛtɛlɛ ekoki kozala ekangami. Chaveiro ya session esengeli kozala. Kokanga application ekangaka agendateur yango. Na Linux, timer ya mosaleli ya soki olingi etalaka ngonga nyonso, ata desktop ekangami. Timer moko te etiami to ebandisami na kobongisa.

Commande `vaultcenter-rotate tick --notify` esalaka misala oyo endimami oyo ntango na yango eleki. **Ekoki kosala bambongwana ya solo.** Ebimeli ezali na motángo kaka. Mayebisi ya soki olingi esalelaka `/usr/bin/notify-send`. Ndenge mibale ya kosala esalelaka ekangi moko mpo na kokanga bokɔlɔngɔ ya mbala moko.

Mpo na kotia timer ya soki olingi na bafichier ya paki RPM to DEB, talá contenu ya ba unité liboso ya kobandisa yango. Na paki oyo ekoki komema, bongolá molɔngɔ ya liboso na folda oyo ebimisami. Soki fichier ya kosala na nkombo moko ezali já na `~/.local/bin`, talá ebandeli liboso ya kobongola yango.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Mpo na kokanga timer, salá `systemctl --user disable --now vaultcenter-rotate.timer`. Kangá mpe politique ya fungola moko na moko mpo na kokanga kosala na desktop. Timer oyo epesami ekanisi ete folda ya makambo ya ebandeli ya Linux ezali.

Tala mpe [ba session ya AWS ya mwa ntango](temporary-sessions.md), [makoki na mopesi moko na moko](providers.md) mpe [bokangami ya libateli](security.md).
