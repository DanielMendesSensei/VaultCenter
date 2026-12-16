# Pag-troubleshoot

Mga karaniwang problema, ang ibig sabihin ng mga ito at ang dapat gawin. Kung wala rito ang kaso mo, magbukas ng [issue sa GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) gamit ang mga kathang-isip na data. Para sa mga kahinaan sa seguridad, gamitin ang [pribadong channel](security.md#comunicar-problemas).

## Hindi available ang keyring {#chaveiro-indisponivel}

Itinatago ng lokal na vault ang encryption key sa keyring ng system. Sa Linux, nangangailangan ito ng graphical session na may Secret Service, tulad ng GNOME Keyring.

1. Tiyaking pumasok ka sa graphical session, hindi lang sa SSH.
2. I-unlock ang keyring at subukan muli.
3. Kung nawala ang entry ng keyring, huwag burahin ang catalog o i-reinstall ang app: hindi nito mababawi ang key. Panatilihin ang lumang folder at magbawi ng backup sa hiwalay na installation, tulad ng ipinapakita sa [gabay sa lokal na vault](local-vault.md#recuperar-em-outro-computador).

## Hindi bumubukas ang app: bersyon ng glibc {#o-app-nao-abre-versao-da-glibc}

Nangangailangan ng glibc 2.39 o mas bago ang mga nailabas na build. Ang mas lumang distribution ay nagpapakita ng error na may `GLIBC_2.39 not found`. I-update ang distribution o [mag-compile mula sa source code](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Inilalagay ng mga RPM at DEB package ang CLI sa `/usr/lib/vaultcenter/bin`, na wala sa `PATH`. Gumawa ng link sa `~/.local/bin`, tulad ng ipinapakita sa [pag-install](install.md#instalar).

## Hindi nakikita ng ahente ang mga tool ng VaultCenter {#o-agente-nao-ve-as-ferramentas}

Kapag may pribadong mapa ng mga proyekto, nag-aalok lang ng mga tool ang MCP server kapag nagsimula ang process sa loob ng nakarehistrong folder. Sa labas ng mapa, sadyang walang tool.

- Tiyaking binuksan ng client ang session sa folder ng proyekto.
- Tiyaking nasa `~/.config/vaultcenter/projects.json` ang folder.
- Pagkatapos magpalit ng mga link, i-restart ang MCP session. Nananatili sa naunang rebisyon ang lumang session.

Nasa [Mga ahente at MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao) ang mga detalye.

## Nawala ang kahilingan ng AI {#o-pedido-da-ia-sumiu}

Nag-e-expire sa loob ng 15 minuto ang mga nakabinbing kahilingan. Humiling muli sa ahente at buksan ang **Mga kahilingan ng AI** sa kaukulang vault. Kung hindi lumabas sa chat ang review card, gamitin ang **Lokal na vault → Mga kahilingan ng AI → Suriin ang pangkat**.

## Lumalabas ang card na walang mga button {#o-cartao-aparece-sem-botoes}

Sa mga bersyon 0.6.0 at 0.7.0, nananatiling nakatigil ang card ng MCP App sa "Review in VaultCenter", walang **Suriin sa computer na ito**. Hinaharang ng client ang script ng card dahil luma na sa mga bersyong iyon ang hash nito sa patakaran sa seguridad (CSP) ng card. Inaayos ng bersyon 0.7.1 ang depekto: i-update ang VaultCenter at i-restart ang AI client. Hangga't hindi ka pa nag-a-update, may bisa pa rin ang kahilingan: buksan ang **Lokal na vault → Mga kahilingan ng AI** sa app at doon aprubahan.

## Hindi lumalabas ang tagapili ng proyekto {#o-seletor-de-projeto-nao-aparece}

Binubuksan ng mode na `--choose-project`, na ginagamit sa mga client na walang nakapirming folder tulad ng Claude Desktop, ang tagapili sa pamamagitan ng Zenity. I-install ang Zenity at tiyaking tumatakbo ang client sa graphical session mo.

## Nagtatapos ang `doctor` na may code 2 {#doctor-termina-com-codigo-2}

Gumagamit ng tatlong exit code ang diagnosis:

| Code | Kahulugan |
| --- | --- |
| `0` | Updated ang lahat. |
| `2` | May nawawalang pangalan o may programang tumakbo sa lumang bersyon. I-restart ang programa o suriin ang mga link. |
| `1` | Nabigo ang query, halimbawa dahil sa nag-expire na AWS session. |

## Tinanggihan ang pagpapatakbo {#a-execucao-foi-recusada}

Nawawala ang pahintulot kapag nagbago ang folder, ang isang link o ang executable. Inihahambing ng core ang SHA-256 ng executable sa bawat takbo, kaya nangangailangan din ng bagong pag-apruba ang pag-update ng programa. Suriin ang command at pahintulutan muli.

Sa labas ng interactive na terminal, tumatakbo ito sa mahigpit na mode: walang input at walang output, na may limitasyong limang minuto.

## Nag-expire ang AWS session {#a-sessao-aws-expirou}

I-renew ang login ng profile gamit ang `aws sso login --profile <perfil>` o `aws login --profile <perfil>` at subukan muli. Hindi sinusuportahan ang mga profile na umaasa sa `credential_process`, o ang mga region ng China. Tingnan ang [AWS Parameter Store](aws.md#perfis).

## Tinanggihan ng pag-import ang isang halaga {#a-importacao-recusou-um-valor}

Hindi pinapalitan ng pag-import ang ibang halagang nakaimbak na sa destinasyon. Pumili ng ibang path o suriin kung alin sa dalawa ang tama bago magsulat ng bagong bersyon. Kung pinutol ng pagkabigo ng network ang ilang paglikha sa AWS, suriin ang `list` at `audit` bago ulitin.

## Mukhang mali ang isang salin {#uma-traducao-parece-errada}

Ginawa gamit ang AI ang mga salin ng app at ng dokumentasyong ito at hindi pa nasusuri ng mga katutubong nagsasalita. Sa mga dialog ng app, ipinapakita ng button na **English** ang tekstong sanggunian. Bago aprubahan ang anumang bagay, suriin ang folder, ang kapaligiran, ang aksyon at ang destinasyon. Malugod na tinatanggap ang mga pagwawasto; tingnan ang [Mga wika](languages.md#como-contribuir).
