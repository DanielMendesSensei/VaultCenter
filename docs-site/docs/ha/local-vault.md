---
title: Ma'ajiyar gida
---

# Ma'ajiyar gida da dawowa

Don haɗa shirye-shiryen ci gaba a Linux, duba [izinin manhajojin gida](local-apps.md).

## Buɗewa ta farko {#primeira-abertura}

Buɗe VaultCenter a zaman zane naka. Kalmar sirri ta gida, mai haruffa 12 ko fiye, tana sarrafa buɗewa da ayyuka masu kariya. Tsarin aiki yana adana maɓallin ɓoyewa bazuwar ga kowace shigarwa. Manhajar ba ta buƙatar rajista, sabar ko bayanin martaba na AWS. Shiga ma'ajiya a karon farko na iya neman ka buɗe keyring na zaman.

| Tsari | Sabis na keyring | Tabbatarwa |
| --- | --- | --- |
| Linux | Secret Service ta zaman D-Bus, kamar GNOME Keyring | An gwada a Fedora |
| macOS | Keychain | An saita haɗin kai, gwajin asali yana jiran |
| Windows | Credential Manager | An saita haɗin kai, gwajin asali yana jiran |

Idan keyring ba ya samuwa, duba shiga a zaman zane, buɗe keyring ɗin ka sake gwadawa. Manhajar tana ƙin adana ƙimomi ba tare da kariya ba. Idan shigarwar keyring ta asali ta ɓace, kiyaye tsohon babban fayil ɗin ka yi amfani da madadin a wata shigarwa. Share kundin bayanai ko sake shigar da manhajar ba ya dawo da maɓallin.

## Ƙirƙiri kwafi {#criar-uma-copia}

1. Zaɓi **Ma'ajiyar sirri ta na'ura** ka buɗe **Saituna → Ƙirƙiri madadin**.
2. Tabbatar da kalmar sirri ta gida. Zaɓi jimlar dawowa doguwa, ta musamman, mai haruffa 16 ko fiye, ka tabbatar da ita.
3. Zaɓi sabon fayil mai tsawo `.vcbackup`. Ajiye kwafin a wata na'ura, jimlar kuma a wani wuri dabam. Sabunta kwafin bayan ka canza maɓallai.
4. Don gwadawa, dawo da kwafin a ma'ajiya mara komai. Duba adadin maɓallai da sigogi ta tarihi.

Fayil ɗin yana ɗauke da hanyoyi, ƙimomi, lambobin sigogi da kwanakin dukkan sigogin gida. Ba a saka bayanan martaba na AWS, sigogin SSM, maɓallin tsarin, mai tabbatar da kalmar sirri, abubuwan da suka faru, manyan fayiloli, ayyuka, haɗe-haɗe da umarnin da aka ba izini a cikin madadin ba. Yi amfani da [manifest na nassoshi](cli.md#transportar-apenas-referencias) idan kana buƙatar ɗaukar haɗe-haɗe ma. Duba kowane aiki kafin ka sake ba da izini ga umarni.

## Dawo da a wata kwamfuta {#recuperar-em-outro-computador}

Saita kalmar sirri ta sabuwar shigarwa. A shafin ma'ajiyar gida mara komai, zaɓi **Maido da goyon baya**. Shigar da kalmar sirri ta wannan shigarwa da jimlar da ta kare kwafin. Zaɓi fayil ɗin ka tabbatar. Dawowar tana tabbatar da sahihancin fayil, tana sake ɓoye dukkan sigogi da maɓallin makoma, kuma tana rubuta dukan a cikin aiki ɗaya. Jimla ba daidai ba, fayil da ya lalace ko ma'ajiya mai maɓallai suna dakatar da aikin.

Idan kwamfutar asali ta rasa damar zuwa keyring, kiyaye tsofaffin fayiloli. Za a iya buɗe wata shigarwa ba tare da maye gurbinsu ba. A Linux, zaɓi sabon babban fayil ka riƙa amfani da cikakkiyar hanya iri ɗaya a duk lokacin da ka koma wannan shigarwa.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Kalmar sirrin VaultCenter, fayil ɗin bayanai ko kwafi ba tare da jimlar ba ba su isa a dawo da ƙimomi ba. Kada ka wallafa madadin ko da an ɓoye shi.

## Kwafi ta atomatik a Linux {#copias-automaticas-no-linux}

[Sabis na S3 na zaɓi](s3-backup.md) yana ƙirƙirar kwafi da za a iya dawo da su da jimla ɗaya ta jerin. Kunna shi yana buƙatar kwafi na kwanan nan, kalmar sirri ta gida da izini mai zaman kansa a tasha. Dole a shigar da sabis ɗin a saita shi daban.

## Sabuntawa daga sigar 0.1 {#atualizar-da-versao-0-1}

Manhajar tana adana rajistar asusu, ayyuka, nassoshi da kalmar sirri. Ma'ajiyar gida tana farawa babu komai. Idan `local` ya riga ya zama sunan asusun AWS, manhajar tana zaɓar suna na gaba da ba a yi amfani da shi ba, kamar `local-2`. A CLI, rashin `-w` koyaushe yana zaɓar ma'ajiyar na'ura. Hanyoyin gida suna farawa da `/local/`.

Buɗe kundin bayanai na farko yana cire tsofaffin amincewar umarni na gaske kuma yana iyakance tarihi zuwa abubuwa 200 na ƙarshe ga kowace ma'ajiya. Za a iya rage izinin bayanan demo daga 0644 zuwa 0600. Don kundin bayanai na gaske da aka dawo da shi a Linux, manhajar tana buƙatar babban fayil na sirri na mai amfani, yawanci 0700, da fayiloli na sirri, yawanci 0600. Duba mai shi da asalin madadin kafin gyara izini. Ba a karɓar hanyoyin haɗi zuwa waɗannan fayiloli.

## Tsarin sigar 1 {#formato-da-versao-1}

Ƙimomi a SQLite suna amfani da XChaCha20-Poly1305 da maɓalli na bit 256 da nonce bazuwar na bit 192 ga kowane rubutu. Tabbatarwar tana haɗa kowace ƙima da asalin shigarwa, hanya, sigar da kwanan wata. Sunaye, sigogi da kwanaki suna bayyane a bayanan gida. Binciken yana kare bayanan da aka karanta, ba tare da hana wanda ke mulkin faifai ya share fayil ko ya mayar da tsohuwar sigar dukan bayanan ba.

Madadin har zuwa 64 MiB yana farawa da `VCBACK01`, salt na bytes 16 da nonce na bytes 24. Ana jefa salt a kowane madadin da hannu da kuma sau ɗaya ga kowane jerin na atomatik. Kowane fayil yana karɓar sabon nonce bazuwar. Bayanin Argon2id v19 yana amfani da 64 MiB, maimaici uku, layi ɗaya da fitarwa ta bytes 32. Ana tabbatar da dukan abin da ke ciki da XChaCha20-Poly1305. Manhajar tana buɗe fayil a ƙwaƙwalwa kuma ba ta rubuta fayil na rubutu fili na wucin gadi.
