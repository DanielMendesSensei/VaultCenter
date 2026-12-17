---
title: Àwọn aṣojú àti MCP
---

# VaultCenter fún àwọn aṣojú nípasẹ̀ MCP

Olùpèsè náà ń sọ [MCP nípasẹ̀ stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). O máa ṣàtúnṣe àyè, iṣẹ́ àkànṣe, àyíká àti, tí ó bá yẹ, iṣẹ́ kan ṣoṣo nínú ètò oníbàárà. AI lè béèrè àwọn ìyípadà nínú àwọn ìsopọ̀. Ìfọwọ́sí máa ń wáyé nínú ohun èlò náà. Má ṣe fi ẹ̀rí ìwọlé ránṣẹ́ nípasẹ̀ ìfọ̀rọ̀wérọ̀ láé.

[Pípààrọ̀ kọ́kọ́rọ́](rotation.md) àti [àwọn àkókò STS](temporary-sessions.md) nílò ìfọwọ́sí lórí ẹ̀rọ lóde MCP. Aṣojú kò lè ṣètò àkókò, gbé àkókò AWS jáde tàbí gba kọ́kọ́rọ́ olùṣàkóso. Iṣẹ́ tí a ti fàṣẹ sí tẹ́lẹ̀ ń lo ẹ̀yà tó wà ní agbára ní ìgbà ìṣiṣẹ́ tó kàn. Ṣàyẹ̀wò ètò náà àti àwọn ìgbẹ́kẹ̀lé rẹ̀ kí o tó gba ìwọlé yìí láàyè.

## Lo ọ̀pọ̀ iṣẹ́ àkànṣe lórí ẹ̀rọ pẹ̀lú ètò kan {#usar-varios-projetos-locais-com-uma-configuracao}

