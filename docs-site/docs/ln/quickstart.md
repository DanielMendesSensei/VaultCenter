# Mikano ya liboso

Mwango oyo ememaka yo uta kofungola ya liboso kino programɛ ezwi fungola ya malamu. Ezwaka miniti zomi boye. Soki olingi liboso komona app ezali kosala, banda na [démo na ba données ya ndakisa](#experimentar-com-dados-de-exemplo).

## Salá mot de passe ya local {#criar-a-senha-local}

Fungolá VaultCenter na session na yo ya graphique mpe salá mot de passe ya bilembo 12 soko koleka. Ezali kofungola fenɛtɛlɛ mpe kobatela misala ya ntina, na app mpe na terminal. Moto oyo azalaki kosalela kopi 0.1 akɔtaka na mot de passe moko.

Lokota elandaka lokota ya système na mbala ya liboso ya kofungola. Mpo na kobongola yango, salelá sélécteur na ecran ya kokɔta to, na nsima, na **Bobongisi**.

## Bomba fungola ya liboso {#guardar-a-primeira-chave}

1. Na **Esika ya kobomba bafungola**, fungola **Bafungola** mpe fina **Sekele ya sika**. Soki kofre ezali na eloko te, bouton ebengami **Salá fungola**.
2. Na **Nzela ya kobomba biloko**, poná nkombo oyo emonisi fungola ezali mpo na nini, na ndakisa `/local/shared/model`. Tiká ntalo na **Ntalo ya ntina**.
3. Bombá. Fungola emonani na liste na kopi `v1`.

Mpo na kotala ntalo na nsima, **Lakisá fungola** emonisi contenu mpo na bisekondi 15, mpe **Kopiá fungola** ezali komeka kolongola kopi na presse-papiers nsima ya bisekondi 30. Misala mibale yango esɛngaka mot de passe ya local.

Mpo na komema fichier mobimba, salelá **Kotinda dossier .env**. App emonisi nkombo, elakisi oyo ezali mbala mibale mpe epesi yo nzela ya kopona esika ya variable moko na moko. Fichier ya ebandeli ezali kaka na esika na yango, mpe kotinda ndima te kobongola ntalo mosusu oyo ebombami já.

!!! warning "Chaveiro esengeli kozala"
    Na Linux, kofre esalelaka Secret Service ya session, lokola GNOME Keyring. Soki app eyebisi ete chaveiro ezali te, fungolá chaveiro mpe meká lisusu. Tala [Kosilisa mikakatano](troubleshooting.md#chaveiro-indisponivel).

## Kangisa fungola na mosala {#ligar-a-chave-a-um-projeto}

1. Na **Misala**, tiká folda ya mosala mpe mabele ya mosala, mbala mingi `dev`.
2. Fina **Liyanganisi** mpe kangisá nkombo oyo programɛ ezali kozela, lokola `MODEL_KEY`, na nzela `/local/shared/model`.
3. Salá lisusu na mosala mosusu, soki olingi. Mosala moko na moko ekoki kosalela nkombo mosusu mpo na fungola moko.

| Mosala | Variable oyo ezwami | Ebandeli |
| --- | --- | --- |
| Éditɛr | `MODEL_KEY` | `/local/shared/model` |
| Indexɛr | `API_KEY` | `/local/shared/model` |

## Ndima mpe sala {#autorizar-e-executar}

VaultCenter epesaka ntalo kaka na commande oyo otalaki. Talá fichier ya kosala, folda mpe ba argument liboso ya kondima. Ndingisa ezali mpo na ntango moke mpe esilaka yango moko soki obongoli folda to baliyanganisi ya mosala.

Na terminal, mwango ezali boye:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Programɛ ezwaka ba variable na environnement. Ntango fungola ekozwa kopi ya sika, programɛ ekozwa yango na mbala oyo ekoya. Commande `vaultcenter -p editor doctor` elakisaka nani azali naino na kopi ya kala. Makambo mpenza ezali na [VaultCenter na terminal](cli.md#autorizar-e-executar).

## Salá sauvegarde ya liboso {#criar-o-primeiro-backup}

Fungolá **Bobongisi → Kobongisa ba sauvegarde**, ndimá mot de passe mpe poná liloba ya kozongisa ya bilembo 16 soko koleka. Bombá fichier `.vcbackup` na esaleli mosusu mpe liloba na esika mosusu.

!!! danger "Mot de passe kaka ezongisaka eloko te"
    Ntalo etalelaka fungola oyo ebombami na chaveiro ya système. Soki chaveiro ya ebandeli ebungi mpe sauvegarde oyo ekoki kozongisama ezali te, mot de passe ya VaultCenter ekozongisa ntalo te. [Motambwisi ya esika ya kobomba bafungola](local-vault.md#criar-uma-copia) ezali kolakisa ndenge ya komeka kozongisa.

## Meká kosalela ba données ya ndakisa {#experimentar-com-dados-de-exemplo}

Na ecran ya liboso, poná **Meká kosalela ba données**. Démo esalelaka ntalo ya lokuta, ebengi AWS te, efungoli fichier ya bisekele te mpe ebandisi programɛ te.

1. Poná **OpenAI**. Misala mibale esalelaka fungola moko na nkombo ekeseni.
2. Fina **Komeka kobongwana**. Kopi ya fungola ekoli mpe misala mibale elakisami lokola ya kala.
3. Fina **Kobanda lisusu** na mosala moko kaka. Pesá kopi na kopi mpe fungolá **Lisolo** mpo na komeka kozongisa.

Démo ebombaka ntina kati na ba session. Likambo moko ezali na terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Matambi ya nsima {#proximos-passos}

- Yekola maloba ya app na [Maloba ya ntina](concepts.md).
- Kangisá compte ya AWS mpo na kokabola bafungola na etuluku na [AWS Parameter Store](aws.md).
- Tikalá ete ajɛnti ya AI asɛnga bafungola, komona ntalo te, na [Bajɛnti mpe MCP](agents.md).
- Bongisá bokundoli ya ntango ekosila na [Kobongola fungola mpe mayebisi](rotation.md).
