---
title: Sesi AWS sauntara
---

# Sesi AWS sauntara kanggo tugas lokal

`vaultcenter-session` maringake kredensial sauntara marang program sing dipilih pemilik brankas. Program iki nggunakake profil, akun, lan wilayah saka [ruang kerja AWS sing wis disambungake](aws.md). Bisa digunakake liwat terminal, tanpa piranti eksekusi ing MCP lan tanpa nggawe kunci ing brankas, ing SSM, utawa ing file `.env`.

## Kapan digunakake {#quando-usar}

Gunakna kanggo tugas cendhak sing asile bisa diverifikasi liwat kode metu utawa efek sing dikarepake ing layanan. Program mlaku ing folder saiki, tanpa input standar, output standar, utawa output kesalahan. VaultCenter nglaporake kode metu. Aja nggunakake karo layanan sing kudu mlaku terus-terusan utawa mbukak terminal interaktif.

Kompilasi nganggo `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Conto nggunakake jeneng fiktif. Ganti ruang kerja, peran, lan jalur nganggo program sing diinstal.

### Njupuk peran sajrone 15 menit {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Peran kudu ana ing akun ruang kerja lan ngidini principal profil njupuke. Pilih peran nganggo ijin minimal kanggo tugas. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) ngetokake sesi anyar sawise persetujuan. Ing perintah iki, standare 15 menit lan watese 60. Kredensial permanen saka profil bisa nandatangani panjaluk menyang STS, nanging ora tau diwenehake marang program. Ora ana pambentukan peran utawa owah-owahan kabijakan IAM.

### Nggunakake maneh wektu sisa saka sesi profil {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Tanpa `--role-arn`, profil kudu nyedhiyakake kredensial sauntara nganggo token, kadaluwarsa sing dikenal, lan wektu berlaku sisa antarane 30 detik lan 60 menit. Yen sesi SSO luwih dawa, gunakna peran nganggo durasi sing luwih cendhak. Perintah ora mbukak browser, ora nganyari login kanthi interaktif, lan ora nampa kredensial permanen minangka gantine.

## Apa sing dipriksa sadurunge nyarujuki {#o-que-conferir-antes-de-aprovar}

1. Priksa akun, profil, wilayah, peran utawa mode sesi, folder, file sing bisa dieksekusi, SHA-256, lan argumen. Aja nglebokake rahasia ing argumen. Argumen katon ing pamriksan lan bisa kasimpen ing riwayat terminal.
2. Ketik `EXECUTAR` lan sandhi lokal VaultCenter. Pamriksan kadaluwarsa ing limang menit lan mung berlaku sapisan. Program dipriksa maneh sadurunge diwiwiti. Eksekusi anyar mbutuhake otorisasi liyane.
3. Priksa kode metu. Acara `awsSession` nyathet ruang kerja, wilayah, wektu, lan asil sawise upaya, tanpa argumen utawa nilai kredensial.

Klien takon [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) kanggo ngonfirmasi akun asal. Yen ana peran, klien uga mriksa identitas sesi anyar nganggo kredensial sing diterbitake. Akun beda, peran sing ora cocog, token ilang, kunci permanen, kadaluwarsa sing ora dingerteni, utawa durasi ing njaba interval mungkasi operasi.

Program nampa `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION`, lan `AWS_DEFAULT_REGION` ing lingkungan resik. Pitakon marang metadata EC2 lan penggantian endpoint liwat konfigurasi dipateni. Profil asal lan kunci liyane saka brankas ora disuntikake. Peluncur mbatesi pangenteni nganti wektu sisa sesi lan nyoba mungkasi tugas nalika tekan wates iku. Kadaluwarsa sing efektif ditindakake dening AWS.

**Program lan turunane bisa nggunakake utawa nyalin kredensial.** Lakokna mung kode sing dipercaya. Pamriksan file sing bisa dieksekusi ora mriksa dependensi, skrip sing diwenehake minangka argumen, utawa aksès sing ditindakake program dhewe. Prefiks SSM saka ruang kerja mbatesi operasi VaultCenter, dudu ijin sesi ing IAM. Mungkasi tugas ora nyabut sesi ing AWS. Kredensial bisa tetep sah nganti kadaluwarsa.

## Amazon Bedrock {#amazon-bedrock}

Program sing nggunakake SDK AWS nganggo autentikasi SigV4 bisa nggunakake sesi ing ndhuwur, anggere peran ngidini operasi lan model. Klien sing mbutuhake `AWS_BEARER_TOKEN_BEDROCK` mbutuhake format liya. AWS nawakake [generator token cendhak resmi kanggo Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) kanggo Python, JavaScript, lan Java. Konsumen sing kompatibel bisa nelpon generator ing memori saka sesi sauntara. Token nurunake ijin principal lan kadaluwarsa paling akeh bareng karo sesi asal. VaultCenter ora ngowahi kunci permanen Bedrock lan ora nyimpen token sing digawe.
