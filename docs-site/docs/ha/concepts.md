# Ma'anoni

VaultCenter yana raba abubuwa uku da yawanci ake haɗawa a cikin `.env`: ƙimar sirri, sunan da kowane shiri yake tsammani, da izinin amfani da ƙimar. Wannan shafin yana bayanin kalmomin da ke bayyana a manhaja, a CLI da kuma a MCP.

## Ma'ajiya {#cofre}

Ma'ajiya (a CLI, wani sarari da ake zaɓa da `-w`) wuri ne da maɓallai suke. Akwai nau'i uku:

| Ma'ajiya | Inda ƙimomi suke | Lokacin amfani |
| --- | --- | --- |
| **Ma'ajiyar sirri ta na'ura** | A fayil ɗin `local.sqlite3` na wannan kwamfuta, an ɓoye su da maɓallin da ke keyring na tsarin | Na asali. Yana aiki ba tare da intanet ba. Hanyoyi suna farawa da `/local/`. |
| **Asusun AWS** | A AWS Systems Manager Parameter Store, a matsayin `SecureString` | Don raba maɓallai da ƙungiya. Kowace ma'ajiyar AWS tana ɗaure da bayanin martaba, asusu, yanki da prefix. |
| **Demo** | A ko'ina: ƙimomin na ƙirƙira ne | Don sanin manhajar ba tare da shaidar shiga ba. |

A CLI, rashin `-w` koyaushe yana zaɓar ma'ajiyar gida. Babban fayil na yanzu ba ya zaɓar asusun AWS da kansa.

## Maɓalli da sigar {#chave-e-versao}

Maɓalli ƙimar sirri ce da ake adanawa a wata hanya, kamar `/local/shared/model` ko `/equipe/dev/shared/model`. Kowane rubutu yana ƙirƙirar sabuwar sigar (`v1`, `v2`...). Tarihi yana adana sigogin da suka gabata, kuma dawo da tsohuwar sigar yana kwafar ta a matsayin sabuwa, ba tare da share komai ba.

Canza ƙima a VaultCenter ba ya bayar ko soke shaidar shiga a sabis ɗin asali. Wannan ya dogara da mai samar da sabis; duba [Masu samarwa](providers.md).

## Aiki, muhalli da haɗi {#projeto-ambiente-e-vinculo}

- **Aiki** babban fayil ne da aka yi wa rajista da suna, kamar `editor`.
- **Muhalli** yana raba saitunan aiki ɗaya, kamar `dev` da `prod`. Na asali shi ne `dev`.
- **Haɗi** yana haɗa sunan mai canji da hanyar maɓalli, misali `MODEL_KEY=/local/shared/model`.

Ayyuka da yawa za su iya nuni zuwa maɓalli ɗaya da sunaye daban-daban. Idan maɓalli ya canza, kowa yana karɓar sabuwar sigar a gudanarwa ta gaba, kuma binciken yana nuna waɗanda suka gudana da ta da.

## Izini {#autorizacao}

Izini yana ba wa takamaiman umarni (fayil mai gudana, hujjoji da babban fayil) damar karɓar ƙimomin wani aiki da muhalli. Yana da wa'adi kuma yana faɗuwa idan babban fayil, haɗe-haɗe ko fayil mai gudana ya canza. Cibiyar tana duba SHA-256 na fayil ɗin kafin kowace gudanarwa.

Akwai hanyoyin izini uku, masu zaman kansu daga juna:

| Hanya | Wanda yake amfani | Inda ake amincewa |
| --- | --- | --- |
| Ayyukan CLI | `vaultcenter run` | Kalmar sirri da tabbatarwa a tasha, daga minti 1 zuwa 1440 |
| Aiki tabbatacce na MCP | Wakilin AI, da `vaultcenter_run` | Amincewa da aikin ɗaya ta CLI |
| Shirye-shiryen gida | `vaultcenter-app` a Linux | Dubawa a tasha, awa 24 a matsayin na asali |

## Buƙatun AI {#pedidos-da-ia}

Wakilin da aka haɗa ta MCP zai iya neman a ƙirƙira, adana, shigo da ko haɗa maɓallai. Buƙatar tana shiga layin **Buƙatun AI** na manhajar kuma tana ƙarewa cikin mintuna 15. Kana amincewa da kalmar sirri ta gida da tabbatarwar tsarin. Wakili yana karɓar sakamako kaɗai: sunaye da hanyoyin da aka amince, ba ƙimomi ba. Duba [Wakilai da MCP](agents.md).

## Madadin mai ɗaukuwa da manifest {#backup-portatil-e-manifesto}

- **Madadin mai ɗaukuwa** (`.vcbackup`) yana ɗauke da dukkan sigogin maɓallan gida, jimlar dawowa ce ke kare shi. Ba ya ɗaukar ayyuka, haɗe-haɗe ko izini.
- **Manifest** (`vault.toml`) yana ɗauke da nassoshin aiki kaɗai: sunayen masu canji da hanyoyi, ba tare da ƙimomi ba. Yana taimakawa wajen sake ƙirƙirar haɗe-haɗe a wata na'ura.

## Inda bayanai suke {#onde-ficam-os-dados}

- **Ma'ajiyar gida:** kowace sigar tana a `local.sqlite3`, ƙimar an ɓoye ta da XChaCha20-Poly1305. Maɓalli bazuwar na bit 256 yana cikin keyring na tsarin.
- **AWS:** sigogin suna cikin Parameter Store a matsayin `SecureString`. VaultCenter yana tabbatar da asusu ta STS kafin ya shiga SSM. Sabbin sigogi suna amfani da matakin Standard da maɓallin KMS da aka saita don rubutu, ko na asali na SSM.
- **A wannan kwamfuta:** SQLite yana adana bayanan martaba da suna, asusu, yanki, hanyoyi, haɗe-haɗe, sigogin da aka lura da su, izini da abubuwan da suka faru. Tarihi yana adana har abubuwa 200 ga kowace ma'ajiya. A Linux, babban fayil na asali shi ne `~/.local/share/vaultcenter`.
- **Kalmar sirri ta gida** tana kare taga da ayyuka masu muhimmanci a tasha. Izinin da ke aiki yana ci gaba ko da taga a kulle.

Shirin da aka ba izini zai iya karanta da aika masu canji da yake karɓa. Fitarwa ta bayyane tana ƙirƙirar fayil na rubutu fili. Cikakkun iyakoki suna a [samfurin tsaro](security.md).
