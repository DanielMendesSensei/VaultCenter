---
title: Terminal
---

# VaultCenter na terminal

Binaire `vaultcenter` esalelaka katalogi, mot de passe mpe baliyanganisi moko na desktop. Soki `-w` ezali te, esika ya kokende ezali esika ya kobomba bafungola. Mpo na misala oyo ebatelami, mot de passe etángami na terminal na kolakisa bilembo te. Mbala ya liboso ya kosalela ebatelami epesaka nzela ya kobongisa mot de passe. Metadonnées mpe kosala misala na ndingisa oyo ezali naino kokoba, ata fenɛtɛlɛ ekangami.

Paki mobimba ezali na baprogramɛ mibale ya soki olingi. Salelá [`vaultcenter-rotate`](rotation.md) mpo na kosala mibeko oyo endimami já mpe kokamba compte ya service ya OpenAI. Salelá [`vaultcenter-session`](temporary-sessions.md) mpo na kondima mosala na ba identifiant ya AWS ya mwa ntango. Na ba paki RPM mpe DEB, baprogramɛ yango ezali na `/usr/lib/vaultcenter/bin`.

## Esika ya kobomba bafungola {#cofre-local}

Salá na folda ya mosala. Kopi ezali na bakopi nyonso ya bafungola ya local. Poná fichier ya sika libanda ya mosala.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Na installation oyo kofre ezali na eloko te, salelá `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Tálá [motambwisi ya kozongisa](local-vault.md) liboso ya kobongola komputɛr.

## Botali na compte ya AWS te {#teste-sem-conta-aws}

Na ebandeli ya dépôt, tiá CLI na Rust stable.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Profil `demo` ebombaka kaka bakopi mpe ba données ya lokuta. Commande `simular` ebongisi kopi oyo esalelami, kobandisa processus te. Démo ekɔtisaka entrée ya `save` te mpe ekoboyaka kotanga mpe kobimisa bafichier ya bisekele.

Commande nyonso endimaka `--help`. Salelá `--json` mpo na milɔngɔ moko ya JSON mpo na ebimeli moko na moko. Mabele ya ebandeli ezali `dev`. Poná ba compte ya AWS mpe démo na polele na `-w` mpe mosala na `-p`. Folda ya sikoyo epona compte na yango moko te.

## Kokangisa compte {#conectar-uma-conta}

Bandakisa oyo elandi esalelaka bankombo ya lokuta. Bongisá profil na AWS CLI v2 na ndingisa moke mpo na préfixe na yo. Salelá `--sso` na IAM Identity Center. Longolá option yango soki profil esalelaka `aws login`. Pesá `ACCOUNT_ID` bilembo 12 ya compte oyo ozali kozela mpe pesá yango na ebimeli ya `identify` liboso ya kokangisa.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter etalaka identité na STS mpe ekangaka ba référence na préfixe oyo eponami. Profil ya AWS mpe politique ya IAM esengeli kolanda kokabola yango mpe. Salelá ba espace ekeseni mpo na ba compte ya moto moko na moko, bacompagnie mpe mabele ya mosala oyo esɛngaka bitambwisi ekeseni ya nzela.

## Salá mpe kokabola fungola {#criar-e-compartilhar-uma-chave}

Commande `save` esɛngaka ntalo na kolakisa bilembo te. Tiá sekele na ba argument te. Na `--stdin`, pesá ntalo na nzela ya moko ya processus mosusu. Mobandisi alongolaka mokɔlɔtɔ ya suka mpe endimaka kino bytes 4096. Kosala ya mpɛ̃pɛ ebukaka soki nzela ezali já.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Na kati ya folda ya mosala moko na moko, salelá `init` mbala moko mpo na mabele moko na moko. Na nsima, eteni ya liboso ezali mpo na folda ya éditɛr mpe ya mibale mpo na ya indexɛr.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Baprogramɛ ekoki kosalela bankombo ekeseni mpo na paramètre moko. `bind` ekangisaka ba référence elongo. Mpo na kobongola nzela ya liyanganisi oyo ezali já, talá ebandeli mpe salelá `bind --replace NOME=/caminho`. Mpo na kolongola liyanganisi ya local kaka, salelá `unbind NOME`. Mbongwana ya folda to ya baliyanganisi elongolaka bandingisa ya kosala ya mabele yango.

Mpo na koluka bambala mibale oyo ebombami na banzela ekeseni já, salelá `vaultcenter -w equipe compare --confirm`. Ndimisi epesaka nzela ya kotanga ntalo na kolakisa mpo na paramètre kino 60 ekangani na compte yango. Kokokanisa esalemaka na mémoire mpe epesaka kaka bisanga ya banzela ndenge moko. Référence moko te ebongolami na ndenge ya otomatikɛ.

## Kotinda mpe kobimisa {#importar-e-exportar}

Na ebandeli ya mosala, salelá `scan` mpo na kotánga bankombo ya bafichier ya local mpe `import` na `--apply` te mpo na kotanga aperçu. Talá bankombo, bilembo ya ba données ya bosekele mpe oyo ezali mbala mibale. Kokabola na nkombo ezali kaka lisungi mpo na botali.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Mobandisi endimaka bafichier ya pɛtɛ ya UTF-8 kino 1 MiB, na ba variable kino 512, na ndenge `.env`, `.env.sufixo` mpe `nome.env`. Kotinda esɛngi fichier na kati ya mosala. Shell esalemi te mpe ba variable ebongolami te.
- Salelá `--map` mbala mingi mpo na kopona ba variable ebele. Na `--apply`, CLI etángi fichier lisusu, etalaka ete kotanga yango ezali ndenge moko ntango ekomi, mpe esalelaka ntalo oyo ezali na kosala yango. Aperçu ya liboso ebatelaka kopi ya fichier te.
- Ntalo ndenge moko na esika ya kokende ekoki kosalelama lisusu. Ntalo ekeseni ekangaka kotinda. Libunga ya réseau na katikati ya kosala ebele ekoki kotika ba paramètre mosusu na SSM. Talá `list` mpe `audit` liboso ya kosala lisusu. Fichier ya ebandeli etikali ndenge moko.
- Bimisá kaka soki programɛ esɛngi ba données na disque. `vaultcenter -w equipe -p editor export .env.local --confirm` esalaka fichier ya sika ya makomi ya pɛtɛ na folda ya mosala, na ndenge `0600` na Unix. Bafichier oyo ezali já ebongolami te. Talá ndingisa ya folda mpe mibeko ya kolongola ya Git.

## Ndima mpe sala {#autorizar-e-executar}

Talá fichier ya kosala, folda, bascripte mpe ba dépendance. Salelá nzela ya mobimba ntango ekoki. Kondima gestionnaire ya paki epesaka mpe nzela ya code oyo ebandisi. Ba argument ezali eteni ya komisa ya local mpe esengeli te kozala na bisekele.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Ndimisi esɛngaka mot de passe mpe botɔngɔ na terminal. Ezali mpo na miniti 60 na ebandeli, uta miniti 1 kino 1440. Esengeli kosálela lisusu commande mpe ba argument mpenza nsima ya `--`. Ntina etalaka kopi, folda, baliyanganisi mpe SHA-256 ya fichier ya kosala. Bascripte oyo interprétɛr etángi mpe ba dépendance etikali na mokumba na yo.

Ntango mikɔlɔtɔ misato ekangani na terminal ya bosolo, programɛ ezwaka terminal yango. Soki mokɔlɔtɔ moko ebongwani nzela, ndenge ya [bajɛnti](agents.md) ya mikangami esalelami, na entrée to sorti te mpe na mokangami ya miniti mitano. Commande `run` epesaka code ya kobima ya programɛ ntango ezali kati na 0 mpe 255.

## Bongolá fungola mpe zwá baye basalelaka yango {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Salelá motángo ya solo ya lisolo. Kozongisa esalaka kopi mosusu na SSM. Service epesaka kobongola ya atomique na katikati ya botali mpe kokoma te. Soki ezali na bokeseni to libunga, talá lisolo liboso ya kosala lisusu. Kobongisa paramètre esalaka to elongolaka elembo na mopesi ya libanda te.

Diagnostic ekokanisaka ba paramètre oyo ezali na kosala ya suka oyo VaultCenter ekomi. Fungola ya sika ekoki kokóta na programɛ kaka na kobandisa oyo ekoya. `doctor` ebimaka na 0 soki nyonso ezali malamu, 2 soki ezali na bankombo oyo ezali te to bakopi ya kala mpe 1 soki botuni ebuki.

## Komema kaka ba référence {#transportar-apenas-referencias}

Mpo na kosala `vault.toml` ya sika na folda ya sikoyo, salá `vaultcenter -w equipe -p editor manifest write`. Manifeste ezali na mabele ya mosala nyonso ekomisami ya mosala. Mpo na mosala na mabele moko, fichier ekoki kozala boye.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Talá ntina ya bankombo mpe banzela liboso ya kokabola fichier. Ezali na ntalo te, banzela ya local ya kosala te to bandingisa te. Na masini mosusu, komisá espace, kɔtá na folda ya mosala mpe talá.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Molɔngɔ ya mibale ebongolaka baliyanganisi ya local **ya mabele yango** na oyo ezali na fichier na ntango yango. Commande moko te etángaka manifeste na ndenge ya otomatikɛ. Talá lisusu mosala liboso ya kondima kosala.

## Référence ya ba commande {#referencia-de-comandos}

Ba option oyo esalaka mpo na ba commande nyonso:

| Option | Ntina |
| --- | --- |
| `-w`, `--workspace` | Epona kofre. Soki ezali te, esika ya kobomba bafungola esalelami. Mpo na AWS mpe démo, kopona ezali ntango nyonso na polele. |
| `-p`, `--project` | Mosala ekomisami na VaultCenter. |
| `-e`, `--env` | Mabele ya mosala. Ya ebandeli ezali `dev`. |
| `--json` | Molɔngɔ moko ya JSON mpo na ebimeli moko na moko, mpo na bascripte. |

| Commande | Esalaka nini |
| --- | --- |
| `demo` | Abongisaka démo oyo ekabolami, kokɔta na AWS te. |
| `profiles` | Etángaka ba profil ya local ya AWS CLI. |
| `login --profile P --region R [--sso]` | Efungolaka botali ya profil na navigatɛr. |
| `identify --profile P --region R` | Etalaka compte ya profil na STS. |
| `workspaces` | Etángaka bakofre ekomisami. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Ekangisaka kofre ya `-w` na compte, région mpe préfixe, nsima ya kotala session. |
| `list` | Etángaka kaka metadonnées ya bafungola. |
| `compare --confirm` | Ekokanisaka na mémoire kino bafungola 60 ekangani mpe emonisaka kaka banzela oyo ezali mbala mibale. |
| `save CAMINHO [--expected-version N] [--stdin]` | Esalaka fungola to ekomaka kopi ya sika. Etángaka ntalo na kolakisa bilembo te. |
| `history CAMINHO` | Etángaka bakopi, na ntalo te. |
| `restore CAMINHO --version N --expected-version M --confirm` | Ekopaka kopi ya kala lokola kopi ya sika. |
| `projects` | Etángaka misala mpe baliyanganisi. |
| `init` | Ekomisaka folda ya sikoyo mpo na `-w`, `-p` mpe `-e`. |
| `bind NOME=/caminho... [--replace]` | Ebakisaka baliyanganisi. Mbongwana elongolaka bandingisa ya mabele. |
| `unbind NOME...` | Elongolaka liyanganisi ya local, kolongola fungola te. |
| `manifest write` / `manifest apply [--confirm]` | Ekomaka to esalelaka `vault.toml` ya folda ya sikoyo. |
| `scan` | Etángaka bafichier `.env` ya folda ya sikoyo, kofungola yango te. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Emonisaka aperçu ya kotinda. Ekomaka kaka na `--map` mpe `--apply`. |
| `doctor` | Elakisaka bankombo oyo ezali te mpe bakopi ya kala. Ebimaka na 2 soki makambo ezali kozela. |
| `export ARQUIVO --confirm` | Ekomaka ntalo na makomi ya pɛtɛ na fichier ya sika, na ndingisa ekangami. |
| `backup ARQUIVO` | Esalaka kopi ebombami na kobomba mabombi ya bakopi nyonso ya esika ya kobomba bafungola. |
| `recover ARQUIVO` | Ezongisaka kopi na esika ya kobomba bafungola oyo ezali na eloko te. |
| `approve [--ttl-minutes N] -- COMANDO...` | Endimaka commande moko mpenza, uta miniti 1 kino 1440 (60 na ebandeli). |
| `revoke -- COMANDO...` | Elongolaka ndingisa ya commande moko mpenza. |
| `run -- COMANDO...` | Esalaka mosala oyo endimami. |
| `audit` | Emonisaka makambo ya local, na ntalo te. |
| `request NOME` | Ekomaka masɛngi na misala ya local, kopesa nzela te. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Ebandisaka serveur MCP na stdio. Tala [Bajɛnti mpe MCP](agents.md). |

Commande nyonso endimaka `--help` na bolimbisi mobimba ya ba option.
