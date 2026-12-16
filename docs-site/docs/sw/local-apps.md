---
title: Programu za ndani
---

# Programu za ndani kwenye Linux

Faili ya hiari `vaultcenter-app` huwasha programu zilizounganishwa na miradi ya uundaji ya hazina ya ndani. Ukaguzi hufanywa na mmiliki wa hazina kwenye terminali. Ruhusa hii ni huru kutoka kwa idhini za amri za MCP na haiongezi zana kwenye seva ya MCP.

## Kabla ya kutumia {#antes-de-usar}

Tumia tu kwenye kipindi cha kibinafsi na kwa kiambatanishi ambacho umekagua msimbo wake. Kila kiambatanishi ni programu ya Python ya ndani. Hupokea thamani za vigeu kupitia mazingira. Msimbo wa programu na michakato yake midogo inaweza kufikia vitambulisho. Chagua majina yanayohitajika tu na uondoe vigeu kutoka kwenye mazingira ya michakato midogo isiyovitumia. Mchakato wowote wa mtumiaji yuleyule unaoweza kuendesha kizinduzi unaweza kuomba wasifu ulioidhinishwa. Linda pia akaunti hiyo ya mfumo.

Kizinduzi hukagua njia, utambulisho wa folda, viungo, kikalimani, kiambatanishi na faili zilizoorodheshwa kwenye wasifu. Ukaguzi haufunika kiotomatiki vitegemezi vyote wala hauzuii mchakato mwingine wa akaunti ileile kubadilisha faili kwa wakati mmoja. Tumia folda za faragha na uepuke miradi inayoendesha msimbo wa mtu mwingine bila ukaguzi. Utengaji wa mtandao lazima utekelezwe kwenye kikaguzi cha kila mradi. Chaguo `check` hufunga ingizo la kawaida na hutupa matokeo.

## Kuandaa wasifu {#preparar-um-perfil}

Kusanya kwa `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Sakinisha faili hiyo kwenye folda ya kibinafsi iliyolindwa. Unda folda ya faragha kwenye `~/.local/lib/vaultcenter/consumers/` kwa viambatanishi vyako. Kila faili lazima iwe na ruhusa `0600` au `0700`. Python ya mfumo huendesha faili kwa `-I -B`. Hakuna kikalimani cha amri kati ya kizinduzi na kiambatanishi.

Hifadhi mpango kwenye JSON ya faragha, nje ya hazina ya msimbo. Tumia njia kamili halisi. Mfano unadhania kwamba mradi tayari umesajiliwa kwenye mazingira ya `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Sehemu ya `names` ikikosekana au kuwa tupu, viungo vyote vinajumuishwa. Sehemu ya `source` inaonyesha faili inayotumika kwa ulinganisho wa awali. Kwa `forward` imewashwa, kiambatanishi lazima kihakiki hoja kabla ya kuzitumia. Usikubali kamwe programu holela, amri ya shell, folda ya programu-jalizi wala faili ya usanidi iliyochaguliwa na mwombaji. Usiweke vitambulisho kwenye hoja.

## Kukagua na kuidhinisha {#conferir-e-autorizar}

Kwenye idhini ya ndani, andika `ATIVAR` na utumie nenosiri la VaultCenter. Uandishi umefichwa. Unaweza kujaribu hadi mara tatu kwa kila ukaguzi au kubonyeza Enter ukiwa na sehemu tupu ili kughairi.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Chaguo `--compare` hukagua thamani zilizounganishwa kwenye hazina na kwenye faili asili kabla ya kusajili idhini. Tofauti yoyote hughairi kundi. Jaribio muhimu linapaswa kufungua kipakiaji cha programu kwa nakala ya faragha ya usanidi bila mistari iliyohamishwa. Kagua matokeo kabla ya kuondoa mistari hiyo kwenye faili asili. Hifadhi nakala iliyosimbwa na urudie jaribio baada ya mabadiliko.

Ili kujumuisha wasifu wa matumizi ya kawaida, kagua mpango uleule na uidhinishe bila `--checks-only`. Muda wa chaguo-msingi ni saa 24. Chaguo wazi `--until-revoked` huweka wasifu ukiwa umeidhinishwa hadi ubatilishwe au viungo vibadilike. Baada ya kusafisha faili, acha `--compare` unaposasisha. Mabadiliko kwenye faili iliyofungwa huzuia utekelezaji hadi ukaguzi mpya.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Kubatilisha kunaathiri utekelezaji mpya. Michakato iliyopo inaweza kuendelea na vitambulisho vya awali hadi ianzishwe upya. Wasifu haubebwi kwenye nakala inayohamishika ya hazina. Hifadhi mpango na viambatanishi kando na ukague ruhusa unaporejesha usakinishaji.

## Kuongeza vitambulisho baada ya uhamishaji {#acrescentar-identificadores-depois-da-migracao}

Kitambulisho cha umma kinapokuwa na maandishi yaleyale na kitambulisho cha majaribio, weka marejeleo tofauti. Hivyo, kubadilisha kitambulisho hakubadilishi kitambulisho cha umma. Andaa mpango wenye wasifu wote wa mradi mmoja, folda ileile na faili chanzo ileile. Tumia `review` kabla ya `approve` kwa chaguo `--add-id=EXAMPLE_CLIENT_ID`. Chaguo linaweza kurudiwa kwa majina yanayoishia na `_CLIENT_ID` au `_ACCESS_KEY_ID`. Kila kigeu hupata marejeleo yake kwenye `/local/<projeto>/dev/`.

Ukaguzi unaonyesha majina na mahali yanapokwenda. Faili lazima ibaki sawa hadi uthibitisho. Marekebisho mapya ya mradi hubatilisha idhini za awali na kusajili wasifu ulioidhinishwa tu. Shughuli haiondoi mistari kwenye faili chanzo. Rudia majaribio kwa usanidi safi kabla ya kuhariri faili. Sasisha faharasa na nakala baada ya mabadiliko.
