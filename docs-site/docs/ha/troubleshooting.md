# Magance matsaloli

Matsaloli na yau da kullun, abin da suke nufi da abin da za a yi. Idan matsalarka ba ta nan, buɗe [issue a GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) da bayanan ƙirƙira. Don kurakuran tsaro, yi amfani da [tasha ta sirri](security.md#comunicar-problemas).

## Keyring ba ya samuwa {#chaveiro-indisponivel}

Ma'ajiyar gida tana adana maɓallin ɓoyewa a keyring na tsarin. A Linux, wannan yana buƙatar zaman zane da Secret Service, kamar GNOME Keyring.

1. Tabbatar ka shiga ta zaman zane, ba SSH kaɗai ba.
2. Buɗe keyring ɗin ka sake gwadawa.
3. Idan shigarwar keyring ta ɓace, kada ka share kundin bayanai ko ka sake shigar da manhajar: wannan ba ya dawo da maɓallin. Kiyaye tsohon babban fayil ka dawo da madadin a shigarwa daban, kamar yadda [jagorar ma'ajiyar gida](local-vault.md#recuperar-em-outro-computador) ta nuna.

## Manhajar ba ta buɗewa: sigar glibc {#o-app-nao-abre-versao-da-glibc}

Ginin da aka wallafa yana buƙatar glibc 2.39 ko sabo. Tsofaffin rarrabawa suna nuna kuskure da `GLIBC_2.39 not found`. Sabunta rarrabawar ko [haɗa daga lambar tushe](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Fakitin RPM da DEB suna sanya CLI a `/usr/lib/vaultcenter/bin`, wajen `PATH`. Ƙirƙiri hanyar haɗi a `~/.local/bin`, kamar yadda [shigarwa](install.md#instalar) ta nuna.

## Wakili ba ya ganin kayan aikin VaultCenter {#o-agente-nao-ve-as-ferramentas}

Da taswirar ayyuka ta sirri, sabar MCP tana ba da kayan aiki ne kawai idan tsarin ya fara a cikin babban fayil da aka yi wa rajista. A wajen taswirar, ba ta da kayan aiki, da gangan.

- Tabbatar abokin ciniki ya buɗe zaman a babban fayil ɗin aikin.
- Tabbatar babban fayil ɗin yana a `~/.config/vaultcenter/projects.json`.
- Bayan canza haɗe-haɗe, sake fara zaman MCP. Tsohon zama yana ci gaba da bitar da ta gabata.

Cikakkun bayanai suna a [Wakilai da MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Buƙatar AI ta ɓace {#o-pedido-da-ia-sumiu}

Buƙatu masu jira suna ƙarewa cikin minti 15. Sake neman wakili ka buɗe **Buƙatun AI** a ma'ajiyar da ta dace. Idan katin dubawa bai bayyana a hira ba, yi amfani da **Ma'ajiyar sirri ta na'ura → Buƙatun AI → Duba rukuni**.

## Kati yana bayyana ba tare da maɓallai ba {#o-cartao-aparece-sem-botoes}

A sigogin 0.6.0 da 0.7.0, katin MCP App yana tsayawa a "Review in VaultCenter", ba tare da **Duba a wannan kwamfuta** ba. Abokin ciniki yana toshe rubutun katin domin hash ɗinsa a manufar tsaro (CSP) ta katin ya tsufa a waɗannan sigogi. Sigar 0.7.1 tana gyara lalacewar: sabunta VaultCenter ka sake fara abokin ciniki na AI. Har sai ka sabunta, buƙatar tana nan daram: buɗe **Ma'ajiyar sirri ta na'ura → Buƙatun AI** a manhajar ka amince a can.

## Mai zaɓen aiki ba ya bayyana {#o-seletor-de-projeto-nao-aparece}

Yanayin `--choose-project`, da ake amfani da shi a abokan ciniki marasa babban fayil tabbatacce kamar Claude Desktop, yana buɗe mai zaɓe ta Zenity. Shigar da Zenity ka tabbatar abokin ciniki yana gudana a zaman zane naka.

## `doctor` yana ƙarewa da lamba 2 {#doctor-termina-com-codigo-2}

Binciken yana amfani da lambobin fita uku:

| Lamba | Ma'ana |
| --- | --- |
| `0` | Komai yana daidai. |
| `2` | Wani suna ya ɓace ko wani shiri ya gudana da tsohuwar sigar. Sake fara shirin ko duba haɗe-haɗe. |
| `1` | Bincike ya gaza, misali saboda zaman AWS ya ƙare. |

## An ƙi gudanarwa {#a-execucao-foi-recusada}

Izini yana faɗuwa idan babban fayil, haɗi ko fayil mai gudana ya canza. Cibiyar tana kwatanta SHA-256 na fayil mai gudana a kowace gudanarwa, don haka sabunta shirin ma yana buƙatar sabuwar amincewa. Duba umarnin ka ba da izini kuma.

A wajen tasha ta hulɗa, gudanarwa tana aiki a yanayi mai taƙaitawa: ba tare da shigarwa da fitarwa ba, da iyakar minti biyar.

## Zaman AWS ya ƙare {#a-sessao-aws-expirou}

Sabunta shigar bayanin martaba da `aws sso login --profile <perfil>` ko `aws login --profile <perfil>` ka sake gwadawa. Ba a goyon bayan bayanan martaba masu dogaro da `credential_process`, haka kuma yankunan China. Duba [AWS Parameter Store](aws.md#perfis).

## Shigowa ta ƙi wata ƙima {#a-importacao-recusou-um-valor}

Shigowa ba ta maye gurbin ƙima daban da aka riga aka adana a makoma. Zaɓi wata hanya ko ka duba wanne ne daidai kafin ka rubuta sabuwar sigar. Idan gazawar hanyar sadarwa ta katse ƙirƙira da yawa a AWS, duba `list` da `audit` kafin ka maimaita.

## Fassara tana kama da kuskure {#uma-traducao-parece-errada}

An yi fassarorin manhajar da wannan takardu da AI kuma masu magana na asali ba su duba su ba tukuna. A maganganun manhajar, maɓallin **English** yana nuna rubutun tunani. Kafin ka amince da wani abu, duba babban fayil, muhalli, aiki da makoma. Ana maraba da gyare-gyare; duba [Harsuna](languages.md#como-contribuir).
