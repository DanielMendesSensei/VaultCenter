---
title: Mga ahente at MCP
---

# VaultCenter para sa mga ahente sa pamamagitan ng MCP

Nakikipag-usap ang server sa [MCP sa pamamagitan ng stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Itinatakda mo sa configuration ng client ang workspace, ang proyekto, ang kapaligiran at, kung kailangan, isang gawain lang. Maaaring humiling ang AI ng mga pagbabago sa mga link. Sa application nagaganap ang pag-apruba. Huwag kailanman magpadala ng credential sa chat.

Nangangailangan ng lokal na pag-apruba sa labas ng MCP ang [pagpapalit](rotation.md) at ang [mga STS session](temporary-sessions.md). Hindi maaaring mag-configure ng mga iskedyul ang ahente, mag-isyu ng AWS session o tumanggap ng administrative key. Ginagamit ng dating awtorisadong gawain ang kasalukuyang bersyon sa susunod na takbo. Suriin ang programa at ang mga dependency nito bago payagan ang access na ito.

## Gumamit ng maraming lokal na proyekto sa isang configuration {#usar-varios-projetos-locais-com-uma-configuracao}

Kung sinisimulan ng client ang MCP process sa folder ng proyekto, magrehistro ng server gamit ang `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Lokal na vault lang ang ginagamit ng mode na ito, sa kapaligirang `dev`, nang walang pagpapatakbo ng command. Tumatanggi ang server sa `-w`, `-p`, sa ibang kapaligiran at sa mga gawain pagkatapos ng `--`.

Itago ang mapa sa pribadong folder sa labas ng mga repository. Sa Unix, dapat pag-aari mo ang file, may pahintulot na `0600` at maging regular na file na walang link. Gumamit ng canonical na absolute path, tulad ng mula sa `pwd -P`, at natatanging identifier para sa bawat folder. Isama lang ang mga ugat na gusto mong pahintulutan. 1 MiB ang limitasyon ng file.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Sa mga client na may seksyong `mcpServers`, ganito ang configuration.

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

Pinipili ng process ang pinakaspesipikong ugat sa pagsisimula. Sa halimbawa, gumagamit ng `editor-api` ang `editor/api/src`, gumagamit ng `editor` ang `editor/docs` at nasa labas ng mapa ang `editor-old`. Kung walang tumugma, kumokonekta ang MCP na walang laman ang listahan ng mga tool, nang hindi binubuksan ang catalog. Walang file sa loob ng repository ang pumipili ng saklaw. Hindi ito mababago ng ahente sa pamamagitan ng mga argumento. Ang rehistrong may parehong pagkakakilanlan sa ibang folder ay magpapatigil sa koneksyon.

Bilang default, kasama sa bawat entry ang mga subfolder nito. Gamitin ang `"exact": true` sa mga folder na naglalaman ng mga independiyenteng proyekto. Sa halimbawa, awtorisado ang `site` at walang tool ang `site/cliente`, kahit may mas malawak na ugat sa mapa. Nananatiling may bisa ang mas malalim na tahasang entry. Kapag inalis ang isang folder, nananatiling available ang ibang ruta. Alisin ang lumang entry para hindi na muling magamit ang path.

Bago ang unang rehistro, available ang apat na uri ng kahilingan sa pila, ang pagsusuri ng resibo at ang lokal na pagsusuri. Suriin sa app ang paglikha ng proyekto, ang folder at ang unang link. Kapag inaprubahan, isinusulat ng app nang sabay ang proyekto at ang mga link. Kapag tinanggihan o hinayaang mag-expire, nananatiling walang rehistro ang folder. Pagkatapos ng pag-apruba, makakapag-query pa rin ng resibo ang orihinal na session. Kumonekta muli para gumana sa mga bagong link.

Sinusunod ng saklaw ang folder ng process sa pagsisimula. Kapag nagpalit ka ng proyekto o nag-edit ng mapa, tapusin ang process at kumonekta muli. Kung laging nagsisimula ang client sa nakapirming folder o muling ginagamit ang parehong process sa iba't ibang proyekto, gamitin ang lokal na selector o mag-configure ng tahasang server para sa bawat proyekto.

### Pumili ng proyekto sa bawat kahilingan sa Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Sa client na walang mapagkakatiwalaang working folder, tulad ng Claude Desktop, gamitin ang mga sumusunod na argumento kapalit ng mga naunang nasa itaas.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Hindi pinapansin ng selector ang kasalukuyang folder. Para sa bawat kahilingan ng paggawa, pagrehistro ng key, pag-import o pag-link, nagbubukas ang VaultCenter ng lokal na listahan ng mga proyekto sa pamamagitan ng `/usr/bin/zenity`. Suriin ang proyekto at ang folder. Ang pagpili ng destinasyon ay naglalagay lang ng kahilingan sa pila. Nasa application pa rin ang pag-apruba. Hihinto ang kahilingan kung magkansela ka, mag-iwan ng bukas na window nang 45 segundo o sumubok nang walang graphical interface.

Natatanggap ng client ang identifier, ang estado at ang palugit. Ipinapakita rin ng card ang bilang pagkatapos ng pag-apruba. Wala sa sagot ang mapa at ang mga link. Tumatanggap ang query ng 50 pinakabagong identifier lang na inilabas ng parehong koneksyon. Tinatapos ng muling pagkonekta ang query na iyon. Walang pangkalahatang diagnosis, hiwalay na kahilingan ng access o pagpapatakbo ng mga gawain sa mode na ito.

## MCP App at pagsusuri nang pangkat {#widget-e-revisao-em-lote}

Mula sa bersyon 0.5.0, may kasamang [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) ang VaultCenter sa lokal na server: isang review card na lumalabas sa loob ng usapan. Sa mga naunang bersyon, widget ang tawag dito. Gumagamit ang resource na `ui://vaultcenter/review.html` ng MCP Apps protocol at tumatanggap ng widget bridge ng OpenAI, kaya magagamit ng Claude at Codex ang parehong card. Gumagana ito nang walang HTTP server, tunnel o cloud account. Nakadepende sa client at bersyon ang pagpapakita: sa terminal, lumalabas ang kahilingan bilang teksto. Dapat nasa computer na may vault ang lokal na configuration sa pamamagitan ng `stdio`. Hindi nito ikinokonekta ang isang remote na chat sa computer.

Ginagamit ng card ang mga kulay, font at icon ng application at sumusunod sa maliwanag o madilim na tema ng client. Ipinapakita nito ang estado ng kahilingan, ang palugit at ang bilang na naaprubahan, hindi kailanman ang mga pangalan ng variable, path o halaga.

![MCP App card na may kathang-isip na nakabinbing kahilingan at ang button na Suriin sa computer na ito](../assets/images/review-widget.png)

1. Humiling ng pag-import ayon sa proyekto o ng link ng umiiral na reference. Nag-e-expire ang kahilingan sa loob ng 15 minuto. Ituro sa AI ang VaultCenter at sabihing huwag buksan ang file o ipakita ang nilalaman nito.
2. Sa card, i-click ang **Suriin sa computer na ito**. Kung teksto lang ang ipinapakita ng client, hilingin na tawagin ang `vaultcenter_review` gamit ang identifier ng kahilingan o buksan ang **Lokal na vault → Mga kahilingan ng AI → Suriin ang pangkat**. I-unlock ang vault sa native na window. Suriin ang naka-highlight na proyekto at ang iba pang kasamang kahilingan.
3. Pinagsasama ng pagsusuri ang hanggang 20 magkakaibang lokal na proyekto sa `dev`. Para sa bawat pag-import, sinusubukan ng application ang `.env` sa ugat at, kung wala, isang file na nagtatapos sa `.env`. Kung may pag-aalinlangan, piliin ang file sa application. Gamitin ang **Piliin ang mga mungkahi** at suriin ang mga pangalan. Ang link na may tahasang reference ay nangangailangan na lagyan mo ng marka ang checkbox ng proyekto o ng variable. Para pumili ng ibang reference o maghanap ng magkakaparehong key sa vault, gamitin ang indibidwal na pagsusuri.
4. I-click ang **Pag-aaral**, suriin ang mga proyektong maiiwan, ang mga file at ang mga destinasyon. Markahan ang kumpirmasyon, i-type ang lokal na password at piliin ang **Aprubahan ang pangkat**. Suriin ang dialog ng system. Humihinto ang operasyon sa unang pagkabigo sa pagsulat at pinapanatili ang naaprubahan na. Nananatili sa pila ang mga kahilingang wala sa napili hanggang sa maasikaso o mag-expire.
5. I-refresh ang card para tingnan ang kahilingang iyon. Ibinabalik lang ng tool na `vaultcenter_review_status` ang identifier, ang estado, ang palugit at ang bilang na naaprubahan. Maaari ring maglabas ng mga pangalan at reference na naaprubahan ang pangkalahatang query na `vaultcenter_request_status` ng isang nakapirming proyekto. Walang alinman sa mga tool na ito ang nagbibigay ng mga halaga o nagpapahintulot ng mga command.

![Pagsusuri sa application na may isa sa tatlong kathang-isip na proyektong napili](../assets/images/review-batch.png)

### I-install sa mga lokal na client {#instalar-nos-clientes-locais}

- **Codex at Claude Code** ay maaaring gumamit ng mapa ayon sa folder na inilarawan sa itaas. I-restart ang MCP process pagkatapos i-update ang mga binary. Para sa awtomatikong pagbukas, i-install ang `vaultcenter` at `vaultcenter-desktop` ng parehong bersyon sa parehong pinagkakatiwalaang folder.
- Ipinapakita ng **Claude Desktop** ang card gamit ang configuration na `mcpServers` at ang Linux selector sa itaas. Sa Linux, ang file ay `~/.config/Claude/claude_desktop_config.json`. Maaari itong maglaman ng mga secret ng ibang server, kaya ikaw mismo ang mag-edit at huwag i-paste ang nilalaman sa usapan. Kung i-restart ng client ang koneksyon, subaybayan ang mga naunang kahilingan nang direkta sa VaultCenter.
- Ang **ChatGPT Desktop at Codex** na may suporta sa [mga lokal na plugin](https://developers.openai.com/plugins/deploy/desktop-only) ay gumagamit ng package na `vaultcenter-widget` mula sa pahina ng mga release, na may dalang MCP App bilang plugin. Hinihingi nito ang proyekto sa pamamagitan ng Zenity sa bawat kahilingan. Gawin muna ang mapa sa `~/.config/vaultcenter/projects.json` na may pahintulot na `0600` at suriin ang package gamit ang `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Buksan muli ang client at tiyaking naka-enable ang plugin. Kung may server na ayon sa folder na, pumili lang ng isa para magpadala ng bawat kahilingan. Naglalaman ang package ng mga binary at ng mga pampublikong configuration ng plugin. Panatilihing pribado ang mapa sa labas nito. I-install ang bagong package sa bawat bersyon. Para buuin ang package mula sa source code, i-compile ang dalawang executable ayon sa [gabay sa pag-compile](install.md#compilar) at patakbuhin ang `bash scripts/package-widget.sh` gamit ang bagong folder sa labas ng repository.

## Magkonekta ng lokal na proyekto {#conectar-um-projeto-local}

Irehistro ang proyekto at ang kapaligiran sa application o patakbuhin ang `vaultcenter -p editor -e dev init` sa folder ng proyekto. I-configure ang MCP client gamit ang absolute path ng naka-install na binary. Gumagamit ang halimbawa ng default na lokal na vault, na walang access sa gawain.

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

Gamitin ang parehong user at data directory ng application. Para sa AWS workspace na nakarehistro na, idagdag ang `"-w", "equipe"` bago ang `"-p"`. Gumawa ng isang configuration para sa bawat proyekto at kapaligiran.

## Mag-apruba ng kahilingan {#aprovar-um-pedido}

Halimbawa, hilingin sa AI na gumawa ng `JWT_SECRET` sa pamamagitan ng VaultCenter at hintayin ang pag-apruba mo. Para sa credential na inisyu ng ibang serbisyo, hilingin na ipakiusap nito ang pagrehistro ng variable ayon sa pangalan.

1. Tumatanggap ang AI ng identifier, ng estado ng kahilingan at ng palugit sa Unix seconds. Maaaring dumating ang kahilingan kahit nakasara ang application.
2. Buksan ang kaukulang workspace sa application, pumasok sa **Mga kahilingan ng AI** at suriin ang aksyon, ang proyekto, ang folder, ang kapaligiran at ang mga link. Para tumanggi, gamitin ang **Tanggihan**.
3. Para mag-save ng panlabas na credential, i-type ang halaga sa protektadong field ng app. Para mag-import, pumili ng file sa loob ng proyekto at piliin ang mga variable sa preview. Para mag-link, pumili ng umiiral na key o suriin ang iminumungkahing reference.
4. Suriin ang destinasyon at kumpirmahin ang pag-apruba gamit ang password mo at ang dialog ng system. Maaaring tingnan ng AI ang resibo gamit ang identifier. Ang query lang ng naaprubahang kahilingan sa session ng nakapirming proyekto ang naglalaman ng mga pangalan at path ng mga awtorisadong link.

| Tool | Halimbawang input | Epekto pagkatapos ng pag-apruba |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Gumagawa ng 32 random na byte sa VaultCenter, sine-save bilang 64 hexadecimal na character at nili-link ang variable. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Sine-save at nili-link ang halagang ibinigay mo sa app. |
| `vaultcenter_import` | `{}` | Nag-i-import at nag-li-link ng pinili mo sa app. Hindi ibinibigay ng ahente ang path ng file at hindi ito tumatanggap ng preview. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Nag-li-link ng key mula sa parehong workspace. Maaaring magmungkahi ang AI ng kilalang reference, halimbawa `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Kino-query ang kahilingan sa parehong workspace, proyekto at kapaligiran. Hindi ito nag-aapruba o nagre-renew ng kahilingan. |

Para gumawa, mag-save o mag-link ng key, pumili ng pangalan ng variable na libre pa sa kapaligiran. Pinapanatili ng pag-import ang mga umiiral na link at pinapayagang gamitin muli ang mga reference na may parehong halaga. Sa lokal na vault, inihahambing ng preview ang hanggang 60 key para magmungkahi ng mga duplicate. Sa AWS workspace, hindi sinusuyod ng preview ang vault para maghanap ng magkakaparehong halaga.

Sa screen sa ibaba, ginagamit muli ng unang variable ang umiiral na key, gumagawa ng key ang pangalawa at naiiwan sa labas ng pag-import ang pangatlo. Ang dalawang piniling link lang ang natatanggap ng MCP client pagkatapos ng pag-apruba.

![Preview ng pag-import sa application na may kathang-isip na proyekto at mga nakatagong halaga](../assets/images/pedidos-da-ia.png)

Ang kahilingan ay maaaring nakabinbin (`pending`), ginagawa (`processing`), naaprubahan (`approved`), tinanggihan (`rejected`), nag-expire (`expired`), luma na (`stale`) o nabigo (`failed`). Nag-e-expire sa loob ng 15 minuto ang mga nakabinbing kahilingan. 50 bukas na kahilingan bawat workspace ang limitasyon. Available ang resibo hanggang 24 na oras pagkatapos ng paglikha. Kung may pagkabigo, suriin ang vault bago ulitin ang operasyon.

Ang pagbabago ng mga link ay nagbabawi ng mga pahintulot ng command sa kapaligirang iyon. I-restart ang MCP server para gumana sa bagong rebisyon. Maaari pa ring tingnan ng naunang session ang resibo gamit ang identifier. Hindi pinapayagan ng mga kahilingan na magbasa ng mga halaga, mag-apruba, maglista ng mga key, pumili ng mga file o magsulat ng mga halagang natanggap sa pamamagitan ng protocol.

## Subukan gamit ang mga kathang-isip na data {#testar-com-dados-ficticios}

I-install ang [CLI](cli.md), patakbuhin nang isang beses ang `vaultcenter demo` at magrehistro ng lokal na server sa MCP client. Gumagamit ang halimbawa sa ibaba ng format ng mga client na may seksyong `mcpServers`. Gamitin ang absolute path ng pinagkakatiwalaang installation ng binary.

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

Hilingin sa ahente na tawagin ang `vaultcenter_status`. Nagsisimula ang demo sa isang variable. Patakbuhin ang `vaultcenter -w demo save /demo/shared/openai --expected-version 1` sa bagong demo profile para gayahin ang pagpapalit. Tutukuyin ng susunod na diagnosis ang lumang reference. Ina-update ng `vaultcenter_run` ang sintetikong bersyon. Lumalabas lang ang limang tool ng pila ng pag-apruba sa mga lokal o AWS workspace.

## Iba pang mga tool {#outras-ferramentas}

| Tool | Input | Epekto |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Ibinabalik ang `ok`, ang bilang at ang mga pangalan ng mga variable na wala o luma na. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Nagtatala ng pinangalanang kahilingan sa lokal na aktibidad. Hindi ito nagbibigay ng access o nagpapadala ng mga mensahe. |
| `vaultcenter_run` | `{}` | Lumalabas lang kapag may nakapirming gawain sa configuration. Ibinabalik ang tagumpay o pagkabigo, nang walang output ng process. |

Gumamit ng mga identifier tulad ng `MODEL_KEY` sa mga kahilingan. Nagtatala lang sa aktibidad ang lumang tool na `vaultcenter_request_access`. Para humiling ng pagbabagong may pag-apruba sa application, gamitin ang mga tool ng pila.

## Mag-link ng gawain {#vincular-uma-tarefa}

Pumili ng programang may hangganan ang tagal, walang interactive na input. Suriin ang repository, ang executable, ang mga script at ang mga dependency. Tumatanggap ang command ng mga halaga sa environment, gayundin ang anumang child process na magmamana nito. Maa-access pa rin nito ang mga file at ang network ayon sa mga pahintulot ng operating system.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Pagkatapos, gamitin ang parehong mga argumento sa configuration ng server.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Sa bawat takbo, sinusuri ng core ang rebisyon ng proyekto, ang pagkakakilanlan ng folder, ang executable at ang SHA-256 nito, ang mga argumento, ang mga variable at ang palugit. 60 minuto ang bisa ng pag-apruba bilang default. Magtakda ng agwat na 1 hanggang 1440 gamit ang `approve --ttl-minutes 15 -- ...`. Hindi nakakansela ang umiiral na pahintulot sa pag-lock ng window. Itinatakda ng server ang rebisyon sa pagsisimula. Kung magbago ang mga link, i-restart ang MCP at suriin muli ang mga pahintulot.

Nagsisimula ang process sa malinis na environment, mga awtorisadong variable lang at, sa Unix, nakapirming `PATH`. Tumatanggi ang agent mode sa mga control variable, itinatapon ang tatlong stream ng process at nililimitahan ang takbo sa limang minuto. Resulta lang ang natatanggap ng ahente. Nakatala ang operasyon sa lokal na catalog.

Para pigilan ang mga bagong takbo, patakbuhin ang `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Hindi tinatapos ng pagbawi ang process na nakatanggap na ng mga variable. Pinapawalang-bisa rin ng pagbabago ng mga link ang mga naunang pag-apruba.

## Hangganan ng tiwala {#fronteira-de-confianca}

- I-configure ang server sa lokasyong kontrolado ng may-ari, sa labas ng mga repository ng ibang tao. Gumamit ng isang process bawat kapaligiran at AWS identity na may kaunting access lang.
- Kung may walang-limitasyong access din ang ahente sa terminal, sa AWS profile o sa mga file ng user, makakakilos ito sa labas ng mga limitasyon ng protocol. Ihiwalay ang ahente sa user na nag-iingat ng mga credential kapag iyon ang panganib.
- Gamitin ang `vaultcenter_run` sa mga mapagkakatiwalaang gawain lang. Isang kahilingan lang ang sabay na inaasikaso ng server at hinihintay nito ang pagtatapos ng gawain o ang limitasyong limang minuto.
- Gumagamit ang komunikasyon ng isang JSON-RPC na mensahe bawat linya, na may limitasyong 64 KiB sa bawat natanggap na mensahe. Nagsisimula ang client sa `initialize` at `notifications/initialized`. Hindi nagbubukas ng network port ang server.
