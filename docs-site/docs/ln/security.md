---
title: Libateli
---

# Libateli ya VaultCenter

VaultCenter ezali na satifikala ya libateli ya bokabwani te. Meká kozongisa na ba données ya lokuta liboso ya kotyela kofre motema. Mpo na AWS ya soki olingi, salelá identité ya développement ya nguya moke mpe kabolá ba compte, environnement mpe bituluku.

## Bokangami ya motema {#limites-de-confianca}

- Salelá mosaleli na yo ya système, kokanga ecran, chiffrement ya disque mpe session ya mwa ntango ya AWS. Kokisa compte ya mosisa. App etyelaka motema système ya mosala, ba binaire oyo etiami, ba profil ya AWS mpe bosolo ya folda ya misala.
- Interface mpe terminal esalelaka mobateli moko ya Argon2id na salt ya mbalakaka mpe mot de passe ya bilembo 12 soko koleka. Fenɛtɛlɛ ekangami nsima ya miniti mitano na mosala te mpe ekangaka komeka mabe. CLI esɛngaka botali ya boyokani mpo na kokoma, kondima, kokokanisa mpe kobimisa. Metadonnées, masɛngi ya nzela mpe misala oyo endimami já ezali naino. Kokanga fenɛtɛlɛ elongolaka ndingisa yango te.
- Na [kofre ya local](local-vault.md), système ebombaka fungola ya chiffrement. Application mosusu na ndingisa moko ya mosaleli ekoki kozala na nzela ya chaveiro, bafichier to session ya AWS. Mpo na bajɛnti oyo bokoki kotyela motema te, kabolá bamosaleli mpe bafungola mpe kangá nzela ya système ya bafichier. Protocole MCP mpe environnement ya moke ya processus ezali sandbox te.
- Katalogi ezali na metadonnées oyo ekoki kozala ya bosekele, mpe ba argument mpenza ya misala. Tiá ba token, ba mot de passe to ntalo ya environnement na bankombo, banzela to ba argument ata mbala moko te. Batelá mpe bakopi ya libateli mpe bamanifeste.
- Serveur MCP ekoki kosala kaka mosala moko oyo ekangami mpe endimami liboso. Soki ajɛnti azali na nzela ya bokabwani na terminal, profil ya AWS to bafichier ya mosaleli, nzela yango etikalaka libanda ya MCP.
- Na Linux, [mobandisi ya baprogramɛ ya local](local-apps.md) ya soki olingi azali na bandimisi na ye moko, ya ngonga 24 na ebandeli to kino kolongola na kopona ya polele ya mokonzi. Endimisi bisaleli ya MCP te. Processus ya compte moko ekoki kobenga profil oyo endimami. Baadaptateur oyo ezwaka ba argument esengeli kotala yango liboso ya kobandisa application. Bafichier ekangami etalamaka na nzela mpe hash liboso ya kosala, kasi libondisi ete ebongwani te na katikati ya botali mpe kofungola na interprétɛr ezali te.
- Ndingisa moko na moko elakisi kofre, révision ya mosala, environnement, baliyanganisi, folda, programɛ, SHA-256 na yango mpe ba argument. Ntina ebwakaka bandimisi oyo ebongwani, ezongelami to eleki miniti mitano. Ndingisa ezali uta miniti 1 kino 1440, na 60 lokola ya ebandeli. Kobongola fungola etikaka liyanganisi mpe epesaka mosala nzela ya kotanga version ya sika na kosala oyo ekoya. Kobongola folda to baliyanganisi elongolaka ndimisi.
- Botali ya fichier ya kosala etalaka biloko nyonso oyo efungolaka te. Talá bascripte, code ya mosala, ba bibliothèque mpe ba dépendance. Programɛ mpe bana na yango bakoki kotinda ntalo. Kolongola mosala ekangaka kosala ya sika, kolongola ntalo oyo epesami já te. Na Linux, ba binaire ELF ebandisami na descripteur oyo etalami. Bascripte etalelaka naino bosolo ya nzela.
- Démo ezali liboso ya kofungola. Salelá nkombo to ba données mosusu ya bosekele na yango te.

