---
title: Baprogramɛ ya local
---

# Baprogramɛ ya local na Linux

Binaire `vaultcenter-app`, ya soki olingi, ebandisaka baprogramɛ ekangani na misala ya développement ya esika ya kobomba bafungola. Mokambi ya kofre akotalaka yango na terminal. Ndingisa oyo ezali na yango moko, ekeseni na bandimisi ya ba commande ya MCP, mpe etiaka bisaleli na serveur MCP te.

## Liboso ya kosalela {#antes-de-usar}

Salelá kaka na session ya moto moko mpe na adaptateur oyo otalaki code na yango. Adaptateur moko na moko ezali programɛ ya Python ya local. Ezwaka ntalo ya ba variable na environnement. Code ya application mpe misala ya mwana ekoki kozwa bafungola. Poná kaka bankombo oyo esengeli mpe longolá ba variable na environnement ya misala ya mwana oyo esalelaka yango te. Mosala nyonso ya mosaleli moko oyo ekoki kobandisa mobandisi ekoki kosɛnga profil oyo endimami. Batelá mpe compte yango ya système.

Mobandisi etalaka nzela, lolenge ya folda, baliyanganisi, interprétɛr, adaptateur mpe bafichier oyo ezali na liste ya profil. Botali etalaka na ndenge ya otomatikɛ ba dépendance nyonso te mpe ekangi te ete mosala mosusu ya compte moko abongola bafichier na mbala moko. Salelá bafolda ya moko mpe tika misala oyo esalelaka code ya moto mosusu na botali te. Kokabola réseau esengeli kosalema na vérificateur ya mosala na mosala. Option `check` ekangaka entrée ya ebandeli mpe ebwakaka sorti.

## Bongisa profil {#preparar-um-perfil}

Salá na `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Tiá binaire na folda ya moko oyo ebatelami. Salá folda ya moko na `~/.local/lib/vaultcenter/consumers/` mpo na baadaptateur na yo. Fichier moko na moko esengeli kozala na ndingisa `0600` to `0700`. Python ya système esalelaka fichier na `-I -B`. Interprétɛr ya ba commande ezali te kati na mobandisi mpe adaptateur.

Bombá mwango na JSON ya moko, libanda ya dépôt. Salelá banzela ya mobimba ya solo. Ndakisa ekanisi ete mosala ekomisami já na mabele `dev`.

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

Soki champ `names` ezali te to ezali na eloko te, ezali kokotisa baliyanganisi nyonso. Champ `source` elakisi fichier oyo esalelami na kokokanisa ya liboso. Soki `forward` ebandi, adaptateur esengeli kotala ba argument liboso ya kosalela yango. Ndimá programɛ ya moto nyonso te, commande ya shell te, folda ya ba plugin te to fichier ya configuration oyo mobengi apɔní te. Tiá bafungola na ba argument te.

## Tala mpe ndima {#conferir-e-autorizar}

Na ndimisi ya local, komá `ATIVAR` mpe salelá mot de passe ya VaultCenter. Kokoma ezali komonana te. Okoki komeka mbala misato na botali moko to kopina Enter na champ ya mpamba mpo na kolongola.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Option `--compare` etalaka ntalo ekangani na kofre mpe na fichier ya ebandeli liboso ya kokoma bandingisa. Bokeseni moko ekangaka lisanga mobimba. Botali oyo ebongi esengeli kofungola mokotisi ya application na kopi ya moko ya configuration, na bikolo oyo etiami na esika mosusu te. Talá ebimeli liboso ya kolongola bikolo yango na ebandeli. Bombá kopi ebombami na kobomba mabombi mpe meká lisusu nsima ya kobongola.

Mpo na kokotisa ba profil ya kosalela ya ntango nyonso, talá mwango moko mpe ndimá na `--checks-only` te. Ntango ya ebandeli ezali ngonga 24. Option `--until-revoked` ya polele ebatelaka ba profil endimami kino kolongola to kobongwana ya baliyanganisi. Nsima ya kopetola bafichier, tiká `--compare` ntango ozali kozongisa. Kobongola fichier ekangami ekangaka kosala kino botali ya sika.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Kolongola ndingisa etalelaka kosala ya sika. Misala oyo ezali já ekoki kokoba na bafungola ya liboso kino ebandisami lisusu. Ba profil ekendaka na kopi oyo ekoki komema ya kofre te. Batelá mwango mpe baadaptateur na esika ekeseni mpe talá bandingisa ntango ozongisi installation.

## Kobakisa ba identifiant nsima ya kozonga {#acrescentar-identificadores-depois-da-migracao}

Ntango identifiant ya polele ezali na makomi moko na elembo ya botali, bombá ba référence ekeseni. Na ndenge wana, kobongola elembo ebongoli identifiant te. Bongisá mwango na ba profil nyonso ya mosala moko, folda moko mpe fichier ya ebandeli moko. Salelá `review` liboso ya `approve` na option `--add-id=EXAMPLE_CLIENT_ID`. Option ekoki kosalelama mbala ebele mpo na bankombo oyo esilaka na `_CLIENT_ID` to `_ACCESS_KEY_ID`. Variable moko na moko ezwaka référence na yango moko na `/local/<projeto>/dev/`.

Botali emonisi bankombo mpe bisika ya kokende. Fichier esengeli kotikala ndenge moko kino ndimisi. Botali ya sika ya mosala ekitisaka bandingisa ya liboso mpe ekomaka kaka ba profil oyo endimami. Mosala yango elongoli bikolo na fichier ya ebandeli te. Meká lisusu na configuration ya pɛtɛ liboso ya kobongola fichier. Bongisá bamanifeste mpe bakopi nsima ya mbongwana.
