# Mga konsepto

Pinaghihiwalay ng VaultCenter ang tatlong bagay na madalas magkahalo sa isang `.env`: ang lihim na halaga, ang pangalang inaasahan ng bawat programa at ang pahintulot na gamitin ang halaga. Ipinapaliwanag ng pahinang ito ang mga terminong lumalabas sa app, sa CLI at sa MCP.

## Vault {#cofre}

Ang vault (sa CLI, isang workspace na pinipili gamit ang `-w`) ang lugar kung saan nakalagay ang mga key. May tatlong uri:

| Vault | Kung nasaan ang mga halaga | Kailan gagamitin |
| --- | --- | --- |
| **Lokal na vault** | Sa file na `local.sqlite3` ng computer na ito, naka-encrypt gamit ang key na nasa keyring ng system | Default. Gumagana offline. Nagsisimula sa `/local/` ang mga path. |
| **AWS account** | Sa AWS Systems Manager Parameter Store, bilang `SecureString` | Para magbahagi ng mga key sa isang team. Nakatali ang bawat AWS vault sa isang profile, isang account, isang region at isang prefix. |
| **Demo** | Wala kahit saan: sintetiko ang mga halaga | Para makilala ang app nang walang credential. |

Sa CLI, kapag hindi mo inilagay ang `-w`, laging lokal na vault ang napipili. Hindi kailanman pumipili ng AWS account ang kasalukuyang folder nang kusa.

## Key at bersyon {#chave-e-versao}

Ang key ay isang lihim na halagang nakatago sa isang path, tulad ng `/local/shared/model` o `/equipe/dev/shared/model`. Bawat pag-save ay lumilikha ng bagong bersyon (`v1`, `v2`...). Itinatago ng talaan ang mga naunang bersyon, at kinokopya ng pagbabalik ang lumang bersyon bilang bagong bersyon, nang walang binubura.

Ang pagpapalit ng halaga sa VaultCenter ay hindi nag-iisyu o nagbabawi ng credential sa pinagmulang serbisyo. Nakadepende iyon sa provider; tingnan ang [Mga provider](providers.md).

## Proyekto, kapaligiran at link {#projeto-ambiente-e-vinculo}

- Ang **Proyekto** ay isang rehistradong folder na may pangalan, tulad ng `editor`.
- Pinaghihiwalay ng **Kapaligiran** ang mga configuration ng iisang proyekto, tulad ng `dev` at `prod`. `dev` ang default.
- Iniuugnay ng **Link** ang pangalan ng isang variable sa path ng isang key, halimbawa `MODEL_KEY=/local/shared/model`.

Maaaring tumuro ang maraming proyekto sa iisang key na magkakaiba ang pangalan. Kapag nagbago ang key, natatanggap ng lahat ang bagong bersyon sa susunod na takbo, at ipinapakita ng diagnosis kung sino ang tumakbo pa sa nauna.

## Pahintulot {#autorizacao}

Pinapahintulutan ng isang pahintulot ang eksaktong command (executable, mga argumento at folder) na tumanggap ng mga halaga ng isang proyekto at kapaligiran. May palugit ito at nawawala kapag nagbago ang folder, ang mga link o ang executable. Sinusuri ng core ang SHA-256 ng executable bago ang bawat takbo.

May tatlong track ng pahintulot, magkakahiwalay sa isa't isa:

| Track | Sino ang gumagamit | Kung saan inaaprubahan |
| --- | --- | --- |
| Mga gawain ng CLI | `vaultcenter run` | Password at kumpirmasyon sa terminal, 1 hanggang 1440 minuto |
| Nakapirming gawain ng MCP | Isang AI agent, gamit ang `vaultcenter_run` | Pag-apruba ng parehong gawain sa pamamagitan ng CLI |
| Mga lokal na programa | `vaultcenter-app` sa Linux | Pagsusuri sa terminal, 24 oras bilang default |

## Mga kahilingan ng AI {#pedidos-da-ia}

Maaaring humiling ang isang ahenteng nakakonekta sa MCP na gumawa, mag-save, mag-import o mag-link ng mga key. Pumapasok ang kahilingan sa pila ng **Mga kahilingan ng AI** sa app at nag-e-expire sa loob ng 15 minuto. Aaprubahan mo ito gamit ang lokal na password at kumpirmasyon ng system. Resulta lang ang natatanggap ng ahente: mga aprubadong pangalan at path, hindi kailanman mga halaga. Tingnan ang [Mga ahente at MCP](agents.md).

## Portable na backup at manifest {#backup-portatil-e-manifesto}

- Dala ng **portable na backup** (`.vcbackup`) ang lahat ng bersyon ng mga lokal na key, protektado ng recovery phrase. Hindi nito dala ang mga proyekto, link o pahintulot.
- Dala ng **manifest** (`vault.toml`) ang mga reference lang ng isang proyekto: mga pangalan ng variable at mga path, walang halaga. Ginagamit ito para muling buuin ang mga link sa ibang makina.

## Kung saan nakalagay ang data {#onde-ficam-os-dados}

- **Lokal na vault:** nasa `local.sqlite3` ang bawat bersyon, na ang halaga ay naka-encrypt gamit ang XChaCha20-Poly1305. Nasa keyring ng system ang random na 256-bit na key.
- **AWS:** nasa Parameter Store ang mga parameter bilang `SecureString`. Sinusuri ng VaultCenter ang account sa pamamagitan ng STS bago ma-access ang SSM. Gumagamit ang mga bagong parameter ng Standard tier at ng KMS key na naka-configure para sa pagsulat, o ng default ng SSM.
- **Sa computer na ito:** itinatago ng SQLite ang mga profile ayon sa pangalan, account, region, mga path, link, mga naobserbahang bersyon, pahintulot at mga event. Hanggang 200 event bawat vault ang itinatago ng talaan. Sa Linux, `~/.local/share/vaultcenter` ang default na folder.
- **Pinoprotektahan ng lokal na password** ang window at ang mga pribilehiyadong operasyon sa terminal. Patuloy na gumagana ang mga umiiral na pahintulot kahit naka-lock ang window.

Mababasa at maipapasa ng isang awtorisadong programa ang mga variable na natatanggap nito. Gumagawa ng plain-text na file ang tahasang pag-export. Nasa [modelo ng seguridad](security.md) ang kumpletong mga limitasyon.
