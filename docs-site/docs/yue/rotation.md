---
title: 輪換同通知
---

# 本機密鑰庫嘅輪換同通知

更新會保留現有嘅密鑰。**預設唔會啟用任何自動輪換。** VaultCenter 會顯示本機密鑰嘅年齡，並容許你為每個參照揀一個政策。單靠連接到 Parameter Store，並唔會授權簽發或者撤銷憑證。

## 追蹤到期 {#acompanhar-vencimentos}

1. 喺目標密鑰開啟 **本機密鑰庫 → 密鑰 → 輪換與通知**。核對路徑、版本同已連結嘅應用程式。
2. 啟用排程，並用提醒處理外部服務簽發嘅憑證。設定 1 至 365 日嘅間隔，同一個細過間隔嘅提前時間。你亦可以填寫現行版本喺供應商嗰邊嘅到期日。
3. 核對修訂版本，輸入本機密碼，再批准原生確認。政策歷史記錄顯示最近 50 個事件，包括日期、結果同版本。值嘅歷史記錄係獨立嘅。

下一次通知會採用本機版本年齡同你填寫嘅日期之間，最先到嗰個期限。年齡由本機寫入時間起計，呢個時間可能比簽發時間遲。你填寫嘅到期日有效至當地時區嘅當日結束，並且喺版本改變之後失效。如果憑證可能更早過期，唔好等到最後一日先輪換。畫面亦會由 83 日起標示冇政策嘅參照，並喺 90 日要求審核。呢個只係年齡提示，唔會刪除或者改動密鑰值。

## 產生內部使用嘅密鑰 {#gerar-um-segredo-de-uso-interno}

淨係喺整合嘅所有一方都讀取同一個參照，而且你可以協調咁重新啟動佢哋嘅時候，先用 **產生新的內部密鑰**。路徑嘅最後一個部分必須係 `internal_service_token`、`internal_token`、`internal_shared_secret`、`local_service_token` 或者 `landing_bff_service_token`。名稱只係初步嘅篩選。請核對程式要求嘅用途同格式。

呢個選項會產生 32 個隨機位元組，以 64 個十六進位字元表示。密鑰庫驗證現行版本，寫入候選版本，並喺同一個交易入面讀取同核對值。一出錯就會取消寫入。審核包含已連結嘅項目、環境同變數。版本或者連結有變，就需要重新審核。如果想提前輪換，請對已批准嘅產生政策用 **立即輪換**。

**重新啟動使用者。** 現有程序保留舊環境。本機核對保護寫入，但唔會測試外部服務。避免將唔能容忍版本之間過渡嘅整合自動化。對於 JWT、數據加密、Webhook、資料庫同第三方密碼，請用提醒同簽發者嘅程序。

## 用服務帳號嘅 OpenAI {#openai-com-conta-de-servico}

呢個整合係選用，並需要 OpenAI 項目入面一個專用嘅服務帳號。如果你嘅環境可以唔使一個長期嘅管理憑證，優先用 [身份聯邦](https://developers.openai.com/api/docs/guides/workload-identity-federation)。VaultCenter 0.7.0 用 [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 建立新嘅參照。唔會採用個人密鑰或者現有密鑰。啟用之前，請核對組織嘅權限同有效期限制。

範例用虛構識別碼，並且只授予模型嘅讀取權。對於真實嘅應用程式，請檢查所需嘅範圍，每增加一個權限就重複一次 `--scope`。帳號嘅角色同密鑰都必須容許 `api.model.read`。千祈唔好將管理憑證放入參數、項目檔案或者對話。

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. 喺本機終端機核對計劃。用 `ATIVAR` 同密鑰庫密碼批准，會立即授權第一次簽發同之後嘅輪換。管理密鑰只喺隱藏欄位輸入。佢會加密存放喺呢個安裝，並且唔會喺連結、MCP 同可攜備份入面出現。
2. 客戶端要求確認有效期，核對項目、持有人同狀態，並透過列出模型嚟測試驗證。呢個查詢唔會執行推論。供應商嘅回應可能冇列出範圍。修改存取政策之前，亦要喺控制面板檢查權限。
3. 喺應用程式入面連結 `/local/managed/openai/exemplo`。喺每個真正會用到呢個整合嘅項目同環境，測試一個已授權嘅指令。喺本機啟動器入面，用一個接收所有連結嘅核對。第一個週期要等至少一個連結，同現行版本嘅成功記錄。
4. 到期時，VaultCenter 簽發、驗證，並寫入另一個版本。上一個版本保持待處理。喺完成核對之前，請重新啟動其他程序。**每個項目同環境一個退出碼為零嘅指令，並唔能證明所有程序都已經遷移。** 喺專門撤銷 VaultCenter 產生嘅上一把密鑰之前，要先再核對一次驗證同連結。
5. 就算電腦關咗、網絡失敗、鑰匙圈鎖住，或者有使用者仲待處理，供應商嘅到期日仍然有效。請揀比間隔更長嘅有效期，並預留足夠時間做測試。上一次輪換仲待處理嘅時候，唔會再有另一次簽發。

### 中斷或者核對失敗 {#interromper-ou-reconciliar-uma-falha}

如果供應商冇確認簽發或者刪除，自動化會停止嗰個操作嘅新嘗試。請喺控制面板核對服務帳號同名稱 `VaultCenter-<alias>-v<N>`。回應唔完整，可能代表一把密鑰已經建立。撤走憑證之前，先確認邊個版本喺度用。絕對唔好盲目重複簽發。

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

停用需要確認同密碼。佢會移除本機管理授權，並保留已簽發嘅密鑰。如果停用之後想重新開始，請檢查供應商，用另一個 alias，並遷移連結。喺另一個安裝復原備份之後，加密嘅歷史記錄仍然可用，但唔會匯入上一部機嘅政策或者授權。

## 排程幾時運行 {#quando-o-agendador-roda}

桌面版開住嘅時候，排程器會喺啟動時查詢政策，之後每 15 分鐘查一次。視窗可以係鎖住嘅。工作階段嘅鑰匙圈必須可用。關閉應用程式就會中斷呢個排程器。喺 Linux 上面，選用嘅使用者計時器每小時檢查一次，連桌面版關住都一樣。更新唔會安裝或者啟動任何計時器。

`vaultcenter-rotate tick --notify` 指令會處理已經到期而且獲授權嘅操作。**佢可能會進行真實嘅輪換。** 輸出只有數量。選用嘅通知用 `/usr/bin/notify-send`。兩種執行方式用同一個鎖，避免週期同時進行。

如果要用 RPM 或者 DEB 套件嘅檔案安裝選用嘅計時器，啟用之前請先核對單元嘅內容。喺可攜套件入面，請將第一行換成解壓縮出嚟嘅資料夾。如果 `~/.local/bin` 入面已經有同名嘅執行檔，替換之前請核對來源。

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

如果要停止計時器，執行 `systemctl --user disable --now vaultcenter-rotate.timer`。亦要停用每把密鑰嘅政策，先可以停止桌面版嘅執行。隨附嘅計時器假設用 Linux 預設嘅資料夾。

另見 [AWS 臨時工作階段](temporary-sessions.md)、[按供應商劃分嘅功能](providers.md) 同 [安全限制](security.md)。
