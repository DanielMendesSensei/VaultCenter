# Pemecahan masalah

Masalah umum, artinya, dan apa yang perlu dilakukan. Jika kasus Anda tidak ada di sini, buka [issue di GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) dengan data fiktif. Untuk celah keamanan, gunakan [kanal pribadi](security.md#comunicar-problemas).

## Keyring tidak tersedia {#chaveiro-indisponivel}

Brankas lokal menyimpan kunci enkripsi di keyring sistem. Di Linux, ini memerlukan sesi grafis dengan Secret Service, seperti GNOME Keyring.

1. Pastikan Anda masuk lewat sesi grafis, bukan hanya lewat SSH.
2. Buka kunci keyring dan coba lagi.
3. Jika entri keyring hilang, jangan hapus katalog dan jangan instal ulang aplikasi: itu tidak memulihkan kuncinya. Simpan folder lama dan pulihkan cadangan di instalasi terpisah, seperti yang ditunjukkan [panduan brankas lokal](local-vault.md#recuperar-em-outro-computador).

## Aplikasi tidak terbuka: versi glibc {#o-app-nao-abre-versao-da-glibc}

Build yang dirilis membutuhkan glibc 2.39 atau lebih baru. Distribusi yang lebih lama menampilkan kesalahan dengan `GLIBC_2.39 not found`. Perbarui distribusinya atau [kompilasi dari kode sumber](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Paket RPM dan DEB menaruh CLI di `/usr/lib/vaultcenter/bin`, di luar `PATH`. Buat tautan di `~/.local/bin`, seperti yang ditunjukkan di [instalasi](install.md#instalar).

## Agen tidak melihat alat VaultCenter {#o-agente-nao-ve-as-ferramentas}

Dengan peta proyek pribadi, server MCP hanya menawarkan alat bila proses dimulai di dalam folder yang terdaftar. Di luar peta, server tanpa alat, dan itu disengaja.

- Pastikan klien membuka sesi di folder proyek.
- Pastikan folder itu ada di `~/.config/vaultcenter/projects.json`.
- Setelah mengubah tautan, mulai ulang sesi MCP. Sesi lama tetap memakai revisi sebelumnya.

Detailnya ada di [Agen dan MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Permintaan AI menghilang {#o-pedido-da-ia-sumiu}

Permintaan yang menunggu kedaluwarsa dalam 15 menit. Minta lagi kepada agen dan buka **Permintaan AI** di brankas yang sesuai. Jika kartu peninjauan tidak muncul di obrolan, gunakan **Brankas lokal → Permintaan AI → Tinjau sekaligus**.

## Kartu muncul tanpa tombol {#o-cartao-aparece-sem-botoes}

Pada versi 0.6.0 dan 0.7.0, kartu MCP App terhenti di "Review in VaultCenter", tanpa **Tinjau di komputer ini**. Klien memblokir skrip kartu karena hash-nya di kebijakan keamanan (CSP) kartu sudah usang pada versi-versi itu. Versi 0.7.1 memperbaiki cacat ini: perbarui VaultCenter dan mulai ulang klien AI. Sampai Anda memperbarui, permintaan tetap valid: buka **Brankas lokal → Permintaan AI** di aplikasi dan setujui dari sana.

## Pemilih proyek tidak muncul {#o-seletor-de-projeto-nao-aparece}

Mode `--choose-project`, yang dipakai pada klien tanpa folder tetap seperti Claude Desktop, membuka pemilih lewat Zenity. Instal Zenity dan pastikan klien berjalan di sesi grafis Anda.

## `doctor` berakhir dengan kode 2 {#doctor-termina-com-codigo-2}

Diagnosis memakai tiga kode keluar:

| Kode | Arti |
| --- | --- |
| `0` | Semuanya mutakhir. |
| `2` | Ada nama yang hilang atau ada program yang berjalan dengan versi lama. Mulai ulang program atau periksa tautannya. |
| `1` | Pencarian gagal, misalnya karena sesi AWS kedaluwarsa. |

## Eksekusi ditolak {#a-execucao-foi-recusada}

Otorisasi gugur ketika folder, tautan, atau berkas eksekusi berubah. Inti program membandingkan SHA-256 berkas eksekusi pada setiap eksekusi, sehingga pembaruan program juga memerlukan persetujuan baru. Tinjau perintahnya dan otorisasi lagi.

Di luar terminal interaktif, eksekusi berjalan dalam mode terbatas: tanpa masukan dan tanpa keluaran, dengan batas lima menit.

## Sesi AWS kedaluwarsa {#a-sessao-aws-expirou}

Perbarui login profil dengan `aws sso login --profile <perfil>` atau `aws login --profile <perfil>` lalu coba lagi. Profil yang bergantung pada `credential_process` tidak didukung, begitu pula wilayah Tiongkok. Lihat [AWS Parameter Store](aws.md#perfis).

## Impor menolak sebuah nilai {#a-importacao-recusou-um-valor}

Impor tidak mengganti nilai berbeda yang sudah tersimpan di tujuan. Pilih path lain atau periksa mana dari keduanya yang benar sebelum menulis versi baru. Jika kegagalan jaringan menghentikan beberapa pembuatan di AWS, periksa `list` dan `audit` sebelum mengulang.

## Terjemahan terasa keliru {#uma-traducao-parece-errada}

Terjemahan aplikasi dan dokumentasi ini dibuat dengan AI dan belum ditinjau penutur asli. Pada dialog aplikasi, tombol **English** menampilkan teks acuan. Sebelum menyetujui apa pun, periksa folder, lingkungan, aksi, dan tujuannya. Koreksi sangat disambut; lihat [Bahasa](languages.md#como-contribuir).
