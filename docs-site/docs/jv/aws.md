---
title: AWS Parameter Store
---

# AWS Parameter Store

Brankas lokal wis cukup kanggo sing nyambut gawe dhewe. Kanggo nuduhake kunci karo tim, sambungna prefiks AWS Systems Manager Parameter Store. VaultCenter nyambut gawe nganggo parameter hierarkis jinis `SecureString` lan ora tau mindhah nilai antarane brankas lokal lan AWS.

## Nyambungake liwat app {#conectar-pelo-app}

1. Setel profil AWS CLI v2 nganggo [aksès winates ing prefiks proyek](#exemplo-de-politica-de-leitura). Bukak pamilih brankas lan pilih nyambungake akun. Pilih profil lan wilayah.
2. Priksa akun sing diidentifikasi STS. Wenehana jeneng brankas lan lebokna folder, contone `/equipe/dev`. Gunakna brankas beda kanggo akun pribadi lan akun organisasi.
3. Ing **Kunci**, pilih parameter sing wis ana utawa gawe `SecureString`. Ing **Proyek**, daftarna folder lan lingkungan. Gunakna **Gandhengake** kanggo nggandhengake jalur karo jeneng sing dibutuhake program.
4. Kanggo pindhah saka file, bukak **Impor file .env**. Priksa jeneng, duplikat, lan tujuan. File asli dijaga, lan impor ora gelem ngganti nilai sing beda.
5. Idinana perintah sing dipercaya lan jalanna. Proses nampa variabel ing lingkungan lan, ing eksekusi sabanjure, versi sing wis dianyari.

Siji parameter bisa nglayani luwih saka siji proyek ing brankas sing padha.

| Proyek | Variabel sing ditampa | Sumber ing SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indeksir | `API_KEY` | `/equipe/dev/shared/model` |

Pambandhingan duplikat iku ora wajib lan ditindakake ing memori. Pitakon kunci biasa mung njupuk metadata. Riwayat ngidini mulihake versi sadurunge minangka versi anyar. Ngganti ing SSM ora ngetokake utawa nyabut kunci ing panyedhiya njaba. Langkah sing padha liwat terminal ana ing [VaultCenter ing terminal](cli.md#conectar-uma-conta).

## Nemokake parameter ing konsol {#encontrar-os-parametros-no-console}

Parameter Store minangka bagean saka AWS Systems Manager (SSM). Ing [konsol Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), pilih akun lan wilayah sing padha karo brankas lan bukak **Parameter Store**.

## Profil {#perfis}

Gunakna identitas pangembangan nganggo ijin winates. Kanggo IAM Identity Center, setel profil nganggo `aws configure sso` lan anyarana sesi nganggo `aws sso login --profile equipe-dev`. Profil login liwat konsol nggunakake `aws login --profile equipe-dev` yen cocog karo instalasi AWS CLI v2.

Desktop nggunakake AWS CLI ing `PATH` kanggo nampilake profil lan mbukak login. SDK Rust ngrampungake profil sing dipilih lan mriksa akun liwat STS. Profil sing gumantung marang `credential_process` ora ditrima. Gunakna wilayah komersial saka partisi `aws`. Endpoint STS lan SSM ditemtokake dening aplikasi. Aja nggunakake endpoint khusus utawa wilayah Cina.

## Conto kabijakan maca {#exemplo-de-politica-de-leitura}

Conto nggunakake akun fiktif. Setelen wilayah, akun, lan prefiks sadurunge menehi ijin. Wiwitana ing lingkungan tes. Priksa ijin sing wis diwenehake dening kabijakan liyane.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

Tindakan [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) mbutuhake `Resource: "*"`. Sanajan layar nyaring asile, ijin iki ngidini njaluk metadata parameter liyane ing wilayah saka njaba aplikasi. Aja nglebokake rahasia ing jeneng utawa katrangan. Yen jenenge dhewe kudu diisolasi, pisahna akun.

- Kanggo takon lan mulihake versi, tambahana `ssm:GetParameterHistory` ing blok kaping pindho. Ijin iki uga bisa mbukak versi saiki. Anggepen minangka aksès maca rahasia.
- Kanggo nggawe, ngimpor, nganyari, utawa mulihake, tambahana `ssm:PutParameter` ing blok kaping pindho. Verifikasi panulisan mbutuhake maca. Ora ana alur sing mbutuhake ijin mbusak.
- Pambandhingan lan eksekusi nggunakake `GetParameter` siji-siji. Ora perlu ngidini `GetParametersByPath`, utawa aksès amba menyang kabeh jalur.
- Kanggo parameter sing dilindhungi nganggo kunci KMS sing dikelola pelanggan, priksa uga kabijakan kunci iku. Watesana ijin ing kunci sing bener. Maca mbutuhake `kms:Decrypt`, panulisan Standard nggunakake `kms:Encrypt`, lan sing lanjut nggunakake `kms:GenerateDataKey`. Waca [dokumentasi enkripsi Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Parameter anyar nggunakake tingkat Standard. Kanggo njaluk kunci dhewe ing panulisan, lebokna ARN lengkap kunci KMS nalika nyambungake ruang kerja, utawa gunakna `connect --kms-key-id ARN`. Kunci kudu kagungane wilayah lan akun sing dipilih. Yen ARN ora ana, standar nggawe yaiku `alias/aws/ssm`. Pembaruan njaga kunci lan tingkat sing wis ana lan ditolak yen pengenal beda karo ARN sing dibutuhake. Opsi iki ora mindhah parameter sing wis ana lan ora mbatesi maca liwat KMS. Terapna watesan maca liwat IAM lan kabijakan kunci. Watesan panulisan aplikasi yaiku 4096 bita.

Aplikasi ora nggawe pangguna, ora ngowahi kabijakan IAM, ora maringi aksès antar-akun, lan ora nyediakake kunci KMS. Waca [pandhuan aksès Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) sadurunge ngaktifake panulisan.
