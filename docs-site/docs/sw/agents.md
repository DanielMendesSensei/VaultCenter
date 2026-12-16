---
title: Mawakala na MCP
---

# VaultCenter kwa mawakala kupitia MCP

Seva huzungumza [MCP kupitia stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Unaweka nafasi, mradi, mazingira na, ikibidi, kazi moja tu kwenye usanidi wa mteja. AI inaweza kuomba mabadiliko ya viungo. Idhini hufanyika kwenye programu. Usitume kitambulisho kupitia gumzo kamwe.

[Ubadilishaji wa funguo](rotation.md) na [vipindi vya STS](temporary-sessions.md) vinahitaji idhini ya ndani nje ya MCP. Wakala hawezi kusanidi ratiba, kutoa kipindi cha AWS wala kupokea ufunguo wa kiusimamizi. Kazi iliyoidhinishwa awali hutumia toleo la sasa katika utekelezaji unaofuata. Kagua programu na vitegemezi vyake kabla ya kuruhusu ufikiaji huu.

## Kutumia miradi mingi ya ndani kwa usanidi mmoja {#usar-varios-projetos-locais-com-uma-configuracao}

Mteja akianzisha mchakato wa MCP kwenye folda ya mradi, sajili seva kwa `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Hali hii hutumia hazina ya ndani pekee, kwenye mazingira ya `dev`, bila utekelezaji wa amri. Seva inakataa `-w`, `-p`, mazingira mengine na kazi baada ya `--`.

Hifadhi ramani kwenye folda ya faragha nje ya hazina za msimbo. Kwenye Unix, faili lazima iwe ya mtumiaji wako, iwe na ruhusa `0600` na iwe faili ya kawaida isiyo na viungo. Tumia njia kamili za kanuni, kama za `pwd -P`, na kitambulisho cha kipekee kwa kila folda. Jumuisha mizizi unayotaka kuidhinisha tu. Kikomo cha faili ni MiB 1.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Kwenye wateja wenye sehemu ya `mcpServers`, usanidi unaonekana hivi.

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

Mchakato huchagua mzizi mahususi zaidi unapoanza. Kwenye mfano, `editor/api/src` hutumia `editor-api`, `editor/docs` hutumia `editor` na `editor-old` iko nje ya ramani. Bila ulinganifu, MCP huunganisha na orodha tupu ya zana, bila kufungua katalogi. Hakuna faili ndani ya hazina ya msimbo inayochagua wigo. Wakala hawezi kuubadilisha kwa hoja. Usajili wenye utambulisho uleule kwenye folda nyingine husimamisha muunganisho.

Kwa chaguo-msingi, kila ingizo hujumuisha folda zake ndogo. Tumia `"exact": true` kwenye folda zinazokusanya miradi huru. Kwenye mfano, `site` imeidhinishwa na `site/cliente` haina zana, hata kama kuna mzizi mpana zaidi kwenye ramani. Ingizo wazi lenye kina zaidi linaendelea kuwa halali. Folda ikiondolewa, njia nyingine zinabaki kupatikana. Ondoa ingizo la zamani ili kuepuka njia hiyo kutumika tena.

Kabla ya usajili wa kwanza, aina nne za ombi za foleni, uulizaji wa risiti na ukaguzi wa ndani zinapatikana. Kagua kwenye programu uundaji wa mradi, folda na kiungo cha kwanza. Unapoidhinisha, programu huandika mradi na viungo pamoja. Kukataa au kuacha ombi liishe huacha folda bila usajili. Baada ya idhini, kipindi cha awali bado huuliza risiti. Unganisha tena ili kufanya kazi na viungo vipya.

Wigo hufuata folda ya mchakato wakati wa kuanza. Unapobadilisha mradi au kuhariri ramani, maliza mchakato na uunganishe tena. Mteja akianza kila mara kwenye folda isiyobadilika au akitumia mchakato uleule kati ya miradi, tumia kichaguzi cha ndani au sanidi seva wazi kwa kila mradi.

### Kuchagua mradi kwa kila ombi kwenye Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Kwenye mteja asiye na folda ya kazi inayoaminika, kama Claude Desktop, tumia hoja zifuatazo badala ya zile za awali.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Kichaguzi hupuuza folda ya sasa. Kwa kila ombi la kuzalisha, kusajili ufunguo, kuingiza au kuunganisha, VaultCenter hufungua orodha ya ndani ya miradi kupitia `/usr/bin/zenity`. Kagua mradi na folda. Kuchagua lengo huweka ombi kwenye foleni tu. Idhini inaendelea kwenye programu. Kughairi, kuacha dirisha wazi kwa sekunde 45 au kujaribu bila kiolesura cha kielelezo husimamisha ombi.

Mteja hupokea kitambulisho, hali na muda wa mwisho. Kadi pia huonyesha hesabu baada ya idhini. Ramani na viungo havimo kwenye jibu. Uulizaji unakubali vitambulisho 50 vya hivi karibuni tu vilivyotolewa na muunganisho uleule. Kuunganisha tena humaliza uulizaji huo. Hakuna uchunguzi wa jumla, ombi la ufikiaji la kujitegemea wala utekelezaji wa kazi kwenye hali hii.

## MCP App na ukaguzi wa pamoja {#widget-e-revisao-em-lote}

Tangu toleo la 0.5.0, VaultCenter inajumuisha [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) kwenye seva ya ndani: kadi ya ukaguzi inayoonekana ndani ya mazungumzo. Kwenye matoleo ya awali iliitwa widget. Rasilimali `ui://vaultcenter/review.html` hutumia itifaki ya MCP Apps na hukubali daraja la widget la OpenAI, kwa hivyo kadi hiyohiyo hutumikia Claude na Codex. Inafanya kazi bila seva ya HTTP, njia ya siri wala akaunti ya wingu. Uonyeshaji unategemea mteja na toleo: kwenye terminali, ombi huonekana kama maandishi. Usanidi wa ndani wa `stdio` lazima uwe kwenye kompyuta yenye hazina. Hauunganishi gumzo la mbali na kompyuta.

Kadi hutumia rangi, fonti na aikoni za programu na hufuata mandhari ya mwanga au giza ya mteja. Huonyesha hali ya ombi, muda wa mwisho na hesabu iliyoidhinishwa, kamwe majina ya vigeu, njia wala thamani.

![Kadi ya MCP App yenye ombi la kubuni linalosubiri na kitufe cha Kagua kwenye kompyuta hii](../assets/images/review-widget.png)

1. Omba uingizaji kwa kila mradi au kiungo cha marejeleo yaliyopo. Ombi huisha baada ya dakika 15. Mwelekeze AI kwa VaultCenter na umwombe asifungue faili wala kuonyesha maudhui yake.
2. Kwenye kadi, bofya **Kagua kwenye kompyuta hii**. Mteja akionyesha maandishi tu, mwombe aite `vaultcenter_review` kwa kitambulisho cha ombi au ufungue **Hazina ya ndani → Maombi ya AI → Kagua kwa pamoja**. Fungua hazina kwenye dirisha la asili. Kagua mradi ulioangaziwa na maombi mengine yaliyojumuishwa.
3. Ukaguzi hukusanya hadi miradi 20 tofauti ya ndani kwenye `dev`. Kwa kila uingizaji, programu hujaribu `.env` ya mzizi na, ikikosekana, faili moja yenye mwisho `.env`. Kukiwa na shaka, chagua faili kwenye programu. Tumia **Chagua mapendekezo** na ukague majina. Kiungo chenye marejeleo wazi kinahitaji uweke alama kwenye kisanduku cha mradi au kigeu. Ili kuchagua marejeleo tofauti au kutafuta funguo zinazofanana kwenye hazina, tumia ukaguzi wa mmoja mmoja.
4. Bofya **Kagua**, kagua miradi itakayobaki nje, faili na malengo. Weka alama ya uthibitisho, andika nenosiri la ndani na uchague **Idhinisha kwa pamoja**. Kagua kisanduku cha mfumo. Shughuli husimama kwenye hitilafu ya kwanza ya uandishi na huhifadhi kilichokwisha idhinishwa. Maombi yaliyo nje ya uteuzi yanabaki kwenye foleni hadi yashughulikiwe au yaishe.
5. Sasisha kadi ili kuuliza ombi hilo. Zana `vaultcenter_review_status` hurudisha kitambulisho, hali, muda wa mwisho na hesabu iliyoidhinishwa tu. Uulizaji wa jumla `vaultcenter_request_status` wa mradi usiobadilika unaweza pia kurudisha majina na marejeleo yaliyoidhinishwa. Hakuna kati ya zana hizi inayotoa thamani au kuidhinisha amri.

![Ukaguzi kwenye programu ukiwa na mradi mmoja kati ya mitatu ya kubuni umechaguliwa](../assets/images/review-batch.png)

### Kusakinisha kwenye wateja wa ndani {#instalar-nos-clientes-locais}

- **Codex na Claude Code** wanaweza kutumia ramani ya folda iliyoelezwa hapo juu. Anzisha upya mchakato wa MCP baada ya kusasisha faili zinazotekelezwa. Kwa ufunguzi wa kiotomatiki, sakinisha `vaultcenter` na `vaultcenter-desktop` za toleo moja kwenye folda moja inayoaminika.
- **Claude Desktop** huonyesha kadi kwa usanidi wa `mcpServers` na kichaguzi cha Linux hapo juu. Kwenye Linux, faili ni `~/.config/Claude/claude_desktop_config.json`. Inaweza kuhifadhi siri za seva nyingine, kwa hivyo ihariri mwenyewe na usibandike maudhui kwenye mazungumzo. Mteja akianzisha upya muunganisho, fuatilia maombi ya awali moja kwa moja kwenye VaultCenter.
- **ChatGPT Desktop na Codex** zenye usaidizi wa [programu-jalizi za ndani](https://developers.openai.com/plugins/deploy/desktop-only) hutumia kifurushi cha `vaultcenter-widget` kutoka ukurasa wa matoleo, kinacholeta MCP App kama programu-jalizi. Huomba mradi kupitia Zenity kila ombi. Tengeneza kwanza ramani kwenye `~/.config/vaultcenter/projects.json` yenye ruhusa `0600` na ukague kifurushi kwa `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Fungua tena mteja na uhakikishe programu-jalizi imewezeshwa. Ikiwa tayari kuna seva kwa kila folda, chagua moja tu ya kutuma kila ombi. Kifurushi kina faili zinazotekelezwa na usanidi wa umma wa programu-jalizi. Weka ramani ya faragha nje yake. Sakinisha kifurushi kipya kila toleo. Ili kutengeneza kifurushi kutoka kwenye msimbo, kusanya faili mbili zinazotekelezwa kulingana na [mwongozo wa ukusanyaji](install.md#compilar) na uendeshe `bash scripts/package-widget.sh` kwa folda mpya, nje ya hazina ya msimbo.

## Kuunganisha mradi wa ndani {#conectar-um-projeto-local}

Sajili mradi na mazingira kwenye programu au uendeshe `vaultcenter -p editor -e dev init` kwenye folda ya mradi. Sanidi mteja wa MCP kwa njia kamili ya faili iliyosakinishwa. Mfano unatumia hazina ya ndani ya chaguo-msingi, bila ufikiaji wa kazi.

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

Tumia mtumiaji na saraka ya data ileile ya programu. Kwa nafasi ya AWS iliyosajiliwa, jumuisha `"-w", "equipe"` kabla ya `"-p"`. Unda usanidi mmoja kwa kila mradi na mazingira.

## Kuidhinisha ombi {#aprovar-um-pedido}

Kwa mfano, mwombe AI azalishe `JWT_SECRET` kupitia VaultCenter na asubiri idhini yako. Kwa kitambulisho kinachotolewa na huduma nyingine, mwombe aombe usajili wa kigeu kwa jina.

1. AI hupokea kitambulisho, hali ya ombi na muda wa mwisho kwa sekunde za Unix. Ombi linaweza kufika programu ikiwa imefungwa.
2. Fungua nafasi husika kwenye programu, ingia **Maombi ya AI** na ukague kitendo, mradi, folda, mazingira na viungo. Ili kukataa, tumia **Kataa**.
3. Ili kuhifadhi kitambulisho cha nje, andika thamani kwenye sehemu iliyolindwa ya programu. Ili kuingiza, chagua faili ndani ya mradi na uchague vigeu kwenye hakikisho. Ili kuunganisha, chagua ufunguo uliopo au kagua marejeleo yaliyopendekezwa.
4. Kagua lengo na uthibitishe idhini kwa nenosiri lako na kisanduku cha mfumo. AI inaweza kuuliza risiti kwa kitambulisho. Ni uulizaji wa ombi lililoidhinishwa kwenye kipindi cha mradi usiobadilika pekee unaojumuisha majina na njia za viungo vilivyoidhinishwa.

| Zana | Ingizo la mfano | Athari baada ya idhini |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Huzalisha baiti 32 nasibu kwenye VaultCenter, huhifadhi kama herufi 64 za heksadesimali na kuunganisha kigeu. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Huhifadhi na kuunganisha thamani uliyoiweka kwenye programu. |
| `vaultcenter_import` | `{}` | Huingiza na kuunganisha uteuzi uliofanywa kwenye programu. Wakala hataji njia ya faili wala hapokei hakikisho. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Huunganisha ufunguo wa nafasi ileile. AI inaweza kupendekeza marejeleo yanayojulikana, kwa mfano `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Huuliza ombi kwenye nafasi, mradi na mazingira yaleyale. Haiidhinishi wala kusasisha ombi. |

Ili kuzalisha, kuhifadhi au kuunganisha ufunguo, chagua jina la kigeu ambalo bado liko huru kwenye mazingira. Uingizaji huhifadhi viungo vilivyopo na huruhusu kutumia tena marejeleo yenye thamani ileile. Kwenye hazina ya ndani, hakikisho hulinganisha hadi funguo 60 ili kupendekeza nakala mbili. Kwenye nafasi ya AWS, hakikisho halipitii hazina kutafuta thamani zinazofanana.

Kwenye skrini iliyo hapa chini, kigeu cha kwanza hutumia tena ufunguo uliopo, cha pili huunda ufunguo na cha tatu kinabaki nje ya uingizaji. Mteja wa MCP hupokea tu viungo viwili vilivyochaguliwa baada ya idhini.

![Hakikisho la uingizaji kwenye programu lenye mradi wa kubuni na thamani zilizofichwa](../assets/images/pedidos-da-ia.png)

Ombi linaweza kuwa linasubiri (`pending`), linaendelea (`processing`), limeidhinishwa (`approved`), limekataliwa (`rejected`), limeisha muda (`expired`), limepitwa na wakati (`stale`) au limeshindwa (`failed`). Maombi yanayosubiri huisha baada ya dakika 15. Kikomo ni maombi 50 wazi kwa kila nafasi. Risiti inapatikana hadi saa 24 baada ya kuundwa. Kukiwa na hitilafu, kagua hazina kabla ya kurudia shughuli.

Kubadilisha viungo hubatilisha idhini za amri kwenye mazingira hayo. Anzisha upya seva ya MCP ili kufanya kazi na marekebisho mapya. Kipindi cha awali bado kinaweza kuuliza risiti kwa kitambulisho. Maombi hayaruhusu kusoma thamani, kuidhinisha, kuorodhesha funguo, kuchagua faili wala kuandika thamani zinazopokelewa kupitia itifaki.

## Kujaribu kwa data ya kubuni {#testar-com-dados-ficticios}

Sakinisha [CLI](cli.md), endesha `vaultcenter demo` mara moja na usajili seva ya ndani kwenye mteja wa MCP. Mfano ulio hapa chini unatumia muundo wa wateja wenye sehemu ya `mcpServers`. Tumia njia kamili ya usakinishaji unaoaminika wa faili hiyo.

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

Mwombe wakala aite `vaultcenter_status`. Onyesho huanza na kigeu kimoja. Endesha `vaultcenter -w demo save /demo/shared/openai --expected-version 1` kwenye wasifu mpya wa onyesho ili kuigiza mabadiliko ya ufunguo. Uchunguzi unaofuata hutambua marejeleo yaliyopitwa na wakati. `vaultcenter_run` husasisha toleo la kubuni. Zana tano za foleni ya idhini huonekana tu kwenye nafasi za ndani au za AWS.

## Zana nyingine {#outras-ferramentas}

| Zana | Ingizo | Athari |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Hurudisha `ok`, idadi na majina ya vigeu vinavyokosekana au vilivyopitwa na wakati. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Husajili ombi la jina kwenye shughuli za ndani. Haitoi ufikiaji wala kutuma ujumbe. |
| `vaultcenter_run` | `{}` | Huonekana tu pale kazi isiyobadilika ipo kwenye usanidi. Hurudisha mafanikio au kushindwa, bila pato la mchakato. |

Tumia vitambulisho kama `MODEL_KEY` kwenye maombi. Zana ya zamani `vaultcenter_request_access` huunda rekodi kwenye shughuli tu. Ili kuomba mabadiliko yenye idhini kwenye programu, tumia zana za foleni.

## Kuunganisha kazi {#vincular-uma-tarefa}

Chagua programu ya muda mdogo, isiyo na ingizo shirikishi. Kagua hazina ya msimbo, faili inayotekelezwa, hati na vitegemezi. Amri hupokea thamani kwenye mazingira, kama ilivyo kwa mchakato mdogo wowote unaozirithi. Bado itaweza kufikia faili na mtandao kulingana na ruhusa za mfumo wa uendeshaji.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Kisha tumia hoja zilezile kwenye usanidi wa seva.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Kwenye kila utekelezaji, kiini hukagua marekebisho ya mradi, utambulisho wa folda, faili inayotekelezwa na SHA-256 yake, hoja, vigeu na muda wa mwisho. Idhini ni halali kwa dakika 60 kwa chaguo-msingi. Weka kiwango cha 1 hadi 1440 kwa `approve --ttl-minutes 15 -- ...`. Kufunga dirisha hakughairi idhini inayotumika. Seva hufunga marekebisho wakati wa kuanza. Viungo vikibadilika, anzisha upya MCP na ukague ruhusa.

Mchakato huanza na mazingira safi, vigeu vilivyoidhinishwa tu na, kwenye Unix, `PATH` isiyobadilika. Hali ya wakala inakataa vigeu vya udhibiti, hutupa mitiririko mitatu ya mchakato na hupunguza utekelezaji hadi dakika tano. Wakala hupokea matokeo tu. Shughuli hurekodiwa kwenye katalogi ya ndani.

Ili kuzuia utekelezaji mpya, endesha `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Kubatilisha hakumalizi mchakato ambao tayari umepokea vigeu. Kubadilisha viungo pia hubatilisha idhini za awali.

## Mpaka wa uaminifu {#fronteira-de-confianca}

- Sanidi seva mahali panapodhibitiwa na mmiliki, nje ya hazina za wahusika wengine. Tumia mchakato mmoja kwa kila mazingira na utambulisho wa AWS wenye ufikiaji wa chini kabisa.
- Wakala akiwa na ufikiaji usio na kikomo wa terminali, wasifu wa AWS au faili za mtumiaji, anaweza kutenda nje ya vikwazo vya itifaki. Mtenge wakala kutoka kwa mtumiaji anayeshikilia vitambulisho kila hatari hiyo inapokuwepo.
- Tumia `vaultcenter_run` na kazi zinazoaminika tu. Seva hushughulikia ombi moja kwa wakati na husubiri kazi iishe au kikomo cha dakika tano.
- Mawasiliano hutumia ujumbe mmoja wa JSON-RPC kwa kila mstari, kwa kikomo cha KiB 64 kwa kila ujumbe unaopokelewa. Mteja huanza na `initialize` na `notifications/initialized`. Seva haifungui lango la mtandao.
