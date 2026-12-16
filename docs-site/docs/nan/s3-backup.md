---
title: S3 備份
---

# 用 Linux 做可攜式的 S3 備份

使用者連線的時，服務會跟蹤本機金鑰庫。SQLite 有寫入了後，等兩秒，將狀態佮上尾確認送出的比較，有變動就建立一份備份。登入後佮大概逐五分鐘，嘛會檢查。快速的變動，可能只產生一份包含濟个金鑰版本的備份。

檔案猶是 `VCBACK01` 格式。請用你啟用這个系列的時，為備份揀的仝一个復原通關片語。欲復原，請下載想欲的版本，佇空的金鑰庫開啟 **復原備份**。備份包含參照、值佮版本歷程記錄。專案清單佮執行權限是分開的。服務袂共 SQLite 資料庫、驗證資料，抑是鑰匙圈的項目複製去 AWS。

## 第一擺安裝 {#primeira-instalacao}

這个設定是選擇性的。安裝程式袂建立帳戶、儲存貯體，抑是 IAM 使用者。伊用預設的本機金鑰庫，佇有使用者 systemd 佮已經開鎖的 Secret Service 的 Linux 圖形工作階段。若這部機器已經有服務，請佇[運作](#operacao-no-computador-configurado)這節核對伊的狀態。毋通佇現有的設定頂懸重複安裝。

1. 佇 VaultCenter，建立最新的可攜式備份，閣佇空的金鑰庫核對復原。通關片語愛另外保存。設定完成進前，避免編輯金鑰。
2. 佇目標 AWS 帳戶，準備一个私人、通用型的 S3 儲存貯體，ACL 停用、所有的公開存取封鎖攏開、SSE-S3，閣有[啟用版本控制](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)。第一擺啟用版本控制了後，請等 15 分鐘。名稱毋通有點。物件 `portable/VaultCenter.vcbackup` 愛是閒的。逐个金鑰庫用無仝的儲存貯體。
3. 建立一个專門做上傳的 IAM 使用者，無自訂路徑、無主控台登入、無群組，嘛無別的權限。共下跤的 `meu-bucket-de-backup` 換做你揀的名，閣共政策指派予這个使用者。建立專用的存取金鑰，閣準備好佇終端機輸入。毋通用管理憑證。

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

4. 確認你有 Python 3.11 抑是較新的、`/usr/bin/secret-tool`、`/usr/bin/systemctl`，佮佇 `~/.local/bin/aws` 的 AWS CLI v2。若你已經佇別的路徑用 AWS CLI v2，請佇預期的所在，建立連結到彼个執行檔。請用擁有金鑰庫的仝一个 Linux 帳號，毋通用 `sudo`。
5. 若是裝 RPM 抑是 DEB，進入 `/usr/lib/vaultcenter`。若是完整的 `.tar.gz` 套件，就進入解開了後，包含 `bin/` 佮 `scripts/` 的資料夾。佇 Bash 執行下跤的指令。頭四个欄位是指出目的地。其中無一个是存取金鑰的 ID。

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

核對目的地，輸入 `ATIVAR`，閣佇隱藏欄位提供本機密碼佮備份的通關片語。後來，佇安裝程式的兩个隱藏欄位，輸入 IAM 存取金鑰的 ID 佮祕密金鑰。永遠毋通共這寡值囥佇指令列。第一擺上傳用核對過的備份本身。監控器干焦佇 S3 確認寫入了後才啟用。

若安裝程式講會當繼續，請用仝款的參數，佇仝一个套件閣執行指令，閣加 `--resume`。若物件已經存在，毋過本機無收據，請佇做任何新的嘗試進前，佇 AWS 核對版本佮檔案。第一擺上傳永遠袂取代現有的物件。

## 授權佮限制 {#autorizacao-e-limites}

- 授權是本機的，佮 MCP 獨立。`vaultcenter-backup enable` 指令會要求佇終端機確認、本機密碼，佮一份已經測試過的備份的通關片語。伊會驗證檔案，閣佇授權進前共內容佮金鑰庫比較。
- 這个系列用新的 Argon2id salt。VaultCenter 干焦保存 salt 佮這个系列衍生的金鑰，用系統金鑰加密，閣綁定金鑰庫的身分佮 S3 目的地。逐个檔案攏用隨機的 192 位元 nonce 佮 XChaCha20-Poly1305。密碼佮復原通關片語袂佇設定內底。
- 衍生的金鑰會當開啟彼个系列的自動備份。請保護本機工作階段佮鑰匙圈。產生檔案的程序愛佇記憶體內底存取值。S3 整合收著的是加密的檔案。
- 授權到撤銷為止。做新的手動備份，抑是改本機密碼，並袂改著自動系列的通關片語。欲換通關片語，請撤銷存取，閣用仝一个金鑰庫最近的備份授權新的系列。舊的版本猶是愛當初產生伊的通關片語。
- 上傳者用 Secret Service 內底專用的憑證，佮一个予 AWS CLI 用、封起來的匿名描述符。伊無用機器的管理設定檔。需要的 IAM 授權是對物件 `portable/VaultCenter.vcbackup` 的 `s3:PutObject`，閣要求 HTTPS 佮 SSE-S3 AES256。毋通予上傳者讀取、列出抑是刪除的權限。復原愛另外一个有讀取權限的登入。
- 請用私人、停用 ACL、啟用版本控制，閣封鎖公開存取的儲存貯體。系統會用 STS 驗證帳戶佮使用者、預期的儲存貯體擁有者、SHA-256 checksum 的回應，佮版本識別碼。本機的檔案佮收據，干焦佇 S3 確認了後才更新。回應若遺失，重送的時可能會產生新的版本。
- 版本控制會保留較早的世代。有管理權力的人猶是會當共伊們移除。服務無用 Object Lock，嘛無設定到期抑是自動刪除。

## 已設定電腦的運作 {#operacao-no-computador-configurado}

輔助指令 `vaultcenter-backup` 是佇 Linux 另外編譯的。服務的安裝是選擇性的，閣是本機的。預設應用程式袂啟用 AWS 帳戶，嘛袂佇雲端建立資源。

| 元件 | 位置 |
| --- | --- |
| 授權指令 | `~/.local/bin/vaultcenter-backup` |
| 產生器佮上傳者 | `~/.local/libexec/vaultcenter-backup` 佮 `~/.local/libexec/vaultcenter-s3.py` |
| 私人設定 | `~/.config/vaultcenter-s3/config.json` |
| 上尾確認的備份 | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 收據 | `~/.local/state/vaultcenter-s3/latest.json` |
| 使用者單元 | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

收據記錄 UTC 日期、數量、S3 版本識別碼、目的地，佮加密檔案的摘要。標記 `~/.local/state/vaultcenter-s3/pending` 表示上尾一擺嘗試失敗。工作階段開啟的時，服務上濟逐點鐘顯示一擺失敗通知。無變動的備份，袂對 AWS 產生流量。

欲核對監控器佮最近的嘗試，請用

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

欲暫停上傳，請用

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

授權猶有效的時，欲繼續，請用

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

欲取消這个系列，請暫停上傳，閣佇本機終端機執行 `vaultcenter-backup revoke`。這个指令會移除加密的授權。較早的備份會留落來。若欲共機器永久退出，嘛請佇 IAM 停用專用的憑證，閣移除 Secret Service 的項目。撤銷本機存取，並袂予網路憑證失效。

## 隔離測試 {#teste-isolado}

測試用佇記憶體內底的暫時資料夾、別个鑰匙圈，佮無網路連線的 S3 API 模擬。需要 Linux、Bubblewrap、GNOME 的 Secret Service、D-Bus、Python 3 佮 pexpect。

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
