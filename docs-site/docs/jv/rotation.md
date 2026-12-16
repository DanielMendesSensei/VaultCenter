---
title: Rotasi lan pangeling
---

# Rotasi lan pangeling ing brankas lokal

Pembaruan njaga kunci sing wis ana. **Ora ana pertukaran otomatis sing diuripake.** VaultCenter nuduhake umur kunci lokal lan ngidini milih kabijakan kanggo saben referensi. Sambungan menyang Parameter Store, piyambak, ora maringi otorisasi kanggo ngetokake utawa nyabut kredensial.

## Ngetutake kadaluwarsa {#acompanhar-vencimentos}

1. Bukak **Brankas lokal → Kunci → Rotasi lan pangeling** ing kunci sing dikarepake. Priksa jalur, versi, lan aplikasi sing digandhengake.
2. Uripake jadwal lan gunakna pangeling kanggo kredensial sing diterbitake layanan njaba. Tetepna interval 1 nganti 365 dina lan wektu pangeling sing luwih cendhak tinimbang interval. Sampeyan uga bisa nglebokake kadaluwarsa versi saiki ing panyedhiya.
3. Priksa revisi, ketik sandhi lokal, lan setujuni konfirmasi native. Riwayat kabijakan nuduhake 50 acara paling anyar nganggo tanggal, asil, lan versi. Riwayat nilai disimpen kapisah.

Pangeling sabanjure njupuk tenggat sing kawitan teka antarane umur versi lokal lan tanggal sing dilebokake. Etungan umur diwiwiti saka panulisan lokal, sing bisa kedadean sawise penerbitan. Kadaluwarsa sing dilebokake berlaku nganti pungkasan dina ing zona wektu lokal lan ora berlaku maneh nalika versi owah. Aja ngenteni dina pungkasan kanggo ngganti kredensial sing bisa kadaluwarsa luwih awal. Layar uga menehi tandha referensi tanpa kabijakan wiwit 83 dina, nganggo pamriksan ing 90 dina. Iki mung pangeling umur, tanpa mbusak utawa ngowahi nilai.

## Nggawe rahasia kanggo panggunaan internal {#gerar-um-segredo-de-uso-interno}

Gunakna **Gawe rahasia internal anyar** mung yen kabeh sisih integrasi maca referensi sing padha lan sampeyan bisa miwiti maneh kanthi koordinasi. Komponen pungkasan ing jalur kudu `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token`, utawa `landing_bff_service_token`. Jeneng mung dadi saringan awal. Priksa tujuan lan format sing dibutuhake program.

Opsi iki nggawe 32 bita acak sing diwakili 64 karakter heksadesimal. Brankas ngautentikasi versi saiki, nulis calon, maca, lan mriksa nilai ing transaksi sing padha. Kesalahan mbatalake panulisan. Pamriksan kalebu proyek, lingkungan, lan variabel sing digandhengake. Owah-owahan ing versi utawa gandhengan mbutuhake pamriksan anyar. Kanggo nyepetake pertukaran, gunakna **Rotasi saiki** ing kabijakan pambangkitan sing wis disarujuki.

**Wiwitana maneh konsumen.** Proses sing wis ana njaga lingkungan lawas. Pamriksan lokal nglindhungi panulisan, nanging ora nyoba layanan njaba. Aja ngotomatisasi integrasi sing ora tahan transisi antarane versi. Kanggo JWT, enkripsi data, webhook, basis data, lan sandhi pihak katelu, gunakna pangeling lan prosedur saka penerbit.

## OpenAI nganggo akun layanan {#openai-com-conta-de-servico}