Tí oníbàárà bá bẹ̀rẹ̀ ìlànà MCP nínú àpò iṣẹ́ àkànṣe, forúkọ olùpèsè kan sílẹ̀ pẹ̀lú `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Ọ̀nà yìí ń lo àpótí ààbò lórí ẹ̀rọ nìkan, nínú àyíká `dev`, láìsí ṣíṣe àṣẹ. Olùpèsè náà kọ `-w`, `-p`, àyíká mìíràn àti àwọn iṣẹ́ lẹ́yìn `--`.

Pa àwòrán ilẹ̀ náà mọ́ sínú àpò ìkọ̀kọ̀ lóde àwọn ibi ìpamọ́ kóòdù. Lórí Unix, fáìlì náà gbọ́dọ̀ jẹ́ ti olùlò rẹ, ní àṣẹ `0600`, kí ó sì jẹ́ fáìlì àbáyọ láìsí ìsopọ̀. Lo àwọn ọ̀nà pípé àtilẹ̀wá, bíi àwọn ti `pwd -P`, àti ìdánimọ̀ kan tí ó yàtọ̀ fún àpò kọ̀ọ̀kan. Fi àwọn gbòǹgbò tí o fẹ́ fàṣẹ sí nìkan kún un. Ààlà fáìlì náà jẹ́ 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Nínú àwọn oníbàárà tí ó ní abala `mcpServers`, ètò náà rí báyìí.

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

Ìlànà náà ń yan gbòǹgbò tí ó pàtó jù nígbà tí ó bá bẹ̀rẹ̀. Nínú àpẹẹrẹ, `editor/api/src` ń lo `editor-api`, `editor/docs` ń lo `editor`, `editor-old` sì wà lóde àwòrán ilẹ̀. Láìsí ìbámu, MCP ń sopọ̀ pẹ̀lú àtòjọ irinṣẹ́ òfìfo, láìṣí àkójọ náà. Kò sí fáìlì nínú ibi ìpamọ́ kóòdù tí ó ń yan ààlà. Aṣojú kò lè yí i padà nípasẹ̀ àwọn àríyànjiyàn. Àkọsílẹ̀ pẹ̀lú ìdánimọ̀ kan náà nínú àpò mìíràn ń dá ìsopọ̀ dúró.

Ní àtìlẹ̀yìn, ìforúkọsílẹ̀ kọ̀ọ̀kan ń kó àwọn àpò abẹ́ rẹ̀ pẹ̀lú. Lo `"exact": true` fún àwọn àpò tí ó ń kó àwọn iṣẹ́ àkànṣe òmìnira jọ. Nínú àpẹẹrẹ, `site` ni a fàṣẹ sí, `site/cliente` sì wà láìsí irinṣẹ́, kódà bí gbòǹgbò gbígbòòrò jù bá wà nínú àwòrán ilẹ̀. Ìforúkọsílẹ̀ tó jinlẹ̀ jù tí a ṣàlàyé ṣì wà ní agbára. Tí a bá yọ àpò kan kúrò, àwọn ọ̀nà yòókù ṣì wà. Yọ ìforúkọsílẹ̀ àtijọ́ kúrò kí ọ̀nà náà má baà padà wà ní lílò.

Kí ìforúkọsílẹ̀ àkọ́kọ́ tó wáyé, àwọn oríṣi ìbéèrè mẹ́rin ti àtòsẹ̀sẹ̀, ìbéèrè ìwé ẹ̀rí àti àyẹ̀wò lórí ẹ̀rọ wà. Ṣàyẹ̀wò nínú ohun èlò ṣíṣẹ̀dá iṣẹ́ àkànṣe, àpò àti ìsopọ̀ àkọ́kọ́. Nígbà tí o bá fọwọ́ sí i, ohun èlò náà ń kọ iṣẹ́ àkànṣe àti àwọn ìsopọ̀ pọ̀. Kíkọ̀ tàbí jíjẹ́ kí ó parí ń fi àpò náà sílẹ̀ láìforúkọsílẹ̀. Lẹ́yìn ìfọwọ́sí, àkókò àtilẹ̀wá ṣì lè ṣàyẹ̀wò ìwé ẹ̀rí. Tún sopọ̀ láti ṣiṣẹ́ pẹ̀lú àwọn ìsopọ̀ tuntun.

Ààlà náà ń tẹ̀lé àpò ìlànà ní ìbẹ̀rẹ̀. Nígbà tí o bá yí iṣẹ́ àkànṣe padà tàbí tí o bá ṣàtúnṣe àwòrán ilẹ̀, parí ìlànà náà kí o sì tún sopọ̀. Tí oníbàárà bá máa ń bẹ̀rẹ̀ nínú àpò kan ṣoṣo tàbí tí ó ń tún lo ìlànà kan náà láàrín àwọn iṣẹ́ àkànṣe, lo olùyan lórí ẹ̀rọ tàbí ṣètò olùpèsè kan tí ó ṣe kedere fún iṣẹ́ àkànṣe kọ̀ọ̀kan.

### Yan iṣẹ́ àkànṣe ní ìbéèrè kọ̀ọ̀kan lórí Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Nínú oníbàárà tí kò ní àpò iṣẹ́ tí a lè gbẹ́kẹ̀lé, bíi Claude Desktop, lo àwọn àríyànjiyàn wọ̀nyí dípò àwọn ti tẹ́lẹ̀.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Olùyan náà kò náání àpò lọ́wọ́lọ́wọ́. Fún ìbéèrè kọ̀ọ̀kan láti ṣẹ̀dá, forúkọ kọ́kọ́rọ́ sílẹ̀, kó wọlé tàbí so mọ́, VaultCenter ń ṣí àtòjọ àwọn iṣẹ́ àkànṣe lórí ẹ̀rọ nípasẹ̀ `/usr/bin/zenity`. Ṣàyẹ̀wò iṣẹ́ àkànṣe àti àpò náà. Yíyan ibi tí a ń lọ kàn ń fi ìbéèrè sínú àtòsẹ̀sẹ̀ ni. Ìfọwọ́sí wà nínú ohun èlò náà síbẹ̀. Fífagilé, fífi fèrèsé sílẹ̀ ní ṣíṣí fún ìṣẹ́jú-àáyá 45 tàbí gbígbìyànjú láìsí ojú-ìwòye àwòrán ń dá ìbéèrè náà dúró.

Oníbàárà ń gba ìdánimọ̀, ipò àti àkókò. Káàdì náà tún fi iye tí a fọwọ́ sí hàn lẹ́yìn ìfọwọ́sí. Àwòrán ilẹ̀ àti àwọn ìsopọ̀ kò sí nínú èsì náà. Ìbéèrè náà gba àwọn ìdánimọ̀ 50 tuntun jù tí ìsopọ̀ kan náà gbé jáde nìkan. Títún sopọ̀ ń parí ìbéèrè yìí. Kò sí ìwádìí gbogbogbò, ìbéèrè ìwọlé àdáwà tàbí ṣíṣe iṣẹ́ nínú ọ̀nà yìí.

## MCP App àti àyẹ̀wò ní ẹgbẹ́ {#widget-e-revisao-em-lote}

Láti ẹ̀yà 0.5.0, VaultCenter ní [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) nínú olùpèsè lórí ẹ̀rọ: káàdì àyẹ̀wò tí ó ń farahàn nínú ìfọ̀rọ̀wérọ̀. Nínú àwọn ẹ̀yà tẹ́lẹ̀, wọ́n ń pè é ní widget. Ohun àmúlò `ui://vaultcenter/review.html` ń lo ìlànà MCP Apps, ó sì gba afárá widget ti OpenAI, nítorí náà káàdì kan náà ń ṣiṣẹ́ fún Claude àti Codex. Ó ń ṣiṣẹ́ láìsí olùpèsè HTTP, tunnel tàbí àkáǹtì àwọsánmà. Ìfihàn gbẹ́kẹ̀lé oníbàárà àti ẹ̀yà: nínú tẹ́mínà, ìbéèrè náà máa farahàn bí ọ̀rọ̀. Ètò `stdio` lórí ẹ̀rọ gbọ́dọ̀ wà lórí kọ̀ǹpútà tí ó ní àpótí ààbò. Kò so ìfọ̀rọ̀wérọ̀ jíjìnnà mọ́ kọ̀ǹpútà náà.

