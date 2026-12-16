---
title: Wakilai da MCP
---

# VaultCenter ga wakilai ta MCP

Sabar tana magana da [MCP ta stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Kana tabbatar da sarari, aiki, muhalli kuma, idan ya zama dole, aiki ɗaya tilo a saitin abokin ciniki. AI za ta iya neman canje-canje a haɗe-haɗe. Amincewa tana faruwa a manhajar. Kada ka taɓa aika shaidar shiga ta hira.

[Sauya maɓalli](rotation.md) da [zaman STS](temporary-sessions.md) suna buƙatar amincewa ta gida a wajen MCP. Wakili ba zai iya saita jadawali, bayar da zaman AWS ko karɓar maɓallin gudanarwa ba. Aikin da aka ba izini tun da farko yana amfani da sigar da ke aiki a gudanarwa ta gaba. Duba shirin da dogaronsa kafin ka ba da wannan damar.

## Amfani da ayyukan gida da yawa da saiti ɗaya {#usar-varios-projetos-locais-com-uma-configuracao}

Idan abokin ciniki yana fara tsarin MCP a babban fayil ɗin aikin, yi rajistar sabar da `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Wannan yanayin yana amfani da ma'ajiyar gida kaɗai, a muhallin `dev`, ba tare da gudanar da umarni ba. Sabar tana ƙin `-w`, `-p`, wani muhalli da ayyuka bayan `--`.

Ajiye taswirar a babban fayil na sirri wajen wuraren ajiyar lamba. A Unix, fayil ɗin dole ya zama na mai amfaninka, ya kasance da izinin `0600` kuma ya zama fayil na yau da kullun ba tare da hanyoyin haɗi ba. Yi amfani da cikakkun hanyoyi na gaskiya, kamar na `pwd -P`, da mai ganowa na musamman ga kowane babban fayil. Saka tushen da kake so ka ba izini kaɗai. Iyakar fayil ita ce 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

A abokan ciniki masu sashen `mcpServers`, saitin yana kama da haka.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

Tsarin yana zaɓar tushen mafi takamaiman a farawa. A misalin, `editor/api/src` yana amfani da `editor-api`, `editor/docs` yana amfani da `editor`, `editor-old` kuma yana wajen taswirar. Idan babu daidaituwa, MCP yana haɗuwa da jerin kayan aiki mara komai, ba tare da buɗe kundin bayanai ba. Babu fayil a cikin wurin ajiyar lamba da yake zaɓar iyaka. Wakili ba zai iya canza shi ta hujjoji ba. Rajista mai asali iri ɗaya a wani babban fayil yana katse haɗin.

A asali, kowace shigarwa tana haɗa da ƙananan manyan fayilolinta. Yi amfani da `"exact": true` a manyan fayilolin da suke tara ayyuka masu zaman kansu. A misalin, `site` an ba izini, `site/cliente` kuma ba shi da kayan aiki, ko da akwai tushe mafi faɗi a taswirar. Shigarwa bayyananniya mafi zurfi tana ci gaba da aiki. Idan aka cire babban fayil, sauran hanyoyi suna nan. Cire tsohuwar shigarwa don hana hanyar sake amfani.

Iyakar tana bin babban fayil ɗin tsarin a farawa. Idan ka canza aiki ko ka gyara taswirar, ƙare tsarin ka sake haɗawa. Idan abokin ciniki koyaushe yana farawa a babban fayil tabbatacce ko yana sake amfani da tsari ɗaya tsakanin ayyuka, yi amfani da mai zaɓe na gida ko ka saita sabar bayyananniya ga kowane aiki.

### Zaɓi aiki a kowace buƙata a Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

A abokin ciniki ba tare da babban fayil na aiki da za a amince da shi ba, kamar Claude Desktop, yi amfani da waɗannan hujjoji maimakon na baya.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Mai zaɓen yana yin watsi da babban fayil na yanzu. Ga kowace buƙatar ƙirƙira, rajistar maɓalli, shigowa ko haɗi, VaultCenter yana buɗe jerin ayyuka na gida ta `/usr/bin/zenity`. Duba aikin da babban fayil. Zaɓar makoma yana sanya buƙatar a layi kaɗai. Amincewa tana nan a manhajar. Soke, barin taga a buɗe na daƙiƙa 45 ko ƙoƙari ba tare da hanyar sadarwa ta zane ba yana katse buƙatar.

Abokin ciniki yana karɓar mai ganowa, yanayi da wa'adi. Kati yana nuna adadin bayan amincewa. Taswirar da haɗe-haɗe ba su cikin amsar. Binciken yana karɓar sabbin masu ganowa 50 kaɗai da haɗin ɗaya ya bayar. Sake haɗawa yana ƙare wannan bincike. Babu bincike na gabaɗaya, buƙatar samun dama ta kai ko gudanar da ayyuka a wannan yanayin.

## MCP App da dubawa a rukuni {#widget-e-revisao-em-lote}

Tun sigar 0.5.0, VaultCenter yana ƙunshe da [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) a sabar gida: kati na dubawa da ke bayyana cikin hira. A sigogin da suka gabata ana kiransa widget. Albarkatun `ui://vaultcenter/review.html` yana amfani da yarjejeniyar MCP Apps kuma yana karɓar gadar widget ta OpenAI, don haka kati ɗaya yana yi wa Claude da Codex hidima. Yana aiki ba tare da sabar HTTP, rami ko asusun gajimare ba. Nunawa ya dogara da abokin ciniki da sigar: a tasha, buƙatar tana bayyana a matsayin rubutu. Saitin gida na `stdio` dole ne ya kasance a kwamfutar da ke da ma'ajiya. Ba ya haɗa hira ta nesa da kwamfutar.

Kati yana amfani da launuka, rubutu da gumakan manhajar kuma yana bin jigon haske ko duhu na abokin ciniki. Yana nuna yanayin buƙata, wa'adi da adadin da aka amince, ba sunayen masu canji, hanyoyi ko ƙimomi ba.

![Katin MCP App da buƙatar ƙirƙira mai jira da maɓallin Duba a wannan kwamfuta](../assets/images/review-widget.png)

1. Nemi shigowa ta aiki ko haɗin nassi da ke akwai. Buƙatar tana ƙarewa cikin mintuna 15. Nuna wa AI VaultCenter ka ce kada ta buɗe fayil ɗin ko ta nuna abin da ke ciki.
2. A kati, danna **Duba a wannan kwamfuta**. Idan abokin ciniki yana nuna rubutu kaɗai, nemi a kira `vaultcenter_review` da mai ganowar buƙatar ko buɗe **Ma'ajiyar sirri ta na'ura → Buƙatun AI → Duba rukuni**. Buɗe ma'ajiya a taga ta asali. Duba aikin da aka haskaka da sauran buƙatun da aka haɗa.
3. Dubawar tana tara ayyukan gida daban-daban har 20 a `dev`. Ga kowace shigowa, manhajar tana gwada `.env` na tushe kuma, idan babu shi, fayil ɗaya mai ƙarewa da `.env`. Idan akwai shakka, zaɓi fayil a manhajar. Yi amfani da **Zaɓi shawarwari** ka duba sunayen. Haɗi mai nassi bayyananne yana buƙatar ka yi alama a akwatin aiki ko mai canji. Don zaɓar wani nassi daban ko neman maɓallai iri ɗaya a ma'ajiya, yi amfani da dubawa ta ɗaiɗaiku.
4. Danna **Bincike**, duba ayyukan da za su fita, fayiloli da makoma. Yi alama a tabbatarwa, rubuta kalmar sirri ta gida ka zaɓi **Amince da rukuni**. Duba maganganun tsarin. Aikin yana tsayawa a gazawar rubutu ta farko kuma yana kiyaye abin da aka riga aka amince. Buƙatun da ba a zaɓa ba suna nan a layi har sai an biya su ko su ƙare.
5. Sabunta kati don bincika wannan buƙatar. Kayan aikin `vaultcenter_review_status` yana mayar da mai ganowa, yanayi, wa'adi da adadin da aka amince kaɗai. Binciken gabaɗaya `vaultcenter_request_status` na tabbataccen aiki zai iya mayar da sunaye da nassoshin da aka amince ma. Babu ɗayan waɗannan kayan aikin da yake bayar da ƙimomi ko ba da izini ga umarni.

![Dubawa a manhaja da aikin ƙirƙira ɗaya cikin uku da aka zaɓa](../assets/images/review-batch.png)

### Shigarwa a abokan ciniki na gida {#instalar-nos-clientes-locais}

- **Codex da Claude Code** za su iya amfani da taswirar babban fayil da aka bayyana a sama. Sake fara tsarin MCP bayan sabunta binaries. Don buɗewa ta atomatik, shigar da `vaultcenter` da `vaultcenter-desktop` na sigar ɗaya a babban fayil mai amana ɗaya.
- **Claude Desktop** yana nuna kati da saitin `mcpServers` da mai zaɓen Linux na sama. A Linux, fayil ɗin shi ne `~/.config/Claude/claude_desktop_config.json`. Yana iya ɗauke da sirran wasu sabobi, don haka ka gyara da kanka kada ka liƙa abin da ke ciki a hira. Idan abokin ciniki ya sake fara haɗin, bi buƙatun da suka gabata kai tsaye a VaultCenter.
- **ChatGPT Desktop da Codex** masu goyon bayan [plugin na gida](https://developers.openai.com/plugins/deploy/desktop-only) suna amfani da fakitin `vaultcenter-widget` na shafin sigogi, wanda ke kawo MCP App a matsayin plugin. Yana neman aikin ta Zenity a kowace buƙata. Fara ƙirƙirar taswira a `~/.config/vaultcenter/projects.json` da izinin `0600` ka tabbatar da fakitin ta `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Sake buɗe abokin ciniki ka tabbatar plugin yana kunne. Idan akwai sabar ga kowane babban fayil, zaɓi ɗaya kaɗai don aika kowace buƙata. Fakitin yana ɗauke da binaries da saitunan plugin na jama'a. Kiyaye taswira ta sirri a wajensa. Shigar da sabon fakiti a kowace sigar. Don ƙirƙirar fakitin daga lamba, haɗa fayilolin biyu masu gudana bisa [jagorar haɗawa](install.md#compilar) ka gudanar `bash scripts/package-widget.sh` da sabon babban fayil, a wajen wurin ajiyar lamba.

## Haɗa aikin gida {#conectar-um-projeto-local}

Yi rajistar aiki da muhalli a manhajar ko ka gudanar `vaultcenter -p editor -e dev init` a babban fayil ɗin aikin. Saita abokin ciniki na MCP da cikakkiyar hanyar binary da aka shigar. Misalin yana amfani da ma'ajiyar gida ta asali, ba tare da samun damar aiki ba.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Yi amfani da mai amfani da kundin bayanai ɗaya da manhajar. Don sararin AWS da aka riga aka yi wa rajista, saka `"-w", "equipe"` kafin `"-p"`. Ƙirƙiri saiti ɗaya ga kowane aiki da muhalli.

## Amince da buƙata {#aprovar-um-pedido}

Misali, nemi AI ta ƙirƙiri `JWT_SECRET` ta VaultCenter ta jira amincewarka. Ga shaidar shiga da wani sabis ya bayar, nemi ta nemi rajistar mai canji da suna.

1. AI tana karɓar mai ganowa, yanayin buƙata da wa'adi a daƙiƙoƙin Unix. Buƙatar na iya zuwa a lokacin da manhajar a rufe take.
2. Buɗe sararin da ya dace a manhajar, shiga **Buƙatun AI** ka duba aiki, aikin, babban fayil, muhalli da haɗe-haɗe. Don ƙi, yi amfani da **Ƙi**.
3. Don adana shaidar waje, rubuta ƙimar a filin kariya na manhajar. Don shigowa, zaɓi fayil a cikin aikin ka zaɓi masu canji a samfoti. Don haɗi, zaɓi maɓalli da ke akwai ko ka duba nassin da aka ba da shawara.
4. Duba makoma ka tabbatar da amincewa da kalmar sirrinka da maganar tsarin. AI za ta iya bincika rasidin da mai ganowa. Binciken buƙatar da aka amince a zaman tabbataccen aiki kaɗai yake ɗauke da sunaye da hanyoyin haɗe-haɗen da aka ba izini.

| Kayan aiki | Misalin shigarwa | Tasiri bayan amincewa |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Yana ƙirƙirar bytes 32 bazuwar a VaultCenter, yana adana a matsayin haruffan hexadecimal 64 kuma yana haɗa mai canjin. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Yana adanawa da haɗa ƙimar da ka shigar a manhajar. |
| `vaultcenter_import` | `{}` | Yana shigowa da haɗa zaɓin da aka yi a manhajar. Wakili ba ya bayar da hanyar fayil kuma ba ya karɓar samfoti. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Yana haɗa maɓalli na sarari ɗaya. AI za ta iya ba da shawarar nassi da aka sani, misali `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Yana bincika buƙata a sarari, aiki da muhalli ɗaya. Ba ya amincewa kuma ba ya sabunta buƙatar. |

Don ƙirƙira, adana ko haɗa maɓalli, zaɓi sunan mai canji da ba a yi amfani da shi ba a muhalli. Shigowa tana kiyaye haɗe-haɗen da ke akwai kuma tana ba da damar sake amfani da nassoshi masu ƙima ɗaya. A ma'ajiyar gida, samfoti yana kwatanta har maɓallai 60 don ba da shawarar masu maimaituwa. A sararin AWS, samfoti ba ya zagaye ma'ajiya don neman ƙimomi iri ɗaya.

A allon da ke ƙasa, mai canji na farko yana sake amfani da maɓalli da ke akwai, na biyu yana ƙirƙirar maɓalli, na uku kuma yana wajen shigowar. Abokin ciniki na MCP yana karɓar haɗe-haɗen biyu da aka zaɓa kaɗai bayan amincewa.

![Samfotin shigowa a manhaja da aikin ƙirƙira da ƙimomi a ɓoye](../assets/images/pedidos-da-ia.png)

Buƙata za ta iya zama mai jira (`pending`), mai gudana (`processing`), an amince (`approved`), an ƙi (`rejected`), ta ƙare (`expired`), ta tsufa (`stale`) ko ta gaza (`failed`). Buƙatun da ke jira suna ƙarewa cikin mintuna 15. Iyaka ita ce buƙatu 50 a buɗe ga kowane sarari. Rasidin yana nan har awa 24 bayan ƙirƙira. Idan an sami gazawa, duba ma'ajiya kafin ka maimaita aikin.

Canza haɗe-haɗe yana soke izinin umarni a wannan muhalli. Sake fara sabar MCP don aiki da sabon bita. Zaman da ya gabata na iya bincika rasidin da mai ganowa. Buƙatun ba sa ba da damar karanta ƙimomi, amincewa, jera maɓallai, zaɓar fayiloli ko rubuta ƙimomin da yarjejeniyar ta karɓa.

## Gwada da bayanan ƙirƙira {#testar-com-dados-ficticios}

Shigar da [CLI](cli.md), gudanar `vaultcenter demo` sau ɗaya ka yi rajistar sabar gida a abokin ciniki na MCP. Misalin da ke ƙasa yana amfani da tsarin abokan ciniki masu sashen `mcpServers`. Yi amfani da cikakkiyar hanyar shigarwa mai amana ta binary.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Nemi wakili ya kira `vaultcenter_status`. Demo yana farawa da mai canji ɗaya. Gudanar `vaultcenter -w demo save /demo/shared/openai --expected-version 1` a sabon bayanin martaba na demo don kwaikwayon canji. Binciken na gaba yana gano nassin da ya tsufa. `vaultcenter_run` yana sabunta sigar ƙirƙira. Kayan aikin layin amincewa biyar suna bayyana a sararin gida ko AWS kaɗai.

## Sauran kayan aiki {#outras-ferramentas}

| Kayan aiki | Shigarwa | Tasiri |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Yana mayar da `ok`, adadi da sunayen masu canji da suka ɓace ko suka tsufa. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Yana rubuta buƙata mai suna a ayyukan gida. Ba ya ba da dama kuma ba ya aika saƙonni. |
| `vaultcenter_run` | `{}` | Yana bayyana ne kawai idan akwai tabbataccen aiki a saitin. Yana mayar da nasara ko gazawa, ba tare da fitowar tsari ba. |

Yi amfani da masu ganowa kamar `MODEL_KEY` a buƙatu. Tsohon kayan aikin `vaultcenter_request_access` yana ƙirƙirar rubutu a ayyuka kaɗai. Don neman canji da amincewa a manhaja, yi amfani da kayan aikin layi.

## Haɗa aiki {#vincular-uma-tarefa}

Zaɓi shirin mai ɗan gajeren lokaci, ba tare da shigarwa ta hulɗa ba. Duba wurin ajiyar lamba, fayil mai gudana, rubutun da dogaro. Umarnin yana karɓar ƙimomi a muhallinsa, haka kuma duk tsarin ɗa da ya gaje su. Har yanzu zai iya shiga fayiloli da hanyar sadarwa bisa izinin tsarin aiki.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Bayan haka, yi amfani da hujjoji iri ɗaya a saitin sabar.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

A kowace gudanarwa, cibiyar tana tabbatar da bitar aiki, asalin babban fayil, fayil mai gudana da SHA-256 ɗinsa, hujjoji, masu canji da wa'adi. Amincewa tana aiki minti 60 a asali. Saita tazara daga 1 zuwa 1440 da `approve --ttl-minutes 15 -- ...`. Kulle taga ba ya soke izini mai aiki. Sabar tana kafa bita a farawa. Idan haɗe-haɗe sun canza, sake fara MCP ka sake duba izini.

Tsarin yana farawa da muhalli mai tsabta, masu canji da aka ba izini kaɗai kuma, a Unix, `PATH` tabbatacce. Yanayin wakili yana ƙin masu canjin sarrafawa, yana watsar da rafuka uku na tsarin kuma yana iyakance gudanarwa zuwa minti biyar. Wakili yana karɓar sakamako kaɗai. Ana rubuta aikin a kundin bayanai na gida.

Don hana sabbin gudanarwa, gudanar `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Soke ba ya ƙare tsarin da ya riga ya karɓi masu canjin. Canza haɗe-haɗe ma yana ɓata amincewar da suka gabata.

## Iyakar amana {#fronteira-de-confianca}

- Saita sabar a wuri da mai shi yake sarrafawa, wajen wuraren ajiyar lamba na wasu. Yi amfani da tsari ɗaya ga kowane muhalli da asalin AWS mai mafi ƙarancin dama.
- Idan wakili yana da damar tasha, bayanin martaba na AWS ko fayilolin mai amfani ba tare da iyaka ba, zai iya aiki a wajen iyakokin yarjejeniyar. Raba wakili da mai amfani da yake kula da shaidar shiga duk lokacin da wannan ne haɗarin.
- Yi amfani da `vaultcenter_run` da ayyuka masu amana kaɗai. Sabar tana biyan buƙata ɗaya a lokaci ɗaya kuma tana jiran ƙarshen aikin ko iyakar minti biyar.
- Sadarwa tana amfani da saƙon JSON-RPC ɗaya a kowane layi, da iyakar 64 KiB ga kowane saƙon da aka karɓa. Abokin ciniki yana farawa da `initialize` da `notifications/initialized`. Sabar ba ta buɗe tashar hanyar sadarwa ba.
