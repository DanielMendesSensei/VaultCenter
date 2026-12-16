# Kosilisa mikakatano

Mikakatano ya mbala mingi, elakisi nini mpe osala nini. Soki likambo na yo ezali awa te, fungolá [issue na GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) na ba données ya lokuta. Mpo na bibebi ya libateli, salelá [nzela ya moko](security.md#comunicar-problemas).

## Chaveiro ezali te {#chaveiro-indisponivel}

Esika ya kobomba bafungola ebombaka fungola ya kobomba mabombi na chaveiro ya système. Na Linux, yango esɛngi session ya graphique na Secret Service, lokola GNOME Keyring.

1. Talá soki okɔtaki na session ya graphique, na SSH kaka te.
2. Fungolá chaveiro mpe meká lisusu.
3. Soki eloko ya chaveiro ebungi, longola katalogi te mpe tiá app lisusu te: yango ezongisi fungola te. Batelá folda ya kala mpe zongisá sauvegarde na installation ya bokabwani, ndenge [motambwisi ya esika ya kobomba bafungola](local-vault.md#recuperar-em-outro-computador) emonisi.

## App efungwami te: kopi ya glibc {#o-app-nao-abre-versao-da-glibc}

Ba build oyo ebimisami esɛngaka glibc 2.39 to ya sika koleka. Ba distribution ya kala emonisaka libunga na `GLIBC_2.39 not found`. Bongisá distribution to [salá uta na code](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Ba paki RPM mpe DEB etiaka CLI na `/usr/lib/vaultcenter/bin`, libanda ya `PATH`. Salá lien na `~/.local/bin`, ndenge [kotia](install.md#instalar) emonisi.

## Ajɛnti amoni bisaleli ya VaultCenter te {#o-agente-nao-ve-as-ferramentas}

Na mwango ya moko ya misala, serveur MCP epesaka bisaleli kaka ntango processus ebandi na kati ya folda ekomisami. Libanda ya mwango, ezali na bisaleli te, na ntina.

- Talá soki client efungolaki session na folda ya mosala.
- Talá soki folda ezali na `~/.config/vaultcenter/projects.json`.
- Nsima ya kobongola baliyanganisi, bandisá session ya MCP lisusu. Session ya kala ekobi na kopi ya liboso.

Makambo mpenza ezali na [Bajɛnti mpe MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Masɛngi ya AI ebungi {#o-pedido-da-ia-sumiu}

Masɛngi oyo ezali kozela esilaka nsima ya miniti 15. Sɛngá lisusu ajɛnti mpe fungolá **Masɛngi ya AI** na kofre oyo ebongi. Soki carte ya botali emonani te na lisolo, salelá **Esika ya kobomba bafungola → Masɛngi ya AI → Tala lisanga**.

## Carte emonani na bouton te {#o-cartao-aparece-sem-botoes}

Na bakopi 0.6.0 mpe 0.7.0, carte ya MCP App etikalaka na "Review in VaultCenter", na **Talá na komputɛr oyo** te. Client ekangaka script ya carte mpo hash na yango na politique ya libateli (CSP) ya carte ezalaki ya kala na bakopi yango. Kopi 0.7.1 ebongisi likambo yango: bongisá VaultCenter mpe bandisá client ya AI lisusu. Kino obongisi, masɛngi ezali naino malamu: fungolá **Esika ya kobomba bafungola → Masɛngi ya AI** na app mpe ndimá kuna.

## Sélécteur ya mosala emonani te {#o-seletor-de-projeto-nao-aparece}

Ndenge `--choose-project`, oyo esalelami na ba client na folda ekangami te lokola Claude Desktop, efungolaka sélécteur na Zenity. Tiá Zenity mpe talá soki client esalaka na session na yo ya graphique.

## `doctor` esilaka na code 2 {#doctor-termina-com-codigo-2}

Diagnostic esalelaka ba code misato ya kobima:

| Code | Elakisi |
| --- | --- |
| `0` | Nyonso ezali malamu. |
| `2` | Nkombo moko ezali te to programɛ moko esalaki na kopi ya kala. Bandisá programɛ lisusu to talá baliyanganisi. |
| `1` | Botuni ebuki, na ndakisa mpo na session ya AWS esili. |

## Kosala eboyami {#a-execucao-foi-recusada}

Ndingisa esilaka ntango folda, liyanganisi to fichier ya kosala ebongwani. Ntina ekokanisaka SHA-256 ya fichier ya kosala na kosala nyonso, yango wana kobongisa programɛ esɛngi mpe ndimisi ya sika. Talá commande mpe ndimá lisusu.

Libanda ya terminal ya boyokani, kosala esalemaka na ndenge ya mokangami: na entrée te mpe na sorti te, na mokangami ya miniti mitano.

## Session ya AWS esili {#a-sessao-aws-expirou}

Bongisá login ya profil na `aws sso login --profile <perfil>` to `aws login --profile <perfil>` mpe meká lisusu. Ba profil oyo etalelaka `credential_process` endimami te, mpe ba région ya Chine mpe. Tala [AWS Parameter Store](aws.md#perfis).

## Kotinda eboyaki ntalo moko {#a-importacao-recusou-um-valor}

Kotinda ebongolaka ntalo ekeseni oyo ebombami já na esika ya kokende te. Poná nzela mosusu to talá oyo na mibale ezali malamu liboso ya kokoma kopi ya sika. Soki libunga ya réseau ekangi kosala ebele na AWS, talá `list` mpe `audit` liboso ya kosala lisusu.

## Mobongoli moko emonani mabe {#uma-traducao-parece-errada}

Mibongoli ya app mpe ya mikanda oyo esalemaki na AI mpe ekoleki naino na bato oyo balobaka lokota te. Na ba dialogue ya app, bouton **English** emonisi makomi ya référence. Liboso ya kondima eloko, talá folda, mabele ya mosala, likambo mpe esika ya kokende. Bobongisi endimami; tala [Minɔkɔ](languages.md#como-contribuir).