Káàdì náà ń lo àwọn àwọ̀, fọ́ńtì àti àmì ohun èlò náà, ó sì ń tẹ̀lé àwọ̀ ìmọ́lẹ̀ tàbí òkùnkùn oníbàárà. Ó fi ipò ìbéèrè, àkókò àti iye tí a fọwọ́ sí hàn, kò fi orúkọ àyípadà, ọ̀nà tàbí iye hàn láé.

![Káàdì MCP App pẹ̀lú ìbéèrè àgbéléwò tí ó wà ní ìdúró àti bọ́tìnì Ṣàyẹ̀wò lórí kọ̀ǹpútà yìí](../assets/images/review-widget.png)

1. Béèrè fún kíkó wọlé nípasẹ̀ iṣẹ́ àkànṣe tàbí ìsopọ̀ ìtọ́kasí tó ti wà. Ìbéèrè náà ń parí láàrín ìṣẹ́jú 15. Tọ́ka AI sí VaultCenter kí o sì sọ fún un pé kí ó má ṣe ṣí fáìlì náà tàbí fi àkóónú rẹ̀ hàn.
2. Lórí káàdì náà, tẹ **Ṣàyẹ̀wò lórí kọ̀ǹpútà yìí**. Tí oníbàárà bá fi ọ̀rọ̀ nìkan hàn, béèrè pé kí ó pe `vaultcenter_review` pẹ̀lú ìdánimọ̀ ìbéèrè náà, tàbí ṣí **Àpótí ààbò lórí ẹ̀rọ → Àwọn ìbéèrè AI → Ṣàyẹ̀wò ẹgbẹ́**. Ṣí àpótí ààbò nínú fèrèsé àbínibí. Ṣàyẹ̀wò iṣẹ́ àkànṣe tí a fi ṣe àfihàn àti àwọn ìbéèrè mìíràn tí ó wà nínú rẹ̀.
3. Àyẹ̀wò náà ń kó títí dé iṣẹ́ àkànṣe 20 tí ó yàtọ̀ lórí ẹ̀rọ nínú `dev`. Fún kíkó wọlé kọ̀ọ̀kan, ohun èlò náà ń gbìyànjú `.env` ti gbòǹgbò, tí kò bá sì sí, fáìlì kan ṣoṣo tí ó parí pẹ̀lú `.env`. Tí iyèméjì bá wà, yan fáìlì náà nínú ohun èlò. Lo **Yan àwọn àbá** kí o sì ṣàyẹ̀wò àwọn orúkọ. Ìsopọ̀ pẹ̀lú ìtọ́kasí ṣíṣe kedere nílò kí o yan àpótí iṣẹ́ àkànṣe tàbí ti àyípadà. Láti yan ìtọ́kasí mìíràn tàbí láti wá àwọn kọ́kọ́rọ́ tó dọ́gba nínú àpótí ààbò, lo àyẹ̀wò àdáwà.
4. Tẹ **Ṣàyẹ̀wò**, ṣàyẹ̀wò àwọn iṣẹ́ àkànṣe tí yóò wà lóde, àwọn fáìlì àti àwọn ibi tí a ń lọ. Yan ìjẹ́rìí, tẹ ọ̀rọ̀ aṣínà ẹ̀rọ kí o sì yan **Fọwọ́ sí gbogbo ẹgbẹ́**. Ṣàyẹ̀wò àpótí ìbánisọ̀rọ̀ ẹ̀rọ. Iṣẹ́ náà dúró ní àṣìṣe ìkọ̀wé àkọ́kọ́, ó sì pa ohun tí a ti fọwọ́ sí mọ́. Àwọn ìbéèrè tí kò sí nínú àṣàyàn ń wà nínú àtòsẹ̀sẹ̀ títí a fi dáhùn wọn tàbí tí wọ́n fi parí.
5. Sọ káàdì náà di tuntun láti ṣàyẹ̀wò ìbéèrè yẹn. Irinṣẹ́ `vaultcenter_review_status` ń dá ìdánimọ̀, ipò, àkókò àti iye tí a fọwọ́ sí padà nìkan. Ìwádìí gbogbogbò `vaultcenter_request_status` ti iṣẹ́ àkànṣe tí a tò lè dá àwọn orúkọ àti ìtọ́kasí tí a fọwọ́ sí padà pẹ̀lú. Kò sí èyíkéyìí nínú àwọn irinṣẹ́ wọ̀nyí tí ó ń pèsè iye tàbí fàṣẹ sí àwọn àṣẹ.