## Kobongola fungola mpe ba session ya mwa ntango {#rotacao-e-sessoes-temporarias}

[Kobongola fungola](rotation.md) ekobaka na fenɛtɛlɛ ekangami ntango ndingisa mpe nzela ya chaveiro ezali. Kofre etalaka politique, version mpe, mpo na bisekele ya kati, lisanga ya baliyanganisi oyo endimami. Nkombo oyo ebongi elakisi te ete application endimi mbongwana. Bongisá kobandisa baoyo basalelaka nyonso lisusu. Mbula ya local etángami uta kokoma ya suka na kofre, oyo ekoki kozala nsima ya kobimisa ya ebandeli.

Boyokani ya soki olingi na OpenAI ebombaka elembo ya bokambi chiffré libanda ya ba version ya misala mpe ya sauvegarde oyo ekoki komema. Ekoki kopesa nzela monene na organisation. Salelá nguya ya moke oyo ezali mpe poná ba identité ya mwa ntango ntango ekoki. Ba version oyo ebimisami mpo na application ekɔtaka na sauvegarde. Bakomi ya litomba ezali ya local mpe elakisi kobima ya commande mpo na mosala na mabele moko na moko. Elakisi te ete ndingisa moko na moko esalelami malamu to ete ba processus ya bokabwani ekendaki. Ba libunga oyo ebimeli na yango na mosika eyebani te esɛngi botali na mopesi.

[Session ya AWS ya mwa ntango](temporary-sessions.md) ezwaka ndingisa ya identité na IAM. Préfixe ya Parameter Store ekangaka session oyo epesami na programɛ te. Processus mpe bana na yango bakoki kokopa ba identifiant kino esili. Salelá mosala ya moko mpo na mosala mpe talá fichier ya kosala, code oyo efungwami mpe ba argument.

## Sauvegarde ya otomatikɛ ya soki olingi {#backup-automatico-opcional}

Ntango obandisi [série ya basauvegarde na S3](s3-backup.md), yo opesi processus ya local nzela ya kotanga mpe kosala chiffrement ya contenu ya kofre mobimba, na ba version ya liboso mpe, ntango chaveiro ezali. Ndingisa ekabolami na MCP mpe etikalaka kino ekolongolama. Programɛ oyo ezali na nzela ya chaveiro mpe bafichier ya mosaleli ekoki kozwa fungola oyo euti na série.

Kotinda esalelaka elembo ya IAM ya moko, ebombami na Secret Service. Pesá kaka nzela ya kokoma na objet ya esika ya kokende mpe batelá bucket ya moko mpe na versionnement. Kotinda moko na moko etalaka compte mpe principal na STS, mokonzi ya bucket, checksum ya fichier mpe version oyo S3 ezongisi. Moto oyo akozwa elembo ya kotinda akoki kokoma ba version ya sika mpe kosala ba mosolo. Talá bakopi ntango na ntango mpe kangá elembo na IAM ntango ozali kolongola installation.

## Masɛngi ya AI {#pedidos-da-ia}

[MCP](agents.md) endimaka masɛngi ya kosala, komisa, kotinda mpe liyanganisi mpo na mosala mpe environnement oyo ebongisami. Esaleli moko te endimaka ntalo ya sekele to fichier lokola entrée. Client ekoki kopesa makanisi ya référence na kati ya kofre. Tálá masɛngi lokola mikano oyo ebandeli na yango ekangami te. Talá esika ya kokende moko na moko na fenɛtɛlɛ natif, ata soki oyebi nkombo ya variable.

