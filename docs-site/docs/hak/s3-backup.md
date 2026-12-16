---
title: S3 備份
---

# 在 Linux 頂背做可攜備份到 S3

使用者在登入期間，服務會追蹤本機金鑰庫。SQLite 寫入之後，佢會等兩秒，將狀態摎最後一擺確認傳送个狀態比較，有變動就產生一份備份。登入之後，摎大約每五分鐘，也會檢查一擺。快速个變更，可能會產生一份包含幾多個金鑰版本个備份。

檔案還係 `VCBACK01` 格式。請用啟用這個系列个時節，你替備份選个同一個復原通關片語。愛復原，請下載想愛个版本，再在空个金鑰庫打開 **復原備份**。備份包含參照、值摎版本歷程記錄。專案清單檔摎執行權限係分開个。服務毋會將 SQLite 資料庫、驗證資料，或者鑰匙圈个項目複製到 AWS。

## 第一擺安裝 {#primeira-instalacao}

這個設定係選用个。安裝程式毋會建立帳戶、bucket 或者 IAM 使用者。佢使用預設个本機金鑰庫，執行環境係有使用者層級 systemd，摎已解鎖 Secret Service 个 Linux 圖形工作階段。係講這部機器已經有服務，請在[運作](#operacao-no-computador-configurado)一節檢查狀態。毋好在現有設定頂背再安裝一擺。

1. 在 VaultCenter 新增一份最新个可攜備份，再在空个金鑰庫確認做得復原。片語另外保管。設定完成之前，請避免編輯金鑰。
2. 在目的 AWS 帳戶，準備一個私人个通用 S3 bucket，關閉 ACL、啟用所有公開存取封鎖、SSE-S3，同[已啟用版本控制](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)。第一擺啟用版本控制之後，請等 15 分鐘。名稱毋好有句點。物件 `portable/VaultCenter.vcbackup` 愛係空个。每個金鑰庫用毋同个 bucket。
3. 建立一個專門做上傳个 IAM 使用者，無自訂路徑、主控台登入、群組或者其他權限。將下面个 `meu-bucket-de-backup` 換成你選个名稱，再將政策指派分使用者。建立一組專用个存取金鑰，並準備好在終端機輸入。毋好用管理憑證。

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. 確認你有 Python 3.11 或者較新个版本、`/usr/bin/secret-tool`、`/usr/bin/systemctl`，摎在 `~/.local/bin/aws` 个 AWS CLI v2。係講你已經在其他路徑用 AWS CLI v2，請在預期个位置，替該執行檔建立一個連結。用擁有金鑰庫个同一個 Linux 帳戶，毋好用 `sudo`。
5. 已經安裝 RPM 或者 DEB 个時節，進入 `/usr/lib/vaultcenter`。用完整个 `.tar.gz` 套件个時節，進入包含 `bin/` 摎 `scripts/` 个解壓縮資料夾。在 Bash 執行下面个指令。前四個欄位識別目的地，佢兜都毋係存取金鑰个 ID。

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

核對目的地，輸入 `ATIVAR`，並在隱藏欄位輸入本機密碼摎備份个片語。然後在安裝程式个兩個隱藏欄位，輸入 IAM 存取金鑰个 ID 摎機密金鑰。毋好將這兜值放在指令列。第一擺上傳使用已經核對過个備份。要等 S3 確認寫入之後，監控正會啟用。

係講安裝程式表示做得繼續，請用同樣个參數，在同一個發行版本加上 `--resume` 重新執行指令。係講物件已經存在，卻無本機回條，再嘗試之前，請先在 AWS 核對版本摎檔案。第一擺上傳絕對毋會取代已經存在个物件。

## 授權摎限制 {#autorizacao-e-limites}

- 授權係本機个，摎 MCP 無關。指令 `vaultcenter-backup enable` 會在終端機要求確認、本機密碼，摎已經測試過个備份个片語。佢會先驗證檔案，並將內容摎金鑰庫比對，正授權。
- 這個系列使用新个 Argon2id salt。VaultCenter 淨保存系列个 salt 摎衍生金鑰，用系統金鑰加密，並綁定金鑰庫个身分摎 S3 目的地。每個檔案使用 192 位元个隨機 nonce 摎 XChaCha20-Poly1305。密碼摎復原通關片語無在設定內底。
- 衍生金鑰做得打開該系列个自動備份。請保護本機工作階段摎鑰匙圈。產生檔案个處理程序愛在記憶體內底存取值。S3 整合收到个係加密後个檔案。
- 授權會持續到被撤銷為止。新增另外一份手動備份，或者更改本機密碼，都毋會更改自動系列个片語。愛替換片語，請撤銷存取，再用同一個金鑰庫最近个備份，授權一個新系列。舊个版本還係愛當初產生佢兜个片語。
- 上傳者使用 Secret Service 內底个專用憑證，摎一個密封个匿名描述元給 AWS CLI。毋會使用機器个管理設定檔。需要个 IAM 授權係對物件 `portable/VaultCenter.vcbackup` 个 `s3:PutObject`，條件係 HTTPS 摎 SSE-S3 AES256。毋好授予上傳者讀取、列出或者刪除權限。復原愛用另外一個有讀取權限个登入。
- 請用私人 bucket，關閉 ACL、啟用版本控制，並封鎖公開存取。系統會透過 STS 驗證帳戶摎使用者、預期个 bucket 擁有者、SHA-256 校驗碼回應，摎版本識別碼。要等 S3 確認之後，本機檔案摎回條正會更新。回應遺失，重送可能會產生新个版本。
- 版本控制會保留之前个世代。有管理權力个人還係做得移除佢兜。服務毋使用 Object Lock，也毋設定到期或者自動刪除。

## 在設定好个電腦頂背運作 {#operacao-no-computador-configurado}

輔助指令 `vaultcenter-backup` 在 Linux 另外編譯。服務个安裝係選用，而且在本機進行。預設个應用程式毋會啟用 AWS 帳戶，也毋會在雲端建立資源。

| 元件 | 位置 |
| --- | --- |
| 授權指令 | `~/.local/bin/vaultcenter-backup` |
| 產生器摎上傳者 | `~/.local/libexec/vaultcenter-backup` 摎 `~/.local/libexec/vaultcenter-s3.py` |
| 私人設定 | `~/.config/vaultcenter-s3/config.json` |
| 最後一份已確認个備份 | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 回條 | `~/.local/state/vaultcenter-s3/latest.json` |
| 使用者單元 | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

回條記錄 UTC 日期、數量、S3 版本識別碼、目的地，摎加密檔案个摘要。標記 `~/.local/state/vaultcenter-s3/pending` 表示最近一擺嘗試失敗。工作階段開著个時節，服務每小時最多顯示一擺失敗通知。無變動个備份毋會對 AWS 產生流量。

愛檢查監控摎最近个嘗試，請用

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

愛暫停上傳，請用

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

授權還有效个時節，愛恢復，請用

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

愛取消這個系列，請暫停上傳，再在本機終端機執行 `vaultcenter-backup revoke`。指令會移除加密个授權。之前个備份會繼續保留。愛將機器永久退役，也請停用 IAM 內底个專用憑證，並移除 Secret Service 內底个項目。撤銷本機存取，並毋會令網路憑證失效。

## 獨立測試 {#teste-isolado}

測試使用記憶體內底个暫時資料夾、另外一個鑰匙圈，摎無網路連線个 S3 API 模擬。愛求 Linux、Bubblewrap、GNOME Secret Service、D-Bus、Python 3 摎 pexpect。

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
