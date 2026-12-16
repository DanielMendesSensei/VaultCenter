---
title: Terminal
---

# VaultCenter sa terminal

Ginagamit ng binary na `vaultcenter` ang parehong catalog, password at mga link ng desktop. Kapag walang `-w`, lokal na vault ang destinasyon. Para sa mga protektadong operasyon, binabasa ang password sa terminal nang walang echo. Pinapayagan ng unang protektadong paggamit na i-set ang password. Nananatiling available ang metadata at ang pagpapatakbo ng mga gawaing may umiiral na pahintulot kahit naka-lock ang window.

May kasamang dalawang opsyonal na programa ang kumpletong package. Gamitin ang [`vaultcenter-rotate`](rotation.md) para iproseso ang mga patakarang naaprubahan na at pamahalaan ang isang OpenAI service account. Gamitin ang [`vaultcenter-session`](temporary-sessions.md) para pahintulutan ang isang gawain gamit ang pansamantalang AWS credential. Sa mga RPM at DEB package, nasa `/usr/lib/vaultcenter/bin` ang mga programang ito.

## Lokal na vault {#cofre-local}

Patakbuhin sa folder ng proyekto. Kasama sa kopya ang lahat ng bersyon ng mga lokal na key. Pumili ng bagong file sa labas ng proyekto.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Sa installation na walang laman ang vault, gamitin ang `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Basahin ang [gabay sa pagbawi](local-vault.md) bago lumipat ng computer.

## Pagsubok nang walang AWS account {#teste-sem-conta-aws}

Sa ugat ng repository, i-install ang CLI gamit ang stable na Rust.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Mga bersyon at kathang-isip na data lang ang iniimbak ng profile na `demo`. Ina-update ng command na `simular` ang bersyong ginagamit nang hindi nagsisimula ng process. Hindi pinapansin ng demo ang input ng `save` at tumatanggi itong magbasa at mag-export ng mga file ng secret.

Tumatanggap ng `--help` ang bawat command. Gamitin ang `--json` para sa isang linya ng JSON bawat resulta. `dev` ang default na kapaligiran. Piliin nang tahasan ang mga AWS account at ang demo gamit ang `-w` at ang proyekto gamit ang `-p`. Hindi kailanman nagtatakda ng account ang kasalukuyang direktoryo nang mag-isa.

## Magkonekta ng account {#conectar-uma-conta}

Gumagamit ng mga kathang-isip na pangalan ang mga sumusunod na halimbawa. Mag-configure ng profile sa AWS CLI v2 na may pinakamababang pahintulot para sa prefix mo. Gamitin ang `--sso` sa IAM Identity Center. Alisin ang opsyong iyon kung `aws login` ang gamit ng profile. I-set ang `ACCOUNT_ID` sa 12 digit ng inaasahang account at ihambing sa resulta ng `identify` bago kumonekta.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

Pinapatunayan ng VaultCenter ang pagkakakilanlan sa STS at nililimitahan ang mga reference sa napiling prefix. Dapat sumunod din sa paghihiwalay na iyon ang AWS profile at ang patakaran ng IAM. Gumamit ng magkakahiwalay na workspace para sa mga personal na account, kumpanya at kapaligirang nangangailangan ng magkakaibang antas ng access.

## Gumawa at magbahagi ng key {#criar-e-compartilhar-uma-chave}

Hinihingi ng command na `save` ang halaga nang walang echo. Huwag ilagay ang secret sa mga argumento. Gamit ang `--stdin`, ibigay ang halaga nang direkta sa pamamagitan ng pribadong channel mula sa ibang process. Inaalis ng reader ang huling line break at tumatanggap ng hanggang 4096 byte. Nabibigo ang karaniwang paglikha kung umiiral na ang path.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Sa loob ng folder ng bawat proyekto, gamitin ang `init` nang isang beses bawat kapaligiran. Sa ibaba, para sa folder ng editor ang unang block at para sa folder ng indexer ang ikalawa.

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

Maaaring gumamit ng magkakaibang pangalan ang mga application para sa iisang parameter. Pinagsasama ng `bind` ang mga reference. Para baguhin ang path ng umiiral na link, suriin ang pinagmulan at gamitin ang `bind --replace NOME=/caminho`. Para alisin ang lokal na link lang, gamitin ang `unbind NOME`. Pinapawalang-bisa ng pagbabago ng folder o ng mga link ang mga pahintulot sa pagpapatakbo ng kapaligirang iyon.

Para suriin ang mga duplicate na naka-save na sa magkakaibang path, gamitin ang `vaultcenter -w equipe compare --confirm`. Pinapahintulutan ng kumpirmasyon ang decrypted na pagbasa ng hanggang 60 naka-link na parameter sa account na iyon. Nangyayari sa memorya ang paghahambing at mga grupo lang ng magkakaparehong path ang ibinabalik. Walang reference na awtomatikong pinapalitan.

## Mag-import at mag-export {#importar-e-exportar}

Sa ugat ng proyekto, gamitin ang `scan` para maglista ng mga pangalan ng lokal na file at ang `import` nang walang `--apply` para basahin ang preview. Suriin ang mga pangalan, ang mga palatandaan ng sensitibong data at ang mga duplicate. Tulong lang sa pagsusuri ang klasipikasyon ayon sa pangalan.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Tumatanggap ang reader ng mga regular na UTF-8 na file na hanggang 1 MiB, hanggang 512 variable, sa mga format na `.env`, `.env.sufixo` at `nome.env`. Nangangailangan ang pag-import ng file sa loob ng proyekto. Walang pagpapatakbo ng shell o pag-expand ng variable.
- Ulitin ang `--map` para pumili ng maraming variable. Gamit ang `--apply`, binabasa muli ng CLI ang file, sinusuri ang consistency ng pagbasang iyon habang isinusulat at ginagamit ang mga halagang nasa file sa takbong iyon. Hindi nire-reserba ng naunang preview ang bersyon ng file.
- Maaaring gamitin muli ang magkaparehong halaga sa destinasyon. Pinipigilan ng ibang halaga ang pag-import. Ang pagkabigo ng network sa gitna ng ilang paglikha ay maaaring mag-iwan ng ilang parameter sa SSM. Suriin ang `list` at `audit` bago ulitin. Nananatiling buo ang orihinal na file.
- Mag-export lang kung kailangan ng programa ng data sa disk. Ang `vaultcenter -w equipe -p editor export .env.local --confirm` ay gumagawa ng bagong plain-text na file sa folder ng proyekto, na may mode na `0600` sa Unix. Hindi pinapalitan ang mga umiiral na file. Suriin ang mga pahintulot ng direktoryo at ang mga patakaran sa pag-exclude ng Git.

## Pahintulutan at patakbuhin {#autorizar-e-executar}

Suriin ang executable, ang direktoryo, ang mga script at ang mga dependency. Gumamit ng absolute path hangga't maaari. Ang pag-apruba sa isang package manager ay nagbibigay din ng access sa code na sisimulan nito. Bahagi ng lokal na rehistro ang mga argumento at hindi dapat maglaman ng mga secret.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Humihingi ang pag-apruba ng password at kumpirmasyon sa terminal. May bisa ito nang 60 minuto bilang default, mula 1 hanggang 1440 minuto. Dapat ulitin ng tawag ang eksaktong command at mga argumento pagkatapos ng `--`. Sinusuri ng core ang rebisyon, ang folder, ang mga link at ang SHA-256 ng executable. Nasa pananagutan mo pa rin ang mga script na nilo-load ng interpreter at ang mga dependency.

Kapag nakakonekta sa interactive na terminal ang tatlong stream, natatanggap ng programa ang terminal na iyon. Kung may na-redirect na stream, ang mahigpit na mode ng mga [ahente](agents.md) ang masusunod, walang input o output at may limitasyong limang minuto. Ibinabalik ng command na `run` ang exit code ng programa kapag nasa pagitan ito ng 0 at 255.

## Magpalit ng key at hanapin ang mga gumagamit {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Gamitin ang totoong mga numero mula sa talaan. Gumagawa ng ibang bersyon sa SSM ang pagbabalik. Hindi nagbibigay ang serbisyo ng atomic na conditional na pagpapalit sa pagitan ng pagsusuri at pagsulat. Kapag may hindi pagkakatugma o pagkabigo, tingnan ang talaan bago ulitin. Hindi gumagawa o nagbabawi ng credential sa panlabas na provider ang pag-update ng parameter.

Inihahambing ng diagnosis ang mga available na parameter sa huling takbong naitala ng VaultCenter. Sa susunod na pagsisimula lang makararating sa programa ang bagong key. Lumalabas ang `doctor` na may 0 kapag updated ang lahat, 2 kung may mga nawawalang pangalan o lumang bersyon at 1 kung nabigo ang query.

## Dalhin ang mga reference lang {#transportar-apenas-referencias}

Para gumawa ng bagong `vault.toml` sa kasalukuyang folder, patakbuhin ang `vaultcenter -w equipe -p editor manifest write`. Kasama sa manifest ang mga rehistradong kapaligiran ng proyekto. Para sa proyektong may iisang kapaligiran, maaaring ganito ang file.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Suriin ang pagiging sensitibo ng mga pangalan at path bago ibahagi ang file. Hindi nito kasama ang mga halaga, ang mga lokal na path ng pagpapatakbo o ang mga pahintulot. Sa ibang makina, irehistro ang workspace, pumasok sa folder ng proyekto at magsagawa ng pagsusuri.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Pinapalitan ng ikalawang linya ang mga lokal na link **ng kapaligirang iyon** ng mga nasa file sa sandaling iyon. Walang command na awtomatikong nagbabasa ng manifest. Suriin muli ang gawain bago pahintulutan ang pagpapatakbo.

## Sanggunian ng mga command {#referencia-de-comandos}

Mga opsyong may bisa sa lahat ng command:

| Opsyon | Epekto |
| --- | --- |
| `-w`, `--workspace` | Pumipili ng vault. Kapag wala ito, lokal na vault ang masusunod. Para sa AWS at sa demo, laging tahasan ang pagpili. |
| `-p`, `--project` | Proyektong nakarehistro sa VaultCenter. |
| `-e`, `--env` | Kapaligiran ng proyekto. `dev` ang default. |
| `--json` | Isang linya ng JSON bawat resulta, para sa mga script. |

| Command | Ano ang ginagawa |
| --- | --- |
| `demo` | Inihahanda ang hiwalay na demo, nang hindi ina-access ang AWS. |
| `profiles` | Naglilista ng mga lokal na profile ng AWS CLI. |
| `login --profile P --region R [--sso]` | Binubuksan sa browser ang authentication ng profile. |
| `identify --profile P --region R` | Sinusuri sa STS ang account ng profile. |
| `workspaces` | Naglilista ng mga nakarehistrong vault. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Iniuugnay ang vault ng `-w` sa isang account, region at prefix, pagkatapos patunayan ang session. |
| `list` | Naglilista ng metadata lang ng mga key. |
| `compare --confirm` | Inihahambing sa memorya ang hanggang 60 naka-link na key at ipinapakita ang mga duplicate na path lang. |
| `save CAMINHO [--expected-version N] [--stdin]` | Gumagawa ng key o nagsusulat ng bagong bersyon. Binabasa ang halaga nang walang echo. |
| `history CAMINHO` | Naglilista ng mga bersyon, walang mga halaga. |
| `restore CAMINHO --version N --expected-version M --confirm` | Kinokopya ang lumang bersyon bilang bagong bersyon. |
| `projects` | Naglilista ng mga proyekto at mga link. |
| `init` | Nirerehistro ang kasalukuyang folder para sa `-w`, `-p` at `-e`. |
| `bind NOME=/caminho... [--replace]` | Nagdaragdag ng mga link. Binabawi ng mga pagbabago ang mga pahintulot ng kapaligiran. |
| `unbind NOME...` | Inaalis ang lokal na link nang hindi binubura ang key. |
| `manifest write` / `manifest apply [--confirm]` | Isinusulat o ina-apply ang `vault.toml` ng kasalukuyang folder. |
| `scan` | Naglilista ng mga `.env` file ng kasalukuyang folder, nang hindi binubuksan. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Ipinapakita ang preview ng pag-import. Nagsusulat lang kapag may `--map` at `--apply`. |
| `doctor` | Itinuturo ang mga nawawalang pangalan at lumang bersyon. Lumalabas na may 2 kung may mga nakabinbin. |
| `export ARQUIVO --confirm` | Isinusulat ang mga halaga bilang plain text sa bagong file, na may mahigpit na pahintulot. |
| `backup ARQUIVO` | Gumagawa ng naka-encrypt na kopya ng lahat ng bersyon ng lokal na vault. |
| `recover ARQUIVO` | Ibinabalik ang kopya sa walang laman na lokal na vault. |
| `approve [--ttl-minutes N] -- COMANDO...` | Pinahihintulutan ang eksaktong command, 1 hanggang 1440 minuto (60 bilang default). |
| `revoke -- COMANDO...` | Binabawi ang pahintulot ng eksaktong command. |
| `run -- COMANDO...` | Pinapatakbo ang awtorisadong gawain. |
| `audit` | Ipinapakita ang mga lokal na event, walang mga halaga. |
| `request NOME` | Nagtatala ng kahilingan sa lokal na aktibidad, nang hindi nagbibigay ng access. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Sinisimulan ang MCP server sa pamamagitan ng stdio. Tingnan ang [Mga ahente at MCP](agents.md). |

Tumatanggap ng `--help` ang bawat command na may buong paglalarawan ng mga opsyon.