- Liste ebombaka metadonnées na SQLite, na identifiant, folda, révision, ntango, mosala mpe référence oyo epesami. Botuni na MCP esɛngi identifiant mpe kofre, mosala mpe environnement moko. Recu ya ndimisi ezali na baliyanganisi oyo eponami kaka. Bakomi ezali lisusu te nsima ya ngonga 24 mpe epetolami na kokɔta oyo ekoya na liste. Misala ezali na bobombi na yango moko.
- Aperçu ya moko ya kotinda mpe ndimisi esɛngaka kofungola, mot de passe mpe ndimisi ya natif. Ntina etalaka identité ya folda mpe révision liboso ya kokoma. Koboya to kolongola ndimisi esalaka bafungola te. Soki olongoli, masɛngi etikalaka kozela kino koboya, ndimisi to kosila.
- Kotinda esɛngi fichier na kati ya mosala. Application etalaka na mémoire soki fichier ebongwani uta aperçu. Ntango ondimi aperçu ya moko ya local, opesi nzela ya kokokanisa kino bafungola 60. Aperçu na AWS ekokanisaka kaka ntalo ya fichier. Na kotinda, app etalaka mikakatano na banzela oyo eponami mpe etalaka ntalo ya sika nsima ya kokoma.
- Carte ya MCP Apps ezwaka identifiant ya masɛngi, etat, ntango ya kosila mpe, nsima ya ndimisi, motángo. Serveur etalaka session mpe esika ya kokende liboso ya kolakisa fenɛtɛlɛ. Elembo ya local ezali na UUID kaka, esilaka na miniti moko mpe efungolaka application te ata mbala moko. Fenɛtɛlɛ etalaka liste lisusu. Tálá masɛngi nyonso oyo ozelaki te lokola oyo etyelami motema te.
- Na lisanga, fenɛtɛlɛ efungwami ekoki kotanga bafichier ya misala oyo ezali na botali mpo na komonisa bankombo mpe bisika ya kokende. Ntina esalaka makanisi na local, na kokokanisa ntalo na kofre te. Ndimisi esɛngi mot de passe mpe dialogue ya système mpo na kopona mobimba. Endimaka kino misala 20 ya local ekeseni na mabele `dev`. Talá milɔngɔ nyonso, ata oyo ya masɛngi mosusu ezali kozela. Kokabola na nkombo ekoki kokosa mpe esalelaka botali ya moto te.
- Ba identifiant ya ba aperçu ya lisanga ezali ya mwa ntango mpe ya mbala moko. Kopona ekoki kozala na bisika ya kokende oyo aperçu epesaki kaka. Ntina etalaka lisusu masɛngi, bafichier mpe ba version liboso ya kokoma. Libunga na kokoma ekoki kotika misala ya liboso endimami. Misala oyo etikali ekangami. Talá ebimeli na mosala moko na moko mpe bafungola esalemi já liboso ya komeka lisusu.
- Masɛngi ebongolaka bafungola te mpe etindaka baliyanganisi na esika mosusu te. Mpo na kokanga nzela ya na kobombama, VaultCenter ekangaka kosala na nzela oyo nzela ezali te oyo misala ya katalogi etalelaka já. Eyebi basaleli ya libanda ya katalogi te. Liyanganisi oyo endimami ekoki kopesa fungola na mosala na kosala oyo ekoya.
- Masɛngi esilaka na miniti 15 soki ezali kozela. Mosala oyo ebandi já ekoki kosila nsima ya ntango. Nsima ya kokatana, application ezongisaka kokoma na yango moko te. Talá kofre mpe baliyanganisi liboso ya kosɛnga lisusu.

## Misala na ntalo ya solo {#operacoes-com-valores-reais}

