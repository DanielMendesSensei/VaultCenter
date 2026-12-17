# Mga unang hakbang

Dadalhin ka ng gabay na ito mula sa unang pag-unlock hanggang sa isang programang tumatanggap ng tamang key. Mga sampung minuto lang ito. Kung gusto mong makita muna ang app na gumagana, magsimula sa [demo na may sample na data](#experimentar-com-dados-de-exemplo).

## Gawin ang lokal na password {#criar-a-senha-local}

Buksan ang VaultCenter sa graphical session mo at gumawa ng password na hindi bababa sa 12 character. Ina-unlock nito ang window at pinoprotektahan ang mga sensitibong operasyon, sa app at sa terminal. Ang gumagamit na ng bersyon 0.1 ay papasok gamit ang parehong password.

Sinusunod ng wika ang wika ng system sa unang pagbukas. Para baguhin ito, gamitin ang selector sa mismong screen ng pagpasok o, pagkatapos, sa **Mga setting**.

## Itago ang unang key {#guardar-a-primeira-chave}

1. Sa **Lokal na vault**, buksan ang **Mga key** at i-click ang **Bagong key**. Kapag walang laman ang vault, **Gumawa ng key** ang tawag sa button.
2. Sa **Path ng vault**, pumili ng pangalang nagsasabi kung para saan ang key, halimbawa `/local/shared/model`. I-paste ang halaga sa **Halaga ng key**.
3. I-save. Lalabas ang key sa listahan na may bersyong `v1`.

Para suriin ang halaga mamaya, ipinapakita ng **Ipakita ang key** ang nilalaman sa loob ng 15 segundo, at sinusubukan ng **Kopyahin ang key** na burahin ang kopya sa clipboard pagkalipas ng 30 segundo. Parehong humihingi ng lokal na password ang dalawang aksyon.

Para magdala ng buong file, gamitin ang **Mag-import ng .env file**. Ipinapakita ng app ang mga pangalan, tinutukoy ang mga duplicate at hinahayaan kang pumili ng destinasyon ng bawat variable. Nananatili sa dating lugar ang orihinal na file, at tumatanggi ang pag-import na palitan ang ibang halagang nakaimbak na.

!!! warning "Dapat available ang keyring"
    Sa Linux, ginagamit ng vault ang Secret Service ng session, tulad ng GNOME Keyring. Kung sabihin ng app na hindi available ang keyring, i-unlock ang keyring at subukan muli. Tingnan ang [Pag-troubleshoot](troubleshooting.md#chaveiro-indisponivel).

## Ikonekta ang key sa isang proyekto {#ligar-a-chave-a-um-projeto}

1. Sa **Mga proyekto**, irehistro ang folder ng proyekto at ang kapaligiran, kadalasan ay `dev`.
2. I-click ang **Mag-link** at iugnay ang pangalang inaasahan ng programa, tulad ng `MODEL_KEY`, sa path na `/local/shared/model`.
3. Ulitin sa ibang proyekto kung gusto mo. Maaaring gumamit ang bawat proyekto ng ibang pangalan para sa parehong key.

| Proyekto | Natatanggap na variable | Pinagmulan |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indexer | `API_KEY` | `/local/shared/model` |

## Pahintulutan at patakbuhin {#autorizar-e-executar}

Nagbibigay lang ang VaultCenter ng mga halaga sa command na nasuri mo. Tingnan ang executable, ang folder at ang mga argumento bago magpahintulot. May hangganan ang tagal ng pahintulot at kusa itong nawawala kapag binago mo ang folder o ang mga link ng proyekto.

Sa terminal, ganito ang daloy:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Natatanggap ng programa ang mga variable sa environment nito. Kapag nagkaroon ng bagong bersyon ang key, ang bagong bersyon na ang matatanggap nito sa susunod na takbo. Itinuturo ng command na `vaultcenter -p editor doctor` kung sino ang nasa lumang bersyon pa. Nasa [VaultCenter sa terminal](cli.md#autorizar-e-executar) ang mga detalye.

## Gawin ang unang backup {#criar-o-primeiro-backup}

Buksan ang **Mga setting → Lumikha ng backup**, kumpirmahin ang password at pumili ng recovery phrase na hindi bababa sa 16 na character. Itabi ang `.vcbackup` file sa ibang device at ang phrase sa ibang lugar.

!!! danger "Walang maibabalik ang password lang"
    Nakadepende ang mga halaga sa key na nakatago sa keyring ng system. Kung mawala ang orihinal na keyring at walang backup na mababawi, hindi maibabalik ng password ng VaultCenter ang mga halaga. Ipinapaliwanag ng [gabay sa lokal na vault](local-vault.md#criar-uma-copia) kung paano subukan ang pagbawi.

## Subukan gamit ang sample na data {#experimentar-com-dados-de-exemplo}

Sa unang screen, piliin ang **Subukan ang sample na data**. Gumagamit ang demo ng mga sintetikong halaga, hindi tumatawag sa AWS, hindi nagbubukas ng mga file ng secret at hindi nagsisimula ng mga programa.

1. Piliin ang **OpenAI**. Parehong key ang gamit ng dalawang proyekto, may magkaibang pangalan.
2. I-click ang **Simulahin ang pagpapalit**. Tataas ang bersyon ng key at mamamarkahang luma na ang dalawang proyekto.
3. I-click ang **I-restart** sa isang proyekto lang. Ihambing ang mga bersyon at buksan ang **Talaan** para gayahin ang isang pagbabalik.

Itinatago ng demo ang estado sa pagitan ng mga session. Mayroon ding parehong senaryo sa terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Mga susunod na hakbang {#proximos-passos}

- Unawain ang bokabularyo ng app sa [Mga konsepto](concepts.md).
- Ikonekta ang isang AWS account para ibahagi ang mga key sa team sa [AWS Parameter Store](aws.md).
- Hayaang humiling ng mga key ang isang AI agent nang hindi nakikita ang mga halaga sa [Mga ahente at MCP](agents.md).
- Mag-set up ng mga paalala sa pag-expire sa [Pagpapalit at mga alerto](rotation.md).
