---
title: Bajɛnti mpe MCP
---

# VaultCenter mpo na bajɛnti na nzela ya MCP

Serveur ezali kosolola [MCP na stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Yo otiaka espace, mosala, mabele ya mosala mpe, soki esengeli, mosala moko kaka na configuration ya client. AI ekoki kosɛnga mbongwana na baliyanganisi. Ndimisi esalemaka na application. Tindá elembo ya kokɔta na lisolo te ata mbala moko.

[Kobongola fungola](rotation.md) mpe [bisika ya STS](temporary-sessions.md) esɛngaka ndimisi ya local libanda ya MCP. Ajɛnti akoki kobongisa manaka, kobimisa session ya AWS to kozwa fungola ya mokambi te. Mosala oyo endimami liboso esalelaka kopi ya sikoyo na mbala oyo ekoya. Talá programɛ mpe ba dépendance na yango liboso ya kopesa nzela yango.

## Salelá misala ebele ya local na configuration moko {#usar-varios-projetos-locais-com-uma-configuracao}

Soki client ebandisi processus ya MCP na folda ya mosala, komisá serveur na `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Ndenge oyo esalelaka kaka esika ya kobomba bafungola, na mabele `dev`, na kosala ba commande te. Serveur ekoboya `-w`, `-p`, mabele mosusu mpe misala nsima ya `--`.

Bombá mwango na folda ya moko libanda ya ba dépôt. Na Unix, fichier esengeli kozala ya mosaleli na yo, na ndingisa `0600`, mpe fichier ya pɛtɛ na lien te. Salelá banzela ya mobimba ya ndenge, lokola ya `pwd -P`, mpe identifiant moko kaka mpo na folda moko na moko. Tiá kaka misisa oyo olingi kondima. Monene ya fichier ezali 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Na ba client oyo ezali na eteni `mcpServers`, configuration ezali boye.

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

Processus epona mosisa oyo ezali mpenza ya mosala ntango ebandi. Na ndakisa, `editor/api/src` esalelaka `editor-api`, `editor/docs` esalelaka `editor` mpe `editor-old` ezali libanda ya mwango. Soki ezali na likambo oyo ekokani te, MCP ekangani na liste ya bisaleli ya mpamba, kofungola katalogi te. Fichier moko te na kati ya dépôt epona esika. Ajɛnti akoki kobongola yango na ba argument te. Komisama na identité moko na folda mosusu ekangaka boyokani.

Na ebandeli, folda moko na moko ezali na bafolda na yango ya kati. Salelá `"exact": true` na bafolda oyo ekangisaka misala ya moko na moko. Na ndakisa, `site` endimami mpe `site/cliente` etikali na bisaleli te, ata mwango ezali na mosisa monene koleka. Likambo ya polele ya molai koleka ezali naino na nguya. Soki folda moko elongolami, banzela mosusu etikali. Longolá likambo ya kala mpo nzela yango esalelama lisusu te.

Liboso ya komisa ya liboso, mikano minei ya masɛngi ya liste, botali ya recu mpe botali ya local ezali. Talá na app kosala ya mosala, folda mpe liyanganisi ya liboso. Ntango ondimi, app ekomaka mosala mpe baliyanganisi elongo. Koboya to kotika ete esila ekotika folda na komisama te. Nsima ya ndimisi, session ya ebandeli ekotala naino recu. Zongá kokangisa mpo na kosala na baliyanganisi ya sika.

Esika ezali elandaka folda ya processus ntango ebandi. Ntango obongoli mosala to ozali kobongisa mwango, kangá processus mpe kangisá lisusu. Soki client ebandaka ntango nyonso na folda moko to esalelaka processus moko na misala ebele, salelá sélécteur ya local to bongisá serveur ya polele mpo na mosala moko na moko.

### Pona mosala na masɛngi nyonso na Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Na client oyo ezali na folda ya mosala ya kotyela motema te, lokola Claude Desktop, salelá ba argument oyo na esika ya yango ya liboso.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Sélécteur atalelaka folda ya sikoyo te. Mpo na masɛngi nyonso ya kosala, komisa fungola, kotinda to liyanganisi, VaultCenter efungolaka liste ya local ya misala na `/usr/bin/zenity`. Talá mosala mpe folda. Kopona esika ya kokende etiaka kaka masɛngi na liste. Ndimisi etikalaka na application. Kolongola, kotika fenɛtɛlɛ efungwama ntango ya bisekondi 45 to komeka na interface graphique te ekangaka masɛngi.

Client ezwaka identifiant, etat mpe ntango. Carte emonisi mpe motángo nsima ya ndimisi. Mwango mpe baliyanganisi ezali libanda ya eyano. Botali endimaka kaka identifiant 50 ya sika oyo boyokani moko ebimisi. Kokangisa lisusu ekangaka botali yango. Diagnostic ya mobimba, masɛngi ya nzela ya moko to kosala mosala ezali te na ndenge oyo.

## MCP App mpe botali ya lisanga {#widget-e-revisao-em-lote}

Uta kopi 0.5.0, VaultCenter ezali na [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) na serveur ya local: carte ya botali oyo emonanaka kati ya lisolo. Na bakopi ya kala, ebengamaki widget. Ressource `ui://vaultcenter/review.html` esalelaka protocole MCP Apps mpe endimaka pont ya ba widget ya OpenAI, boye carte moko esalelami na Claude mpe Codex. Esalaka na serveur HTTP te, tunnel te mpe compte ya nuage te. Komonana etalelaka client mpe kopi: na terminal, masɛngi emonanaka lokola makomi. Configuration ya local na `stdio` esengeli kozala na komputɛr oyo ezali na kofre. Ekangisaka lisolo ya mosika na komputɛr te.

Carte esalelaka mbala, police mpe bilembo ya app mpe elandaka thème ya polele to ya molili ya client. Emonisi etat ya masɛngi, ntango mpe motángo endimami, bankombo ya ba variable, banzela to ntalo te ata mbala moko.

![Carte ya MCP App na masɛngi ya lokuta ezali kozela mpe bouton Talá na komputɛr oyo](../assets/images/review-widget.png)

1. Sɛngá kotinda na mosala to liyanganisi ya référence oyo ezali já. Masɛngi esilaka nsima ya miniti 15. Lakisá AI VaultCenter mpe sɛngá ete afungola fichier te to amonisa contenu na yango te.
2. Na carte, fina **Talá na komputɛr oyo**. Soki client emonisi kaka makomi, sɛngá ete abenga `vaultcenter_review` na identifiant ya masɛngi to fungolá **Esika ya kobomba bafungola → Masɛngi ya AI → Tala lisanga**. Fungolá kofre na fenɛtɛlɛ natif. Talá mosala oyo emonisami mpe masɛngi mosusu oyo ezali kati.
3. Botali ekangisaka kino misala 20 ya local ekeseni na `dev`. Mpo na kotinda moko na moko, app ezali komeka `.env` ya mosisa mpe, soki ezali te, fichier moko kaka oyo esilaka na `.env`. Soki ozali na ntembe, poná fichier na application. Salelá **Poná makanisi** mpe talá bankombo. Liyanganisi na référence ya polele esɛngi ete ofina esika ya mosala to ya variable. Mpo na kopona référence mosusu to koluka bafungola ndenge moko na kofre, salelá botali ya moko na moko.
4. Fina **Kozongela**, talá misala oyo ekotikala libanda, bafichier mpe bisika ya kokende. Talá ndimisi, komá mot de passe ya local mpe poná **Ndima nyonso elongo**. Talá dialogue ya système. Mosala ekangami na libunga ya liboso ya kokoma mpe ebatelaka oyo endimami já. Masɛngi libanda ya liste etikalaka na liste kino esalemi to esila.
5. Bongisá carte mpo na kotala masɛngi yango. Esaleli `vaultcenter_review_status` epesaka kaka identifiant, etat, ntango mpe motángo endimami. Botali ya mobimba `vaultcenter_request_status` ya mosala oyo ekangami ekoki mpe kopesa bankombo mpe ba référence endimami. Esaleli moko te epesi ntalo to endimi ba commande.

![Botali na application na mosala moko na misato ya lokuta oyo epesami](../assets/images/review-batch.png)

### Kotia na ba client ya local {#instalar-nos-clientes-locais}

- **Codex mpe Claude Code** ekoki kosalela mwango na folda oyo elimbolami likolo. Bandisá lisusu processus ya MCP nsima ya kobongisa ba binaire. Mpo na kofungola ya otomatikɛ, tiá `vaultcenter` mpe `vaultcenter-desktop` ya kopi moko na folda moko ya motema.
- **Claude Desktop** emonisi carte na configuration `mcpServers` mpe sélécteur ya Linux ya likolo. Na Linux, fichier ezali `~/.config/Claude/claude_desktop_config.json`. Ekoki kobomba bisekele ya baserveur mosusu, yango wana bongisá yo moko mpe tiká contenu na lisolo te. Soki client ebandisi lisusu boyokani, landá masɛngi ya liboso na VaultCenter moko.
- **ChatGPT Desktop mpe Codex** na lisungi ya [ba plugin ya local](https://developers.openai.com/plugins/deploy/desktop-only) esalelaka paki `vaultcenter-widget` ya lokasa ya bakopi, oyo ememaka MCP App lokola plugin. Esɛngaka mosala na Zenity na masɛngi nyonso. Salá liboso mwango na `~/.config/vaultcenter/projects.json` na ndingisa `0600` mpe talá paki na `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Fungolá lisusu client mpe talá soki plugin esalaka. Soki serveur na folda ezali já, poná kaka moko na yango mpo na kotinda masɛngi nyonso. Paki ezali na ba binaire mpe bobongisi ya polele ya plugin. Batelá mwango na yo na esika ya moko libanda na yango. Tiá paki ya sika na kopi nyonso. Mpo na kosala paki uta na code, salá fichier mibale ya kosala na [motambwisi ya kosala](install.md#compilar) mpe salá `bash scripts/package-widget.sh` na folda ya sika, libanda ya dépôt.

## Kokangisa mosala ya local {#conectar-um-projeto-local}

Komisá mosala mpe mabele ya mosala na application to salá `vaultcenter -p editor -e dev init` na folda ya mosala. Bongisá client MCP na nzela ya mobimba ya binaire oyo etiami. Ndakisa esalelaka esika ya kobomba bafungola ya ebandeli, na nzela ya mosala te.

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

Salelá mosaleli moko mpe folda ya makambo ya application. Mpo na espace ya AWS ekomisami já, tiá `"-w", "equipe"` liboso ya `"-p"`. Salá configuration moko mpo na mosala moko na moko mpe mabele moko na moko.

## Ndima masɛngi {#aprovar-um-pedido}

Na ndakisa, sɛngá AI asala `JWT_SECRET` na VaultCenter mpe azela ndimisi na yo. Mpo na elembo oyo service mosusu ebimisi, sɛngá ete asɛnga komisa variable na nkombo.

1. AI ezwaka identifiant, etat ya masɛngi mpe ntango na bisekondi ya Unix. Masɛngi ekoki koya ntango application ekangami.
2. Fungolá espace oyo ebongi na application, kɔtá na **Masɛngi ya AI** mpe talá likambo, mosala, folda, mabele ya mosala mpe baliyanganisi. Mpo na koboya, salelá **Boya**.
3. Mpo na kobomba elembo ya libanda, komá ntalo na champ oyo ebatelami ya app. Mpo na kotinda, poná fichier na kati ya mosala mpe poná ba variable na aperçu. Mpo na kokangisa, poná fungola oyo ezali já to talá référence oyo epesami.
4. Talá esika ya kokende mpe ndimá na mot de passe na yo mpe dialogue ya système. AI ekoki kotala recu na identifiant. Kaka botali ya masɛngi endimami na session ya mosala oyo ekangami ezali na bankombo mpe banzela ya baliyanganisi endimami.

| Esaleli | Ndakisa ya entrée | Ntina nsima ya ndimisi |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Esalaka bytes 32 ya mbalakaka na VaultCenter, ebombaka yango lokola bilembo 64 ya hexadécimal mpe ekangisaka variable. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Ebombaka mpe ekangisaka ntalo oyo yo opesi na app. |
| `vaultcenter_import` | `{}` | Etindaka mpe ekangisaka oyo oponi na app. Ajɛnti alakisaka nzela ya fichier te mpe azwaka aperçu te. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Ekangisaka fungola ya espace moko. AI ekoki kopesa makanisi ya référence oyo eyebani, na ndakisa `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Etalaka masɛngi na espace, mosala mpe mabele ya mosala moko. Endimaka to ebongoli masɛngi te. |

Mpo na kosala, kobomba to kokangisa fungola, poná nkombo ya variable oyo ezali naino na mabele yango te. Kotinda ebatelaka baliyanganisi oyo ezali já mpe epesaka nzela ya kosalela lisusu ba référence oyo ezali na ntalo moko. Na esika ya kobomba bafungola, aperçu ekokanisaka kino bafungola 60 mpo na kolakisa oyo ezali mbala mibale. Na espace ya AWS, aperçu etalaka na kofre te mpo na koluka ntalo ndenge moko.

Na ecran ya nsima, variable ya liboso esalelaka fungola oyo ezali já, ya mibale esalaka fungola mpe ya misato etikali libanda ya kotinda. Client MCP ezwaka kaka baliyanganisi mibale oyo oponi nsima ya ndimisi.

![Aperçu ya kotinda na application na mosala ya lokuta mpe ntalo ebombami](../assets/images/pedidos-da-ia.png)

Masɛngi ekoki kozala ezali kozela (`pending`), ezali kosalema (`processing`), endimami (`approved`), eboyami (`rejected`), esili (`expired`), ya kala (`stale`) to ebuki (`failed`). Masɛngi oyo ezali kozela esilaka nsima ya miniti 15. Monene ezali masɛngi 50 efungwami na espace moko. Recu ezali kino ngonga 24 nsima ya kosalema. Soki ebuki, talá kofre liboso ya kosala yango lisusu.

Kobongola baliyanganisi elongolaka bandingisa ya ba commande na mabele yango. Bandisá serveur MCP lisusu mpo na kosala na botali ya sika. Session ya liboso ekoki naino kotala recu na identifiant. Masɛngi epesaka nzela te ya kotanga ntalo, kondima, kolakisa bafungola, kopona bafichier to kokoma ntalo oyo protocole epesi.

## Meká na ba données ya lokuta {#testar-com-dados-ficticios}

Tiá [CLI](cli.md), salá `vaultcenter demo` mbala moko mpe komisá serveur ya local na client MCP. Ndakisa ya nsima esalelaka ndenge ya ba client oyo ezali na eteni `mcpServers`. Salelá nzela ya mobimba ya kotia binaire ya motema.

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

Sɛngá ajɛnti abenga `vaultcenter_status`. Démo ebandi na variable moko. Salá `vaultcenter -w demo save /demo/shared/openai --expected-version 1` na profil ya démo ya sika mpo na komeka kobongwana. Diagnostic oyo ekoya elakisi référence ya kala. `vaultcenter_run` ebongisi kopi ya lokuta. Bisaleli mitano ya liste ya ndimisi emonanaka kaka na bisika ya local to ya AWS.

## Bisaleli mosusu {#outras-ferramentas}

| Esaleli | Entrée | Ntina |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Epesaka `ok`, motángo mpe bankombo ya ba variable oyo ezali te to ezali ya kala. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Ekomaka masɛngi na nkombo na misala ya local. Epesaka nzela te mpe etindaka mikanda te. |
| `vaultcenter_run` | `{}` | Emonanaka kaka soki mosala oyo ekangami ezali na configuration. Epesaka libɔndisi to libunga, sorti ya processus te. |

Salelá ba identifiant lokola `MODEL_KEY` na masɛngi. Esaleli ya kala `vaultcenter_request_access` esalaka kaka rekɔrde na misala. Mpo na kosɛnga mbongwana na ndimisi na application, salelá bisaleli ya liste.

## Kokangisa mosala {#vincular-uma-tarefa}

Poná programɛ ya ntango moke, na entrée oyo ezali na bosolo te. Talá dépôt, fichier ya kosala, bascripte mpe ba dépendance. Commande ezwaka ntalo na environnement, lokola processus nyonso ya mwana oyo ezwi yango. Ekoki naino kokɔta na bafichier mpe réseau na ndenge ya ndingisa ya système.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Na nsima, salelá ba argument moko na configuration ya serveur.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Na kosala nyonso, ntina etalaka kopi ya mosala, identité ya folda, fichier ya kosala mpe SHA-256 na yango, ba argument, ba variable mpe ntango. Ndimisi ezali mpo na miniti 60 na ebandeli. Pesá ntango ya 1 kino 1440 na `approve --ttl-minutes 15 -- ...`. Kokanga fenɛtɛlɛ elongoli ndingisa ekokaki te. Serveur etiaka kopi ntango ebandi. Soki baliyanganisi ebongwani, bandisá MCP lisusu mpe talá bandingisa.

Processus ebandi na environnement ya pɛtɛ, na ba variable endimami kaka mpe, na Unix, `PATH` ekangami. Ndenge ya ajɛnti ekoboyaka ba variable ya bokambi, ebwakaka mikolo misato ya processus mpe ekangaka kosala na miniti mitano. Ajɛnti azwaka kaka ebimeli. Mosala ekomami na katalogi ya local.

Mpo na kokanga kosala ya sika, salá `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Kolongola ndingisa ekangi processus oyo ezwi ba variable já te. Kobongola baliyanganisi elongolaka mpe bandimisi ya liboso.

## Mokonzi ya motema {#fronteira-de-confianca}

- Bongisá serveur na esika oyo mokonzi akambi, libanda ya ba dépôt ya moto mosusu. Salelá processus moko mpo na mabele moko mpe identité ya AWS ya nzela moke.
- Soki ajɛnti azali mpe na nzela ya kokɔta na terminal, profil ya AWS to bafichier ya mosaleli, akoki kosala libanda ya mikangami ya protocole. Kabolá ajɛnti na mosaleli oyo abatelaka bafungola ntango nyonso oyo likama yango ezali.
- Salelá `vaultcenter_run` kaka na misala ya motema. Serveur eyanolaka masɛngi moko na mbala moko mpe ezelaka kosila ya mosala to mokangami ya miniti mitano.
- Boyokani esalelaka mokanda moko ya JSON-RPC na milɔngɔ moko, na mokangami ya KiB 64 mpo na mokanda moko na moko oyo ezwami. Client ebandi na `initialize` mpe `notifications/initialized`. Serveur efungoli port ya réseau te.