- Kofre ya local ebengaka AWS te. Espace ya AWS moko na moko ekangani na profil, compte oyo ezali kozelama, région mpe préfixe. STS mpe SSM ezwaka elembo moko oyo SDK ezwi na mosala nyonso. Ndingisa ya IAM ezali ekangi ya solo. Tala [AWS mpe IAM](aws.md).
- Kotánga esalelaka metadonnées. Kotanga ntalo esalemaka na misala oyo esɛngi yango, na kokokanisa, kosala, kobimisa, kozongisa, botali ya kokoma mpe botali ya mikakatano na kotinda. Ntalo eleki na mémoire ya biteni oyo ezali. Libondisi ya kopetola bakopi oyo bibliothèque, système ya mosala to WebView esali ezali te.
- Kolakisa mpe kokopa esɛngaka lisusu mot de passe ya fenɛtɛlɛ. Kolakisa ezali kino bisekondi 15 mpe ebombami ntango ekɔti na liboso te. App ezali komeka kopetola kopi nsima ya bisekondi 30 to ntango ekangi mpe ebimi, soki contenu etikali ndenge moko. Bagestionnaire mosusu ekoki kobomba lisolo.
- Kobimisa esalaka fichier ya sika ya makomi ya pɛtɛ na folda ya mosala, na ndingisa `0600` na Unix. Batelá yango libanda ya Git mpe ba synchroniseur. Kotinda elongolaka fichier ya ebandeli te. Talá ndenge ya bilembo ya ba guillemet mpe ba échappement ya mobandisi ya esika ya kokende. Salá fichier ya ba variable lokola script ata mbala moko te.
- Kotinda ya local ekomaka lisanga ya ntalo na mosala moko. Komisa baliyanganisi ezali etape ya bokabwani. Soki etape yango ebuki, talá bafungola ekomami já mpe salá aperçu lisusu.
- Na SSM, kosala esalelaka `Overwrite=false`. Mpo na kobongola fungola, app etuni version liboso ya kokoma, ebatelaka identifiant ya KMS mpe etalaka version ekomami na kotanga lisusu. SSM epesaka mosala ya atomique ya kokokanisa mpe kobongola te. Kobongola na mbala moko te. Nsima ya libunga, talá historique liboso ya komeka lisusu. Kotinda ya bafungola ebele ekoki kosila na eteni.
- Kozongisa esalaka version mosusu ya paramètre. Ntango elembo ezali malamu etalelaka moto oyo abimisi yango. Soki ozali na ntembe ya kobima na polele, longolá yango na ebandeli, bimisá mosusu mpe bandisá baoyo basalelaka yango lisusu. Mayebisi ya mikolo 90 ezali kaka bokundoli.
- Misala ekomaka makambo 200 ya suka na kofre moko na moko mpe mosaleli ya système akoki kobongola yango. Salelá bisaleli ya botali ya compte ya AWS mpo na botali ya bokabwani.

## Kokabola {#distribuicao}

Na botali ya local ya version 0.7.0 na 15/12/2026, `cargo audit` ekomaki mayebisi misato ya bobateli na `Cargo.lock` mpo na `zbus_names`, `zvariant` mpe `zvariant_derive`. Nzete ya ba dépendance ya build ya Linux x86-64 esalelaka `dbus-secret-service` mpe ebwakaka ba bibliothèque misato yango. Talá lisusu ntango obongoli plateforme to obandisi backend ya asynchrone ya chaveiro.

Ba paki ya ofisiɛlɛ esalemaka mpe etalamaka na komputɛr. Kobimisa tag to pull request ebandisaka ba build te. Fichier `SHA256SUMS` ekɔtaka na kokabola ya Linux. Kitisá yango elongo na ba paki mpe salá `sha256sum --check --ignore-missing SHA256SUMS` na folda ya bakitisi. Pesá nkombo mpe ebimeli ya fichier moko na moko.

Mpo na moto oyo akambi fork na GitHub Actions oyo ezali, flux ya soki olingi `checks.yml` endimaka kobandisa na maboko kaka. Ekangaka ba action na commit, ebengaka npm mpe RustSec mpe etalaka chaveiro ya kobwaka. Kobandisa na maboko na tag ya version ekoki mpe kobimisa atestation. Kobimisa ya local ezwaka atestation yango te. Talá ebandeli oyo elimbolami na mikanda ya version.

Mpo na paki oyo ekabolami na atestation, talá fichier mpe tag oyo ezali kozelama na GitHub CLI. Bongolá bikolo na bilembo ya version oyo okitisi.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Pesá commande oyo etalami na version oyo olingi kotia. Checksum ya moko ekɔtisaka kolongo ya kopi, kolakisa nani asalaki yango te.

## Koyebisa mikakatano {#comunicar-problemas}

Salelá [nzela ya moko ya libateli ya GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) mpo na kolimbola version, mabe mpe kosala lisusu na ba données ya lokuta. Tiá bafungola, ba identifiant ya compte ya solo, bafichier ya bobongisi, ba base ya local, ba log mobimba to bafoto ya ba profil ya moto moko na ba issue te.
