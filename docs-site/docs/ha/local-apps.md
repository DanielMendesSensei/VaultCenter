---
title: Shirye-shiryen gida
---

# Shirye-shiryen gida a Linux

Binary na zaɓi `vaultcenter-app` yana fara shirye-shiryen da aka haɗa da ayyukan ci gaba na ma'ajiyar gida. Mai ma'ajiya ne yake duba a tasha. Wannan izini yana zaman kansa daga amincewar umarni na MCP kuma ba ya ƙara kayan aiki a sabar MCP.

## Kafin amfani {#antes-de-usar}

Yi amfani da shi a zaman kai kaɗai kuma da adafta da ka duba lambarsa. Kowane adafta shirin Python ne na gida. Yana karɓar ƙimomin masu canji a muhalli. Lambar manhajar da tsarin ɗa za su iya samun damar shaidar shiga. Zaɓi sunayen da ake buƙata kaɗai kuma cire masu canji daga muhallin ƙananan tsare-tsaren da ba sa amfani da su. Duk wani tsari na mai amfani ɗaya wanda zai iya gudanar da mai ƙaddamarwa zai iya neman bayanin martaba da aka ba izini. Kare wannan asusun tsarin ma.

Mai ƙaddamarwa yana tabbatar da hanya, asalin babban fayil, haɗe-haɗe, mai fassara, adafta da fayilolin da aka lissafa a bayanin martaba. Tabbatarwar ba ta rufe dukkan dogaro ta atomatik ba kuma ba ta hana wani tsari na asusu ɗaya musanya fayiloli a lokaci guda. Yi amfani da manyan fayiloli na sirri kuma ka guji ayyukan da suke gudanar da lambar wasu ba tare da dubawa ba. Dole a aiwatar da keɓewar hanyar sadarwa a mai tabbatarwa na kowane aiki. Zaɓin `check` yana rufe shigarwar asali kuma yana watsar da fitarwa.

## Shirya bayanin martaba {#preparar-um-perfil}

Haɗa da `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Shigar da binary a babban fayil na kai mai kariya. Ƙirƙiri babban fayil na sirri a `~/.local/lib/vaultcenter/consumers/` don adaftanka. Kowane fayil dole ya kasance da izinin `0600` ko `0700`. Python na tsarin yana gudanar da fayil da `-I -B`. Babu mai fassarar umarni tsakanin mai ƙaddamarwa da adafta.

Ajiye shirin a JSON na sirri, a wajen wurin ajiyar lamba. Yi amfani da cikakkun hanyoyi na gaske. Misalin yana ɗauka cewa an riga an yi wa aikin rajista a muhallin `dev`.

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

Idan filin `names` ba ya nan ko babu komai, yana ƙunshe da dukkan haɗe-haɗe. Filin `source` yana nuna fayil ɗin da ake amfani da shi a kwatancen farko. Idan `forward` a kunne yake, dole adafta ya tabbatar da hujjoji kafin ya yi amfani da su. Kada ka taɓa karɓar shirin son rai, umarnin shell, babban fayil na plugins ko fayil na saiti da mai kira ya zaɓa. Kada ka saka shaidar shiga a hujjoji.

## Duba da ba da izini {#conferir-e-autorizar}

A amincewar gida, rubuta `ATIVAR` ka yi amfani da kalmar sirrin VaultCenter. Rubutun yana ɓoye. Za ka iya gwadawa har sau uku ga kowace bita ko ka danna Enter da filin babu komai don soke.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Zaɓin `--compare` yana tabbatar da ƙimomin da aka haɗa a ma'ajiya da a fayil ɗin asali kafin ya rubuta izini. Bambanci yana soke rukunin. Gwaji mai amfani dole ya buɗe mai ɗaukar manhajar da kwafin sirri na saitin ba tare da layukan da aka ƙaura ba. Duba sakamakon kafin ka cire waɗannan layuka daga asali. Ajiye kwafi da aka ɓoye ka maimaita gwajin bayan canji.

Don saka bayanan martaba na amfani na yau da kullun, duba shirin ɗaya ka amince ba tare da `--checks-only` ba. Wa'adin asali shi ne awa 24. Zaɓin bayyananne `--until-revoked` yana riƙe bayanan martaba da aka ba izini har sai an soke ko haɗe-haɗe sun canza. Bayan tsabtace fayiloli, bar `--compare` lokacin sabuntawa. Canji a fayil da aka kafa yana hana gudanarwa har sai an yi sabuwar bita.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Sokewa tana shafar sabbin gudanarwa. Tsare-tsaren da ke akwai za su iya ci gaba da shaidar shiga ta baya har sai an sake farawa. Bayanan martaba ba sa tafiya a kwafin ma'ajiya mai ɗaukuwa. Ajiye shirin da adaftoci daban ka duba izini lokacin da kake dawo da shigarwa.

## Ƙara masu ganowa bayan ƙaura {#acrescentar-identificadores-depois-da-migracao}

Idan mai ganowa na jama'a yana da rubutu iri ɗaya da shaidar gwaji, kiyaye nassoshi daban-daban. Ta haka, canza shaidar ba ya canza mai ganowa. Shirya tsari mai dukkan bayanan martaba na aiki ɗaya, babban fayil ɗaya da fayil na asali ɗaya. Yi amfani da `review` kafin `approve` da zaɓin `--add-id=EXAMPLE_CLIENT_ID`. Ana iya maimaita zaɓin don sunayen da suke ƙarewa da `_CLIENT_ID` ko `_ACCESS_KEY_ID`. Kowane mai canji yana samun nassi nasa a `/local/<projeto>/dev/`.

Bitar tana nuna sunaye da makoma. Dole fayil ya kasance iri ɗaya har zuwa tabbatarwa. Sabuwar bitar aikin tana ɓata izinin da suka gabata kuma tana rubuta bayanan martaba da aka amince kaɗai. Aikin ba ya cire layuka daga fayil na asali. Maimaita gwaje-gwaje da saiti mai tsabta kafin ka gyara fayil ɗin. Sabunta manifest da kwafi bayan canji.
