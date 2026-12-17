---
title: S3 備份
---

# 喺 Linux 上面備份到 S3 嘅可攜副本

呢個服務會喺使用者登入嘅期間，追蹤本機密鑰庫。SQLite 一有寫入，就等兩秒，將狀態同上一次確認嘅傳送比較，有改動就建立一份副本。登入之後同大約每五分鐘都會檢查一次。快速嘅改動，可能只會產生一份載有多個密鑰版本嘅副本。

檔案仍然係 `VCBACK01` 格式。請用你喺啟用系列時揀嘅副本嘅同一個復原短語。如果要復原，下載想要嘅版本，並喺空嘅密鑰庫開啟 **恢復備份**。副本包含參照、值同版本記錄。項目清單同執行權限係分開嘅。服務唔會將 SQLite 資料庫、驗證數據或者鑰匙圈項目複製到 AWS。

## 第一次安裝 {#primeira-instalacao}

呢個設定係選用。安裝程式唔會建立帳號、儲存桶或者 IAM 使用者。佢喺有使用者 systemd 同已解鎖 Secret Service 嘅 Linux 圖形工作階段入面，用預設嘅本機密鑰庫。如果呢部機已經有服務，請喺 [操作](#operacao-no-computador-configurado) 一節核對佢嘅狀態。唔好喺現有設定上面重複安裝。

1. 喺 VaultCenter 入面建立一份最新嘅可攜副本，並喺空嘅密鑰庫核對復原。將短語分開保管。喺完成設定之前，避免編輯密鑰。
2. 喺目標 AWS 帳號準備一個私人、通用嘅 S3 儲存桶：停用 ACL、開啟所有公開存取封鎖、SSE-S3，同 [已啟用嘅版本控制](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html)。第一次啟用版本控制之後，等 15 分鐘。用冇句點嘅名稱。物件 `portable/VaultCenter.vcbackup` 必須係空閒嘅。每個密鑰庫用唔同嘅儲存桶。
3. 建立一個專用於上傳嘅 IAM 使用者，冇自訂路徑、主控台登入、群組或者其他權限。將下面嘅 `meu-bucket-de-backup` 換成你揀嘅名稱，並將政策附加到使用者。建立一把專用嘅存取密鑰，並準備好喺終端機輸入。唔好用管理憑證。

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

4. 確認你有 Python 3.11 或者更新、`/usr/bin/secret-tool`、`/usr/bin/systemctl`，同喺 `~/.local/bin/aws` 嘅 AWS CLI v2。如果你喺另一個路徑用 AWS CLI v2，請喺預期位置建立一個連去嗰個執行檔嘅連結。用擁有密鑰庫嘅同一個 Linux 帳號，唔好用 `sudo`。
5. 如果已經裝咗 RPM 或者 DEB，進入 `/usr/lib/vaultcenter`。如果用完整嘅 `.tar.gz` 套件，進入含有 `bin/` 同 `scripts/` 嘅解壓縮資料夾。喺 Bash 執行下面嘅指令。頭四個欄位識別目的地。佢哋冇一個係存取密鑰 ID。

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

核對目的地，輸入 `ATIVAR`，並喺隱藏欄位輸入本機密碼同副本嘅短語。之後，喺安裝程式嘅兩個隱藏欄位輸入 IAM 存取密鑰 ID 同秘密存取密鑰。絕對唔好將呢啲值放喺指令行。第一次傳送用你已經核對過嘅副本。要等 S3 確認寫入之後，監控先會啟用。

如果安裝程式顯示可以繼續，請喺同一個發行版用相同嘅參數加 `--resume` 重複指令。如果物件已經存在，但冇本機收據，喺任何新嘗試之前，請先喺 AWS 核對版本同檔案。第一次傳送永遠唔會取代現有物件。

## 授權同限制 {#autorizacao-e-limites}

- 授權係本機嘅，而且獨立於 MCP。`vaultcenter-backup enable` 指令會要求終端機確認、本機密碼，同一份已測試備份嘅短語。佢喺授權之前，驗證檔案並同密鑰庫比較內容。
- 呢個系列用新嘅 Argon2id salt。VaultCenter 只保存 salt 同系列嘅衍生密鑰，由系統密鑰加密，並綁定密鑰庫身份同 S3 目的地。每個檔案用隨機嘅 192 位元 nonce 同 XChaCha20-Poly1305。密碼同復原短語唔會放喺設定入面。
- 衍生密鑰可以開啟嗰個系列嘅自動副本。請保護本機工作階段同鑰匙圈。產生檔案嘅程序必須喺記憶體入面存取密鑰值。S3 整合收到嘅係加密檔案。
- 授權會一直有效，直到撤銷。建立新嘅手動備份或者更改本機密碼，唔會改變自動系列嘅短語。如果要更換短語，請撤銷存取，並用同一個密鑰庫嘅最新副本授權新嘅系列。舊版本仍然需要產生佢哋嘅短語。
- 傳送程式用 Secret Service 入面一個專用憑證，同一個俾 AWS CLI 用嘅密封匿名描述符。唔會用呢部機嘅管理設定檔。需要嘅 IAM 授權係對物件 `portable/VaultCenter.vcbackup` 嘅 `s3:PutObject`，配合 HTTPS 同 SSE-S3 AES256。唔好俾傳送程式讀取、列出或者刪除權限。復原需要另一個有讀取權限嘅登入。
- 用私人儲存桶，停用 ACL、啟用版本控制，並封鎖公開存取。系統會透過 STS 核對帳號同使用者、預期嘅儲存桶擁有者、SHA-256 校驗和回應，同版本識別碼。本機檔案同收據，只會喺 S3 確認之後先更新。回應遺失，重新傳送時可能造成新版本。
- 版本控制保留之前嘅世代。有管理權力嘅人仍然可以移除佢哋。服務唔用 Object Lock，亦唔設定到期或者自動刪除。

## 喺已設定嘅電腦上操作 {#operacao-no-computador-configurado}

`vaultcenter-backup` 輔助指令係喺 Linux 上面單獨編譯。服務嘅安裝係選用同本機嘅。預設應用程式唔會啟用 AWS 帳號，亦唔會建立雲端資源。

| 組件 | 位置 |
| --- | --- |
| 授權指令 | `~/.local/bin/vaultcenter-backup` |
| 產生器同傳送程式 | `~/.local/libexec/vaultcenter-backup` 同 `~/.local/libexec/vaultcenter-s3.py` |
| 私人設定 | `~/.config/vaultcenter-s3/config.json` |
| 最後一份已確認嘅副本 | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3 收據 | `~/.local/state/vaultcenter-s3/latest.json` |
| 使用者單元 | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

收據記錄 UTC 日期、數量、S3 版本識別碼、目的地同加密檔案嘅摘要。標記 `~/.local/state/vaultcenter-s3/pending` 表示上一次嘗試失敗。工作階段開住嘅時候，服務每小時最多顯示一次失敗通知。冇改動嘅副本唔會對 AWS 產生流量。

如果要核對監控同最近嘅嘗試，用

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

如果要暫停傳送，用

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

如果要喺授權仍然有效嘅時候恢復，用

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

如果要取消系列，暫停傳送，並喺本機終端機執行 `vaultcenter-backup revoke`。呢個指令會移除加密嘅授權。之前嘅備份會保留。如果要永久退役呢部機，亦要喺 IAM 停用專用憑證，並移除 Secret Service 入面嘅項目。撤銷本機存取，唔會令網絡憑證失效。

## 隔離測試 {#teste-isolado}

測試用一個記憶體入面嘅暫存資料夾、另一個鑰匙圈，同一個冇網絡連接嘅 S3 API 模擬。需要 Linux、Bubblewrap、GNOME 嘅 Secret Service、D-Bus、Python 3 同 pexpect。

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
