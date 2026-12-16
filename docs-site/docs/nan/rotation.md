---
title: 輪替與通知
---

# 本機金鑰庫的輪替佮通知

更新會保留現有的金鑰。**預設無啟用任何自動更換。** VaultCenter 會顯示本機金鑰的年齡，予你為逐个參照揀政策。單單連接 Parameter Store，並袂予你有核發抑是撤銷憑證的授權。

## 追蹤到期 {#acompanhar-vencimentos}

1. 對你欲的金鑰，開啟 **本機金鑰庫 → 金鑰 → 輪替與通知**。核對路徑、版本佮連結的應用程式。
2. 啟用排程，予外部服務核發的憑證用提醒。設定 1 到 365 天的間隔，閣設定比間隔較短的提前天數。你嘛會當輸入目前版本佇供應商遐的到期日。
3. 核對審核內容，輸入本機密碼，閣核准原生的確認。政策歷程記錄會顯示上近的 50 个事件，有日期、結果佮版本。值的歷程記錄是分開的。

下一个通知，是看本機版本年齡佮所輸入日期兩个內底，上早到的期限。年齡是對本機寫入開始算，可能比核發的時間較晚。輸入的到期日到本地時區彼日結束為止有效，版本若變就失效。若憑證可能較早到期，毋通等到上尾一工才換。畫面嘛會佇 83 日開始，標示無政策的參照，佇 90 日審核。這是年齡的警告，袂刪掉抑是改值。

## 產生內部使用的祕密資料 {#gerar-um-segredo-de-uso-interno}

干焦佇整合所有的所在攏讀仝一个參照，而且你會當協調性重新啟動的時，才用 **產生新的內部金鑰**。路徑上尾一个部分，一定愛是 `internal_service_token`、`internal_token`、`internal_shared_secret`、`local_service_token` 抑是 `landing_bff_service_token`。這个名稱干焦是起初的過濾。請核對用途，佮程式要求的格式。

這个選項會產生 32 个隨機位元組，用 64 个十六進位字元表示。金鑰庫會驗證目前的版本，寫入候選版本，閣佇仝一个交易內底讀取佮核對值。若有錯誤，寫入就取消。審核包含連結的專案、環境佮變數。版本抑是連結若有變，就愛重新審核。欲提早更換，佇已經核准的產生政策用 **立即輪替**。

**請重新啟動使用者。** 現有的程序會保留舊的環境。本機核對保護寫入，毋過袂測試外部服務。避免共無法度容忍版本之間轉換的整合自動化。若是 JWT、資料加密、webhook、資料庫佮第三方的密碼，請用提醒佮核發者的程序。

## 用服務帳戶的 OpenAI {#openai-com-conta-de-servico}

這个整合是選擇性的，愛佇 OpenAI 專案內底有專用的服務帳戶。若你的環境會當免用永久的管理憑證，較好用[身分聯合](https://developers.openai.com/api/docs/guides/workload-identity-federation)。VaultCenter 0.7.0 用 [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 建立新的參照。伊袂採用個人的，抑是已經有的金鑰。啟用進前，請核對組織的權限佮有效期限制。

範例用虛構的識別碼，干焦授予讀取模型的權限。若是真實的應用程式，請檢查需要的範圍，閣對逐項額外的權限重複 `--scope`。帳戶的角色佮金鑰攏愛允許 `api.model.read`。毋通共管理憑證囥佇引數、專案檔案，抑是聊天內底。

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. 佇本機終端機核對計畫。用 `ATIVAR` 佮金鑰庫的密碼核准，會授權馬上的第一擺核發，佮後來的換新。管理金鑰干焦輸入佇隱藏欄位。伊會佇這个安裝加密保存，閣佇連結、MCP 佮可攜式備份外口。
2. 用戶端會要求確認有效期，驗證專案、持有者佮狀態，閣列出模型來測試驗證。這个查詢袂執行推論。供應商的回應可能會省略範圍。改存取政策進前，嘛請佇面板核對權限。
3. 佇應用程式連結 `/local/managed/openai/exemplo`。佇逐个真正會用著這个整合的專案佮環境，測試一个有授權的指令。佇本機啟動器，請用會收著所有連結的核對。第一輪會等至少一个連結，佮用目前版本成功的記錄。
4. 到期的時，VaultCenter 會核發、驗證，閣寫入另外一个版本。前一个猶咧等待處理。完成核對進前，請重新啟動其他的程序。**逐个專案佮環境攏有一个結束碼是零的指令，並袂證明所有的程序攏已經搬完。** 佇干焦撤銷 VaultCenter 產生的前一支金鑰進前，會先閣核對一擺驗證佮連結。
5. 若電腦關機、網路失敗、鑰匙圈鎖起來，抑是有使用者猶咧等待，供應商遐的到期猶是有效。請揀比間隔較長的有效期，留夠額的時間做測試。前一擺更換猶咧等待處理的時，袂閣核發。

### 中斷抑是調解失敗 {#interromper-ou-reconciliar-uma-falha}

若供應商無確認核發抑是刪除，自動化會停止這个操作新的嘗試。請佇面板核對服務帳戶，佮名稱 `VaultCenter-<alias>-v<N>`。回應不完整，可能表示金鑰已經建立。撤回憑證進前，請先確認佗一个版本咧用。永遠毋通盲目重複核發。

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

停用需要確認佮密碼。伊會移除本機的管理授權，保留已經核發的金鑰。若欲佇停用了後重新開始，請檢查供應商，換別个 alias，閣搬連結。佇別个安裝復原備份了後，加密的歷程記錄猶是通用，毋過袂匯入前一部機器的政策抑是授權。

## 排程器啥物時陣執行 {#quando-o-agendador-roda}

桌面版開啟的時，排程器佇啟動的時陣查詢政策，後來逐 15 分鐘查一擺。視窗會當是鎖起來的。工作階段的鑰匙圈愛是會當用的。關掉應用程式，這个排程器就停止。佇 Linux，選擇性的使用者 timer 逐點鐘檢查一擺，桌面版關掉嘛有。更新並袂安裝抑是啟動任何 timer。

`vaultcenter-rotate tick --notify` 指令會處理已經到期、有授權的動作。**伊可能會做真正的更換。** 輸出干焦有數量。選擇性的通知用 `/usr/bin/notify-send`。兩種執行方式用仝一个鎖，避免同時進行的循環。

欲用 RPM 抑是 DEB 安裝包的檔案安裝選擇性的 timer，啟用進前請核對單元的內容。佇可攜式套件，共第一行換做解開的資料夾。若 `~/.local/bin` 已經有仝名的執行檔，替換進前請先核對來源。

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

欲停 timer，請執行 `systemctl --user disable --now vaultcenter-rotate.timer`。嘛請停用逐支金鑰的政策，來中止桌面版的執行。發行的 timer 假設用 Linux 預設的資料夾。

嘛請看[暫時的 AWS 工作階段](temporary-sessions.md)、[各供應商功能](providers.md)佮[安全限制](security.md)。