![Àyẹ̀wò nínú ohun èlò pẹ̀lú iṣẹ́ àkànṣe àgbéléwò kan nínú mẹ́ta tí a yàn](../assets/images/review-batch.png)

### Fi sórí àwọn oníbàárà lórí ẹ̀rọ {#instalar-nos-clientes-locais}

- **Codex àti Claude Code** lè lo àwòrán ilẹ̀ àpò tí a ṣàlàyé lókè. Tún ìlànà MCP bẹ̀rẹ̀ lẹ́yìn tí o bá ṣe ìmúdójúìwọ̀n àwọn fáìlì ìṣiṣẹ́. Fún ṣíṣí àdáṣe, fi `vaultcenter` àti `vaultcenter-desktop` ti ẹ̀yà kan náà sórí ẹ̀rọ nínú àpò ìgbẹ́kẹ̀lé kan náà.
- **Claude Desktop** ń fi káàdì hàn pẹ̀lú ètò `mcpServers` àti olùyan Linux lókè. Lórí Linux, fáìlì náà ni `~/.config/Claude/claude_desktop_config.json`. Ó lè ní àṣírí àwọn olùpèsè mìíràn, nítorí náà ṣàtúnṣe rẹ̀ fúnra rẹ má sì lẹ àkóónú rẹ̀ mọ́ ìfọ̀rọ̀wérọ̀. Tí oníbàárà bá tún ìsopọ̀ bẹ̀rẹ̀, tọpa àwọn ìbéèrè àtijọ́ ní tààràtà nínú VaultCenter.
- **ChatGPT Desktop àti Codex** pẹ̀lú àtìlẹ̀yìn fún [àwọn plugin lórí ẹ̀rọ](https://developers.openai.com/plugins/deploy/desktop-only) ń lo àpò `vaultcenter-widget` láti ojú ìwé àwọn ẹ̀yà, tí ó mú MCP App wá gẹ́gẹ́ bí plugin. Ó ń béèrè iṣẹ́ àkànṣe nípasẹ̀ Zenity ní ìbéèrè kọ̀ọ̀kan. Kọ́kọ́ ṣẹ̀dá àwòrán ilẹ̀ ní `~/.config/vaultcenter/projects.json` pẹ̀lú àṣẹ `0600` kí o sì ṣàyẹ̀wò àpò náà pẹ̀lú `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.3-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.3"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Tún ṣí oníbàárà náà kí o sì ṣàyẹ̀wò pé plugin náà ti ṣiṣẹ́. Tí olùpèsè fún àpò kọ̀ọ̀kan bá ti wà, yan ọ̀kan péré nínú wọn láti fi ìbéèrè kọ̀ọ̀kan ránṣẹ́. Àpò náà ní àwọn fáìlì ìṣiṣẹ́ àti àwọn ètò gbogbo ènìyàn ti plugin náà. Pa àwòrán ilẹ̀ náà mọ́ ní ìkọ̀kọ̀ lóde rẹ̀. Fi àpò tuntun sórí ẹ̀rọ ní ẹ̀yà kọ̀ọ̀kan. Láti ṣẹ̀dá àpò láti inú kóòdù, kọ́ àwọn fáìlì ìṣiṣẹ́ méjèèjì gẹ́gẹ́ bí [ìtọ́sọ́nà kíkọ́](install.md#compilar) kí o sì ṣe `bash scripts/package-widget.sh` pẹ̀lú àpò tuntun lóde ibi ìpamọ́ kóòdù.

## So iṣẹ́ àkànṣe lórí ẹ̀rọ mọ́ {#conectar-um-projeto-local}

Forúkọ iṣẹ́ àkànṣe àti àyíká sílẹ̀ nínú ohun èlò náà tàbí ṣe `vaultcenter -p editor -e dev init` nínú àpò iṣẹ́ àkànṣe náà. Ṣètò oníbàárà MCP pẹ̀lú ọ̀nà pípé fáìlì ìṣiṣẹ́ tí a fi sórí ẹ̀rọ. Àpẹẹrẹ ń lo àpótí ààbò lórí ẹ̀rọ àtìlẹ̀yìn, láìsí ìwọlé sí iṣẹ́ kan.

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

Lo olùlò àti àpò dátà kan náà pẹ̀lú ohun èlò náà. Fún àyè AWS tí a ti forúkọ sílẹ̀, fi `"-w", "equipe"` kún un ṣáájú `"-p"`. Ṣẹ̀dá ètò kan fún iṣẹ́ àkànṣe àti àyíká kọ̀ọ̀kan.

## Fọwọ́ sí ìbéèrè kan {#aprovar-um-pedido}

Fún àpẹẹrẹ, béèrè lọ́wọ́ AI láti ṣẹ̀dá `JWT_SECRET` nípasẹ̀ VaultCenter kí ó sì dúró de ìfọwọ́sí rẹ. Fún ẹ̀rí ìwọlé tí iṣẹ́ mìíràn gbé jáde, béèrè pé kí ó ṣe ìbéèrè fún ìforúkọsílẹ̀ àyípadà náà pẹ̀lú orúkọ.

1. AI ń gba ìdánimọ̀, ipò ìbéèrè àti àkókò ní ìṣẹ́jú-àáyá Unix. Ìbéèrè náà lè dé nígbà tí ohun èlò bá wà ní títì.
2. Ṣí àyè tó báramu nínú ohun èlò náà, wọ **Àwọn ìbéèrè AI** kí o sì ṣàyẹ̀wò iṣẹ́, iṣẹ́ àkànṣe, àpò, àyíká àti àwọn ìsopọ̀. Láti kọ̀, lo **Kọ̀**.
3. Láti fi ẹ̀rí ìwọlé ìta pamọ́, tẹ iye náà sínú pápá tí ó ní ààbò ti ohun èlò náà. Láti kó wọlé, yan fáìlì kan nínú iṣẹ́ àkànṣe kí o sì yan àwọn àyípadà nínú àfihàn. Láti so mọ́, yan kọ́kọ́rọ́ tó ti wà tàbí ṣàyẹ̀wò ìtọ́kasí tí a dábàá.
4. Ṣàyẹ̀wò ibi tí a ń lọ kí o sì jẹ́rìí ìfọwọ́sí pẹ̀lú ọ̀rọ̀ aṣínà rẹ àti àpótí ìbánisọ̀rọ̀ ẹ̀rọ. AI lè ṣàyẹ̀wò ìwé ẹ̀rí nípasẹ̀ ìdánimọ̀. Ìwádìí ìbéèrè tí a fọwọ́ sí nínú àkókò iṣẹ́ àkànṣe tí a tò nìkan ni ó ní àwọn orúkọ àti ọ̀nà àwọn ìsopọ̀ tí a fàṣẹ sí.

| Irinṣẹ́ | Àpẹẹrẹ ìtẹ̀wọlé | Ipa lẹ́yìn ìfọwọ́sí |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Ó ń ṣẹ̀dá báìtì 32 aláìlétò nínú VaultCenter, ó fi pamọ́ bí àmì hexadecimal 64, ó sì so àyípadà náà mọ́. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Ó fi iye tí o fún un nínú ohun èlò pamọ́ ó sì so ó mọ́. |
| `vaultcenter_import` | `{}` | Ó ń kó àṣàyàn tí a ṣe nínú ohun èlò wọlé, ó sì so ó mọ́. Aṣojú kò sọ ọ̀nà fáìlì náà, kò sì gba àfihàn. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Ó so kọ́kọ́rọ́ kan nínú àyè kan náà mọ́. AI lè dábàá ìtọ́kasí tí a mọ̀, fún àpẹẹrẹ `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Ó ń ṣàyẹ̀wò ìbéèrè náà nínú àyè, iṣẹ́ àkànṣe àti àyíká kan náà. Kì í fọwọ́ sí tàbí tún ìbéèrè náà ṣe. |

Láti ṣẹ̀dá, fi pamọ́ tàbí so kọ́kọ́rọ́ mọ́, yan orúkọ àyípadà tí kò tíì ní onítọ̀hún nínú àyíká náà. Kíkó wọlé ń pa àwọn ìsopọ̀ tó wà mọ́, ó sì jẹ́ kí a tún lo àwọn ìtọ́kasí pẹ̀lú iye kan náà. Nínú àpótí ààbò lórí ẹ̀rọ, àfihàn ń fi wé títí dé kọ́kọ́rọ́ 60 láti dábàá àwọn tí ó tún ṣẹlẹ̀. Nínú àyè AWS, àfihàn kì í ṣàyẹ̀wò gbogbo àpótí ààbò láti wá àwọn iye tó dọ́gba.

Lórí ojú ìwé tí ó wà nísàlẹ̀, àyípadà àkọ́kọ́ ń tún lo kọ́kọ́rọ́ tó ti wà, ìkejì ń ṣẹ̀dá kọ́kọ́rọ́ kan, ìkẹta sì wà lóde kíkó wọlé. Oníbàárà MCP ń gba àwọn ìsopọ̀ méjì tí a yàn nìkan lẹ́yìn ìfọwọ́sí.

![Àfihàn kíkó wọlé nínú ohun èlò pẹ̀lú iṣẹ́ àkànṣe àgbéléwò àti àwọn iye tí a fi pamọ́](../assets/images/pedidos-da-ia.png)

Ìbéèrè náà lè wà ní ìdúró (`pending`), ní ṣíṣe (`processing`), tí a fọwọ́ sí (`approved`), tí a kọ̀ (`rejected`), tí ó ti parí (`expired`), tí ó ti di àtijọ́ (`stale`) tàbí tí ó ti kùnà (`failed`). Àwọn ìbéèrè tí ó wà ní ìdúró ń parí láàrín ìṣẹ́jú 15. Ààlà jẹ́ ìbéèrè 50 tí ó ṣí fún àyè kọ̀ọ̀kan. Ìwé ẹ̀rí wà fún títí dé wákàtí 24 lẹ́yìn ìṣẹ̀dá. Tí ìkùnà bá wà, ṣàyẹ̀wò àpótí ààbò kí o tó tún iṣẹ́ náà ṣe.

Yíyí àwọn ìsopọ̀ padà ń fagilé àwọn àṣẹ ìṣiṣẹ́ nínú àyíká yẹn. Tún olùpèsè MCP bẹ̀rẹ̀ láti ṣiṣẹ́ pẹ̀lú àtúnyẹ̀wò tuntun. Àkókò iṣẹ́ tẹ́lẹ̀ ṣì lè ṣàyẹ̀wò ìwé ẹ̀rí nípasẹ̀ ìdánimọ̀. Àwọn ìbéèrè kò jẹ́ kí a ka àwọn iye, fọwọ́ sí, kó àwọn kọ́kọ́rọ́ jáde, yan àwọn fáìlì tàbí kọ àwọn iye tí a gbà nípasẹ̀ ìlànà náà.

## Dán an wò pẹ̀lú dátà àgbéléwò {#testar-com-dados-ficticios}

Fi [CLI](cli.md) sórí ẹ̀rọ, ṣe `vaultcenter demo` lẹ́ẹ̀kan kí o sì forúkọ olùpèsè kan lórí ẹ̀rọ sílẹ̀ nínú oníbàárà MCP. Àpẹẹrẹ tó wà nísàlẹ̀ ń lo ìgbékalẹ̀ àwọn oníbàárà pẹ̀lú abala `mcpServers`. Lo ọ̀nà pípé ìfisórí ẹ̀rọ fáìlì ìṣiṣẹ́ tí o gbẹ́kẹ̀lé.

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

Béèrè lọ́wọ́ aṣojú láti pe `vaultcenter_status`. Ìfihàn náà bẹ̀rẹ̀ pẹ̀lú àyípadà kan. Ṣe `vaultcenter -w demo save /demo/shared/openai --expected-version 1` nínú pròfáìlì ìfihàn tuntun láti ṣe àfarawé pípààrọ̀ kọ́kọ́rọ́. Ìwádìí àìsàn tó kàn ń dá ìtọ́kasí tí ó ti di àtijọ́ mọ̀. `vaultcenter_run` ń sọ ẹ̀yà àgbéléwò di tuntun. Àwọn irinṣẹ́ márùn-ún ti àtòsẹ̀sẹ̀ ìfọwọ́sí máa ń farahàn nínú àwọn àyè lórí ẹ̀rọ tàbí AWS nìkan.

## Àwọn irinṣẹ́ mìíràn {#outras-ferramentas}

| Irinṣẹ́ | Ìtẹ̀wọlé | Ipa |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Ó dá `ok`, iye àti àwọn orúkọ àwọn àyípadà tí kò sí tàbí tí ó ti di àtijọ́ padà. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Ó ń forúkọ ìbéèrè onírúkọ sílẹ̀ nínú ìgbòkègbodò lórí ẹ̀rọ. Kì í fúnni ní ìwọlé tàbí fi ìránṣẹ́ ránṣẹ́. |
| `vaultcenter_run` | `{}` | Ó farahàn nígbà tí iṣẹ́ àtìpọ̀ bá wà nínú ètò nìkan. Ó dá àṣeyọrí tàbí ìkùnà padà, láìsí èsì ìlànà. |

Lo àwọn ìdánimọ̀ bíi `MODEL_KEY` nínú àwọn ìbéèrè. Irinṣẹ́ àtijọ́ `vaultcenter_request_access` kàn ń ṣẹ̀dá àkọsílẹ̀ nínú ìgbòkègbodò. Láti béèrè fún ìyípadà pẹ̀lú ìfọwọ́sí nínú ohun èlò, lo àwọn irinṣẹ́ àtòsẹ̀sẹ̀.

## So iṣẹ́ kan mọ́ {#vincular-uma-tarefa}

Yan ètò tí ó ní àkókò díẹ̀, láìsí ìtẹ̀wọlé alábáṣepọ̀. Ṣàyẹ̀wò ibi ìpamọ́ kóòdù, fáìlì ìṣiṣẹ́, àwọn àkọsílẹ̀ àti àwọn ìgbẹ́kẹ̀lé. Àṣẹ náà ń gba àwọn iye nínú àyíká, gẹ́gẹ́ bí ìlànà ọmọ èyíkéyìí tí ó jogún wọn. Ó ṣì lè wọ àwọn fáìlì àti nẹ́tíwọ́ọ̀kì gẹ́gẹ́ bí àwọn àṣẹ ẹ̀rọ ìṣiṣẹ́.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Lẹ́yìn náà, lo àwọn àríyànjiyàn kan náà nínú ètò olùpèsè.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Ní ìṣiṣẹ́ kọ̀ọ̀kan, ọkàn ètò náà ń ṣàyẹ̀wò àtúnyẹ̀wò iṣẹ́ àkànṣe, ìdánimọ̀ àpò, fáìlì ìṣiṣẹ́ àti SHA-256 rẹ̀, àwọn àríyànjiyàn, àwọn àyípadà àti àkókò. Ìfọwọ́sí wà fún ìṣẹ́jú 60 ní àtìlẹ̀yìn. Ṣàlàyé àlàfo láti 1 sí 1440 pẹ̀lú `approve --ttl-minutes 15 -- ...`. Títì fèrèsé kò fagilé àṣẹ tó wà ní agbára. Olùpèsè náà ń dì àtúnyẹ̀wò mú ní ìbẹ̀rẹ̀. Tí àwọn ìsopọ̀ bá yí padà, tún MCP bẹ̀rẹ̀ kí o sì ṣàtúnyẹ̀wò àwọn àṣẹ.

Ìlànà náà ń bẹ̀rẹ̀ pẹ̀lú àyíká mímọ́, àwọn àyípadà tí a fàṣẹ sí nìkan àti, lórí Unix, `PATH` tí a dì mú. Ipò aṣojú kọ àwọn àyípadà ìṣàkóso, ó ń sọ àwọn ìṣàn mẹ́ta ti ìlànà náà nù, ó sì dín ìṣiṣẹ́ kù sí ìṣẹ́jú márùn-ún. Aṣojú gba èsì nìkan. Iṣẹ́ náà wà nínú àkọsílẹ̀ àkójọ lórí ẹ̀rọ.

Láti dènà àwọn ìṣiṣẹ́ tuntun, ṣe `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Fífagilé kì í parí ìlànà tí ó ti gba àwọn àyípadà. Yíyí àwọn ìsopọ̀ padà tún ń mú àwọn ìfọwọ́sí àtijọ́ di aláìlágbára.

## Ààlà ìgbẹ́kẹ̀lé {#fronteira-de-confianca}

- Ṣètò olùpèsè náà ní ibi tí olóhun ń darí, lóde àwọn ibi ìpamọ́ kóòdù ẹlòmíràn. Lo ìlànà kan fún àyíká kọ̀ọ̀kan àti ìdánimọ̀ AWS pẹ̀lú ìwọlé tí ó kéré jù lọ.
- Tí aṣojú náà bá tún ní ìwọlé tí kò láàlà sí tẹ́mínà, pròfáìlì AWS tàbí àwọn fáìlì olùlò, ó lè ṣe nǹkan lóde àwọn ààlà ìlànà náà. Yà aṣojú náà sọ́tọ̀ kúrò lọ́dọ̀ olùlò tí ó ń pa àwọn ẹ̀rí ìwọlé mọ́ nígbàkigbà tí ewu yẹn bá wà.
- Lo `vaultcenter_run` pẹ̀lú àwọn iṣẹ́ tí o gbẹ́kẹ̀lé nìkan. Olùpèsè náà ń dáhùn ìbéèrè kan ní ìgbà kan, ó sì ń dúró de ìparí iṣẹ́ náà tàbí ààlà ìṣẹ́jú márùn-ún.
- Ìbánisọ̀rọ̀ ń lo ìránṣẹ́ JSON-RPC kan fún ìlà kọ̀ọ̀kan, pẹ̀lú ààlà 64 KiB fún ìránṣẹ́ tí a gbà. Oníbàárà bẹ̀rẹ̀ pẹ̀lú `initialize` àti `notifications/initialized`. Olùpèsè náà kì í ṣí ibùdó nẹ́tíwọ́ọ̀kì.
