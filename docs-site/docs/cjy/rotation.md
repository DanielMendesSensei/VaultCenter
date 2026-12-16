---
title: 轮换与提醒
---

# 本机密钥库嘞轮换与提醒

更新以后，现有嘞密钥还留着。**没有哪种自动更换是默认开着嘞。**VaultCenter 显示本机密钥嘞年龄，让你给每个引用选一个策略。光连上 Parameter Store，并不等于授权你去签发或者撤销凭据。

## 盯着到期时间 {#acompanhar-vencimentos}

1. 在你要嘞那把密钥上，打开 **本机密钥库 → 密钥 → 轮换与提醒**。核对路径、版本和关联嘞应用。
2. 启用计划，对外部服务签发嘞凭据用提醒。设一个 1 到 365 天嘞间隔，提前量要比间隔小。你也可以填当前版本在服务提供商那头嘞到期日。
3. 核对修订，输入本机密码，再批准原生确认窗口。策略嘞历史显示最近 50 条事件，有日期、结果和版本。值嘞历史是另外嘞。

下一回提醒，看嘞是本机版本嘞年龄和你填嘞日期，哪个先到。年龄是从本地写入算起嘞，那个时间可能比签发晚。你填嘞到期日管到当地时区嘞当天结束，版本一变就不再有效。凭据可能提前过期，别等到最后一天才换。界面还会把没有策略嘞引用，从 83 天起标出来，90 天时要复查。这只是个按年龄嘞提醒，不会删值，也不会改值。

## 生成内部使用嘞机密 {#gerar-um-segredo-de-uso-interno}

只有集成嘞各方都读同一个引用，而且你能协调着把它们都重启嘞时候，才用 **生成新的内部密钥**。路径嘞最后一段必须是 `internal_service_token`、`internal_token`、`internal_shared_secret`、`local_service_token` 或者 `landing_bff_service_token`。这个名字只是个初步嘞过滤。要核对程序要嘞用途和格式。

这个选项生成 32 个随机字节，用 64 个十六进制字符表示。密钥库认证当前版本，写入候选版本，在同一个事务里读出来核对值。出错就取消写入。审核里有关联嘞项目、环境和变量。版本或者关联一变，就得重新审核。想提前换，在已经批准嘞生成策略上用 **立即轮换**。

**重启使用方。**现有嘞进程还留着旧环境。本地核对保护嘞是写入，测不了外部服务。扛不住版本之间过渡嘞集成，别做自动化。JWT、数据加密、webhook、数据库和第三方嘞密码，用提醒，再照签发方嘞流程办。

## OpenAI 服务账号 {#openai-com-conta-de-servico}

这个集成是可选嘞，要在 OpenAI 嘞一个项目里有专门嘞服务账号。你嘞环境能不用长期嘞管理凭据嘞话，优先用[身份联合](https://developers.openai.com/api/docs/guides/workload-identity-federation)。VaultCenter 0.7.0 用 [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 创建一个新引用。不接管个人嘞或者已经有嘞密钥。启用之前，先核对组织嘞权限和有效期上限。

例子用嘞是虚构嘞标识，只给模型嘞读取权限。真实应用要审查需要嘞范围，每多一个权限就重复写一回 `--scope`。账号嘞角色和密钥都得允许 `api.model.read`。千万别把管理凭据放进参数、项目文件或者聊天里。

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. 在本地终端里核对方案。输入 `ATIVAR` 和密钥库密码批准，就授权马上做第一回签发，也授权以后嘞更换。管理密钥只填在隐藏输入框里。它在这套安装里加密存着，不在关联、MCP 和便携备份里头。
2. 客户端要求确认有效期，核对项目、持有人和状态，再用列出模型来测认证。这个查询不做推理。服务提供商可能在响应里省掉范围。改访问策略之前，也到面板里看一下权限。
3. 在应用里关联 `/local/managed/openai/exemplo`。在每个真正会用到这个集成嘞项目和环境里，试一个已授权嘞命令。在本地启动器里，用一个能收到所有关联嘞核对。第一轮至少要等一个关联，和带当前版本嘞成功记录。
4. 到期嘞时候，VaultCenter 签发、验证并写入另一个版本。旧嘞先挂着。完成核对之前，把别嘞进程都重启。**每个项目和环境里有一个退出码是零嘞命令，不能证明所有进程都迁过来咧。**撤销 VaultCenter 生成嘞上一把密钥之前，先再做一回认证和关联嘞核对，而且只撤销这一把。
5. 电脑关机、网络故障、密钥环锁住或者有使用方没迁完，服务提供商那头嘞到期时间照样生效。选一个比间隔长嘞有效期，留够测试嘞余量。上一回更换还挂着嘞时候，不会再签发。

### 中断，或者处理失败 {#interromper-ou-reconciliar-uma-falha}

服务提供商要是没确认一回签发或者删除，自动化就停掉这个操作嘞新尝试。到面板里看服务账号，还有名字 `VaultCenter-<alias>-v<N>`。回应不完整，可能说明有一把密钥已经建出来咧。撤掉凭据之前，先弄清楚现在用嘞是哪个版本。千万别闭着眼睛重复签发。

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

停用要确认并输入密码。它会删掉本地嘞管理授权，已经签发嘞密钥保留。停用以后要重新开始，先看服务提供商那头，换一个别名，再迁移关联。把备份恢复到另一套安装以后，加密嘞历史还在，不会把原来那台机器嘞策略和授权带过来。

## 调度器啥时候跑 {#quando-o-agendador-roda}

桌面应用开着嘞时候，调度器启动时查一回策略，以后每 15 分钟查一回。窗口可以是锁住嘞。会话嘞密钥环得能用。关掉应用，这个调度器就停咧。在 Linux 上，可选嘞用户级定时器每小时查一回，桌面关着也行。更新不会安装或者打开任何定时器。

命令 `vaultcenter-rotate tick --notify` 处理已经授权、而且已到期嘞操作。**它可能做真正嘞更换。**输出只有计数。可选嘞通知用 `/usr/bin/notify-send`。两种运行方式用同一把锁，免得同时跑出两轮。

要用 RPM 或者 DEB 包里嘞文件装这个可选嘞定时器，启用之前先看单元文件嘞内容。用便携包嘞话，把第一行换成解压出来嘞文件夹。要是 `~/.local/bin` 里已经有同名嘞可执行文件，替换之前先核对来源。

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

要停定时器，执行 `systemctl --user disable --now vaultcenter-rotate.timer`。想让桌面应用也不再执行，把每把密钥嘞策略也停掉。发行嘞定时器假定用嘞是 Linux 上默认嘞数据文件夹。

另见[临时 AWS 会话](temporary-sessions.md)、[各服务提供商嘞能力](providers.md)和[安全限制](security.md)。
