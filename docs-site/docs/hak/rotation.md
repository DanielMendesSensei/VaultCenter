---
title: 輪替摎通知
---

# 本機金鑰庫个輪替摎通知

更新會保留現有个金鑰。**預設無啟用任何自動更換。** VaultCenter 會顯示本機金鑰个年齡，並讓你替每個參照選擇政策。淨係連線 Parameter Store，並毋代表授權核發或者撤銷憑證。

## 追蹤到期日 {#acompanhar-vencimentos}

1. 在想愛个金鑰打開 **本機金鑰庫 → 金鑰 → 輪替與通知**。核對路徑、版本摎已連結个應用程式。
2. 啟用排程，對外部服務核發个憑證用提醒。設定 1 至 365 日个間隔，提前提醒个日數愛小過間隔。你也做得輸入現行版本在服務供應商端个到期日。
3. 核對審核內容，輸入本機密碼，再核准原生確認視窗。政策歷程記錄顯示最近 50 筆事件，包含日期、結果摎版本。值个歷程記錄係另外分開个。

下一擺通知，會看本機版本个年齡摎你輸入个日期，以先到个期限為準。年齡係從本機寫入開始計算，毋過本機寫入可能比核發慢。輸入个到期日，到當地時區當日結束為止，而且版本一變更就失效。有可能較早過期个憑證，毋好等到最後一日正更換。畫面也會從 83 日開始，標示無政策个參照，並在 90 日審核。這係年齡提醒，毋會刪除或者更改值。

## 產生內部使用个機密值 {#gerar-um-segredo-de-uso-interno}

淨有整合个所有一方，都係讀取同一個參照，而且你做得協調一致來重新啟動它們，正用 **產生新的內部金鑰**。路徑个最後一段愛係 `internal_service_token`、`internal_token`、`internal_shared_secret`、`local_service_token` 或者 `landing_bff_service_token`。名稱淨係初步篩選條件。請核對程式愛个用途摎格式。

這個選項會產生 32 位元組个隨機資料，用 64 個十六進位字元表示。金鑰庫驗證現行版本，寫入候選版本，並在同一個交易內底讀取摎核對值。有錯誤就取消寫入。審核內容包含已連結个專案、環境摎變數。版本或者連結有變動，就愛重新審核。愛提前更換，請在已經核准个產生政策用 **立即輪替**。

**請重新啟動使用者。** 現有个處理程序會保留舊个環境。本機核對保護寫入，但毋會測試外部服務。毋好將無法度容忍版本過渡个整合自動化。對於 JWT、資料加密、webhook、資料庫摎第三方密碼，請用提醒，並依照核發者个程序。

## 使用服務帳戶个 OpenAI {#openai-com-conta-de-servico}

這個整合係選用个，愛在 OpenAI 專案內有專用个服務帳戶。係講你个環境做得毋使長期有效个管理憑證，請優先用[身分聯合](https://developers.openai.com/api/docs/guides/workload-identity-federation)。VaultCenter 0.7.0 使用 [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 建立新个參照。毋採用個人或者已經存在个金鑰。啟用之前，請核對組織个權限摎有效期上限。

範例使用虛構个識別碼，淨授予讀取模型个權限。對於真實个應用程式，請檢查所需个範圍，每增加一項權限，就重複一擺 `--scope`。帳戶个角色摎金鑰愛允許 `api.model.read`。毋好將管理憑證放在引數、專案檔案或者聊天內底。

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. 在本機終端機核對計畫。輸入 `ATIVAR` 摎金鑰庫密碼核准後，立刻授權第一擺核發，摎往後个更換。管理金鑰淨在隱藏欄位輸入。佢會在這個安裝內加密儲存，毋在連結、MCP 摎可攜備份內底。
2. 用戶端會要求確認有效期，檢查專案、持有者摎狀態，並透過列出模型來測試驗證。這個查詢毋會執行推論。服務供應商个回應可能會省略範圍。更改存取政策之前，也請在管理介面檢查權限。
3. 在應用程式內底連結 `/local/managed/openai/exemplo`。在真正會用到這個整合个每個專案摎環境，測試一個已授權个指令。在本機啟動器內底，用一個會收到所有連結个檢查。第一個週期會等到至少有一個連結，摎使用現行版本个成功紀錄。
4. 到期个時節，VaultCenter 核發、驗證，並寫入另外一個版本。舊个版本維持待處理。完成檢查之前，請先重新啟動其他處理程序。**每個專案摎環境有一個結束碼係零个指令，並無法度證明所有處理程序都已經遷移。** 撤銷 VaultCenter 產生个舊金鑰之前，會先再做一擺驗證摎連結个核對。
5. 就算電腦關機、網路失敗、鑰匙圈鎖定，或者有使用者還係待處理，服務供應商端个到期日還係有效。請選比間隔較長个有效期，留夠測試个餘裕。前一擺更換還係待處理个時節，毋會再核發。

### 中斷或者排解失敗 {#interromper-ou-reconciliar-uma-falha}

係講服務供應商毋確認核發或者刪除，自動化會停止該操作个新嘗試。請在管理介面核對服務帳戶，摎名稱 `VaultCenter-<alias>-v<N>`。回應毋完整，可能表示金鑰已經建立。撤回憑證之前，先確認正在用个係哪個版本。絕對毋好盲目重複核發。

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

停用愛確認摎密碼。佢會移除本機个管理授權，並保留已經核發个金鑰。停用後愛重新開始，請檢查服務供應商、用另外一個 alias，並遷移連結。在另外一個安裝復原備份之後，加密个歷程記錄還係做得用，毋會匯入前一部機器个政策或者授權。

## 排程器幾時執行 {#quando-o-agendador-roda}

桌面版開啟个時節，排程器會在啟動時查詢政策，之後每 15 分鐘查詢一擺。視窗做得鎖定。工作階段个鑰匙圈愛可用。關閉應用程式，這個排程器就會停止。在 Linux 頂背，選用个使用者計時器每小時檢查一擺，桌面版關閉也做得。更新毋會安裝或者啟用任何計時器。

指令 `vaultcenter-rotate tick --notify` 會處理已經到期、而且已授權个操作。**佢可能會真正更換金鑰。** 輸出淨包含數量。選用个通知使用 `/usr/bin/notify-send`。兩種執行方式使用同一個鎖，防止週期同時進行。

愛用 RPM 或者 DEB 套件个檔案安裝選用計時器，啟用之前請先檢查單元个內容。在可攜套件內底，請將第一行換成解壓縮出來个資料夾。係講 `~/.local/bin` 已經有同名个執行檔，替換之前請先核對來源。

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

愛停止計時器，請執行 `systemctl --user disable --now vaultcenter-rotate.timer`。也請停用每支金鑰个政策，來停止桌面版執行。隨附个計時器假設用 Linux 个預設資料夾。

也請看[AWS 臨時工作階段](temporary-sessions.md)、[各服務供應商个功能](providers.md)，摎[安全限制](security.md)。