Integrasi iki ora wajib lan mbutuhake akun layanan khusus ing proyek OpenAI. Luwih becik nggunakake [federasi identitas](https://developers.openai.com/api/docs/guides/workload-identity-federation) yen lingkungan sampeyan bisa ora nggunakake kredensial administratif permanen. VaultCenter 0.7.0 nggunakake [Admin API](https://developers.openai.com/api/docs/guides/api-keys) kanggo nggawe referensi anyar. Ora nggunakake kunci pribadi utawa kunci sing wis ana. Priksa ijin organisasi lan watesan wektu berlaku sadurunge ngaktifake.

Conto nggunakake pengenal fiktif lan mung maringi maca model. Kanggo aplikasi nyata, priksa cakupan sing dibutuhake lan baleni `--scope` kanggo saben ijin tambahan. Peran akun lan kunci kudu ngidini `api.model.read`. Aja nglebokake kredensial administratif ing argumen, file proyek, utawa ing chat.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Priksa rencana ing terminal lokal. Persetujuan nganggo `ATIVAR` lan sandhi brankas ngidini penerbitan pisanan langsung lan pertukaran sabanjure. Lebokna kunci administratif mung ing kolom sing didhelikake. Kunci iki disimpen kanthi dienkripsi ing instalasi iki lan ing njaba gandhengan, MCP, lan serep portabel.
2. Klien njaluk konfirmasi wektu berlaku, mriksa proyek, pemilik, lan kahanan, lan nyoba autentikasi kanthi nampilake model. Pitakon iki ora nglakokake inferensi. Panyedhiya bisa ngilangi cakupan ing wangsulan. Priksa uga ijin ing panel sadurunge ngowahi kabijakan aksès.
3. Gandhengna `/local/managed/openai/exemplo` ing app. Cobanen perintah sing wis diidini ing saben proyek lan lingkungan sing bener-bener nggunakake integrasi. Ing peluncur lokal, gunakna pamriksan sing nampa kabeh gandhengan. Siklus pisanan ngenteni paling ora siji gandhengan lan cathetan sukses nganggo versi saiki.
4. Nalika tenggat teka, VaultCenter ngetokake, mriksa validitas, lan nulis versi liyane. Versi sadurunge dadi ngenteni. Wiwitana maneh proses liyane sadurunge ngrampungake pamriksan. **Siji perintah nganggo metu nol saben proyek lan lingkungan ora mbuktekake kabeh proses wis pindhah.** Pamriksan anyar autentikasi lan gandhengan sadurunge nyabut kunci sadurunge, sing mung dibangkitake dening VaultCenter.
5. Kadaluwarsa ing panyedhiya tetep berlaku yen komputer mati, jaringan gagal, gantungan kunci dikunci, utawa konsumen isih ngenteni. Pilih wektu berlaku sing luwih dawa tinimbang interval, nganggo ruang cukup kanggo tes. Ora bakal ana penerbitan liyane anggere pertukaran sadurunge isih ngenteni.

### Mungkasi utawa ngrukunake kegagalan {#interromper-ou-reconciliar-uma-falha}

Yen panyedhiya ora ngonfirmasi penerbitan utawa pambusakan, otomatisasi mungkasi upaya anyar kanggo operasi iku. Priksa ing panel akun layanan lan jeneng `VaultCenter-<alias>-v<N>`. Wangsulan sing ora lengkap bisa tegese kunci wis digawe. Kenali versi endi sing digunakake sadurunge nyabut kredensial. Aja mbaleni penerbitan tanpa mriksa.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Panonaktifan mbutuhake konfirmasi lan sandhi. Iki mbusak otorisasi administratif lokal lan njaga kunci sing wis diterbitake. Kanggo miwiti maneh sawise dipateni, priksa panyedhiya, gunakna alias liyane, lan pindhahna gandhengan. Sawise mulihake serep ing instalasi liyane, riwayat sing dienkripsi tetep kasedhiya tanpa ngimpor kabijakan utawa otorisasi saka mesin sadurunge.

## Nalika penjadwal mlaku {#quando-o-agendador-roda}

Nalika desktop mbukak, penjadwal takon kabijakan nalika diwiwiti lan sawise iku saben 15 menit. Jendela bisa dikunci. Gantungan kunci sesi kudu kasedhiya. Nutup aplikasi mungkasi penjadwal iki. Ing Linux, timer pangguna sing ora wajib mriksa saben jam, kalebu nalika desktop ditutup. Ora ana timer sing diinstal utawa diuripake dening pembaruan.

Perintah `vaultcenter-rotate tick --notify` ngolah tindakan sing wis diidini lan wis tekan tenggat. **Perintah iki bisa nindakake pertukaran nyata.** Output mung ngemot cacahan. Notifikasi sing ora wajib nggunakake `/usr/bin/notify-send`. Kalorone cara eksekusi nggunakake kunci sing padha kanggo nyegah siklus bebarengan.

Kanggo nginstal timer ora wajib nganggo file saka paket RPM utawa DEB, priksa isi unit sadurunge ngaktifake. Ing paket portabel, ganti baris pisanan nganggo folder sing wis diekstrak. Yen wis ana file sing bisa dieksekusi nganggo jeneng sing padha ing `~/.local/bin`, priksa asale sadurunge nggantine.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Kanggo mungkasi timer, jalanna `systemctl --user disable --now vaultcenter-rotate.timer`. Pateni uga kabijakan saben kunci kanggo mungkasi eksekusi liwat desktop. Timer sing disebarake nganggep folder data standar ing Linux.

Waca uga [sesi AWS sauntara](temporary-sessions.md), [kemampuan miturut panyedhiya](providers.md), lan [watesan keamanan](security.md).
