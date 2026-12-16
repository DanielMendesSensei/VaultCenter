# Maloba ya ntina

VaultCenter ekabolaka makambo misato oyo ezalaka mbala mingi na mobulu na `.env`: ntalo ya sekele, nkombo oyo programɛ moko na moko ezali kozela mpe ndingisa ya kosalela ntalo. Lokasa oyo ezali kolimbola maloba oyo emonanaka na app, na CLI mpe na MCP.

## Kofre {#cofre}

Kofre (na CLI, espace, oponaka na `-w`) ezali esika bafungola ebombami. Ezali na bobele misato:

| Kofre | Esika ntalo ebombami | Ntango ya kosalela |
| --- | --- | --- |
| **Esika ya kobomba bafungola** | Na fichier `local.sqlite3` ya komputɛr oyo, ebombami na kobomba mabombi na fungola oyo ezali na chaveiro ya système | Ya liboso. Esalaka na internet te. Banzela ebandaka na `/local/`. |
| **Compte ya AWS** | Na AWS Systems Manager Parameter Store, lokola `SecureString` | Mpo na kokabola bafungola na etuluku. Kofre ya AWS moko na moko ekangami na profil, compte, région mpe préfixe. |
| **Démos** | Esika moko te: ntalo ezali ya lokuta | Mpo na koyeba app na compte te. |

Na CLI, soki otiki `-w`, ezali kopona esika ya kobomba bafungola ntango nyonso. Folda ya sikoyo epona compte ya AWS na yango moko te.

## Fungola mpe kopi {#chave-e-versao}

Fungola ezali ntalo ya sekele oyo ebombami na nzela, lokola `/local/shared/model` to `/equipe/dev/shared/model`. Mbala nyonso oyo obombi, kopi ya sika ebimaka (`v1`, `v2`...). Lisolo ebombaka bakopi ya kala, mpe kozongisa ekopaka kopi ya kala lokola kopi ya sika, kolongola eloko te.

Kobongola ntalo na VaultCenter ebimisaka to ekangaka elembo na service ya ebandeli te. Yango etaleli moto oyo apesi service; tala [Bapesi service](providers.md).

## Mosala, mabele ya mosala mpe liyanganisi {#projeto-ambiente-e-vinculo}

- **Mosala** ezali folda ekomisami na nkombo, lokola `editor`.
- **Mabele ya mosala** ekabolaka bobongisi ya mosala moko, lokola `dev` mpe `prod`. Ya liboso ezali `dev`.
- **Liyanganisi** ekangisaka nkombo ya variable na nzela ya fungola, na ndakisa `MODEL_KEY=/local/shared/model`.

Misala ebele ekoki kolakisa fungola moko na bankombo ekeseni. Ntango fungola ebongwani, nyonso ezwaka kopi ya sika na mbala oyo ekoya, mpe diagnostic elakisaka nani asalelaki naino ya liboso.

## Ndingisa {#autorizacao}

Ndingisa epesaka nzela na commande moko mpenza (fichier ya kosala, ba argument mpe folda) mpo na kozwa ntalo ya mosala mpe mabele ya mosala. Ezali na ntango, mpe esilaka soki folda, baliyanganisi to fichier ya kosala ebongwani. Ntina ekotalaka SHA-256 ya fichier ya kosala liboso ya kosala nyonso.

Bizaleli misato ya ndingisa ezali, moko na moko ezali na yango moko:

| Nzela | Nani asalelaka | Esika ndimami |
| --- | --- | --- |
| Misala ya CLI | `vaultcenter run` | Mot de passe mpe ndimisi na terminal, uta miniti 1 kino 1440 |
| Mosala ya MCP oyo ekangami | Ajɛnti ya AI, na `vaultcenter_run` | Ndimisi ya mosala moko na CLI |
| Baprogramɛ ya local | `vaultcenter-app` na Linux | Botali na terminal, ngonga 24 ya liboso |

## Masɛngi ya AI {#pedidos-da-ia}

Ajɛnti oyo ekangisami na MCP akoki kosɛnga kosala, kobomba, kotinda to kokangisa bafungola. Likambo ekɔtaka na liste **Masɛngi ya AI** ya app mpe esilaka nsima ya miniti 15. Yo ondimaka na mot de passe ya local mpe ndimisi ya système. Ajɛnti azwaka kaka eyano: bankombo mpe banzela oyo endimami, ntalo ata moke te. Tala [Bajɛnti mpe MCP](agents.md).

## Sauvegarde oyo ekoki komema mpe manifeste {#backup-portatil-e-manifesto}

- **Sauvegarde oyo ekoki komema** (`.vcbackup`) ezali na bakopi nyonso ya bafungola ya local, ebatelami na liloba ya kozongisa. Ezali na misala, baliyanganisi to bandingisa te.
- **Manifeste** (`vault.toml`) ezali na kaka ba référence ya mosala: bankombo ya ba variable mpe banzela, ntalo te. Ebongi mpo na kosala lisusu baliyanganisi na masini mosusu.

## Esika makambo ebombami {#onde-ficam-os-dados}

- **Esika ya kobomba bafungola:** kopi nyonso ebombami na `local.sqlite3`, ntalo ebombami na XChaCha20-Poly1305. Fungola ya mbalakaka ya bits 256 ezali na chaveiro ya système.
- **AWS:** ba paramètre ezali na Parameter Store lokola `SecureString`. VaultCenter etalaka compte na STS liboso ya kokɔta na SSM. Ba paramètre ya sika esalelaka niveau Standard mpe fungola ya KMS oyo etiami mpo na kokoma, to ya SSM ya ebandeli.
- **Na komputɛr oyo:** SQLite ebombaka ba profil na nkombo, compte, région, banzela, baliyanganisi, bakopi oyo emonanaki, bandingisa mpe makambo oyo esalemaki. Lisolo ebombaka makambo kino 200 na kofre moko na moko. Na Linux, folda ya ebandeli ezali `~/.local/share/vaultcenter`.
- **Mot de passe ya local** ebatelaka fenɛtɛlɛ mpe misala ya nguya na terminal. Bandingisa oyo ezali naino kosala ekobi kosala ata fenɛtɛlɛ ekangami.

Programɛ oyo endimami ekoki kotanga mpe kotinda ba variable oyo ezwi. Kobimisa na polele esalaka fichier ya makomi ya pɛtɛ. Bobwaki ya mobimba ezali na [motuya ya libateli](security.md).
