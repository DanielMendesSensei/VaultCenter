---
title: 轮换与提醒
---

# 本地密钥库里个轮换跟提醒

更新之后，已有个密钥照旧保留。**没得哪个自动轮换是默认开着个。** VaultCenter 显示本地密钥个年龄，让你给每个引用选一个策略。光是连上 Parameter Store，不等于授权去签发或者撤销凭据。

## 跟踪到期 {#acompanhar-vencimentos}

1. 在想要个那个密钥上，打开 **本地密钥库 → 密钥 → 轮换与提醒**。核对路径、版本跟关联个应用。
2. 启用计划，对外部服务签发个凭据就用提醒。设一个 1 到 365 天个间隔，提前量要比间隔小。你也可以填当前版本在服务商那边个到期时间。
3. 核对修订，输本地密码，批准原生确认。策略个历史记录显示最近 50 个事件，带日期、结果跟版本。值个历史记录是另外存个。

下一次提醒，取本地版本个年龄跟你填个日期里先到个那个期限。年龄从本地写入算起，那可能比签发晚。你填个到期时间，到本地时区当天结束为止，版本一变就不再有效。莫等到最后一天才去换可能更早过期个凭据。界面还会从 83 天起标出没得策略个引用，90 天时提示审查。这只是个年龄提醒，不会删除或者改值。

## 生成内部用个机密 {#gerar-um-segredo-de-uso-interno}

只有集成个各方读个都是同一个引用，而且你能协调着重启它们个时候，才用 **生成新的内部密钥**。路径个最后一段必须是 `internal_service_token`、`internal_token`、`internal_shared_secret`、`local_service_token` 或者 `landing_bff_service_token`。名字只是一道初筛。核对程序要个用途跟格式。

这个选项生成 32 个随机字节，表示成 64 个十六进制字符。密钥库认证当前版本，写入候选个版本，并在同一个事务里读出来核对值。出错就取消写入。审核里包含关联个项目、环境跟变量。版本或者关联一变，就要重新审核。想提前换，在已经批准个生成策略上用 **立即轮换**。

**要重启使用方。** 已有个进程保留旧环境。本地核对保护个是写入，不测试外部服务。莫自动化经不起版本过渡个集成。对于 JWT、数据加密、webhook、数据库跟第三方个密码，用提醒，照签发方个流程做。

## 用服务账号个 OpenAI {#openai-com-conta-de-servico}

这个集成是可选个，要在 OpenAI 项目里有一个专用个服务账号。要是你个环境能不要常驻个管理凭据，优先用[身份联合](https://developers.openai.com/api/docs/guides/workload-identity-federation)。VaultCenter 0.7.0 用 [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 新建一个新引用。它不接管个人个或者已有个密钥。启用之前，核对组织个权限跟有效期个限制。

例子用个是虚构个标识符，只给读模型个权限。真实个应用，要审查需要个范围，每多一项权限就重复写一次 `--scope`。账号个角色跟密钥都必须允许 `api.model.read`。莫把管理凭据放进参数、项目文件或者聊天里。

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. 在本地终端里核对计划。用 `ATIVAR` 加密钥库个密码批准，就授权马上第一次签发，也授权以后个轮换。管理密钥只在隐藏字段里输。它加密存得这份安装里，在关联、MCP 跟便携备份之外。
2. 客户端要求确认有效期，核对项目、持有人跟状态，并通过列出模型来测试认证。这个查询不跑推理。服务商可能在响应里省掉范围。改访问策略之前，也要到面板里审查权限。
3. 在应用里关联 `/local/managed/openai/exemplo`。在每个真正用得到这个集成个项目跟环境里，测试一条已授权个命令。在本地启动器里，用一个接收所有关联个校验。第一个周期至少等到有一个关联，还有带当前版本个成功记录。
4. 到期个时候，VaultCenter 签发、验证，再写入另一个版本。前一个版本处于待处理。结束核对之前，先重启别个进程。**每个项目跟环境里有一条退出码为零个命令，证明不了所有进程都迁完哒。** 在专门撤销 VaultCenter 生成个前一个密钥之前，要再做一次认证跟关联个核对。
5. 要是电脑关着、网络出故障、密钥环锁着或者有使用方还没迁，服务商那边个到期时间照样生效。选一个比间隔长个有效期，给测试留足余量。上一次轮换还在待处理，就不会再签发。

### 中断或者对账一次故障 {#interromper-ou-reconciliar-uma-falha}

要是服务商没得确认一次签发或者删除，自动化就停止对这个操作个新重试。到面板里核对服务账号，还有名称 `VaultCenter-<alias>-v<N>`。响应不完整，也可能是密钥已经建好哒。撤掉凭据之前，先弄清哪个版本在用。绝对莫盲目重复签发。

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

停用要确认跟密码。它移除本地个管理授权，保留已经签发个密钥。停用之后要重新开始，先审查服务商，用另一个别名，再迁关联。在另一份安装里恢复备份之后，加密个历史记录还在，但不会导入前一台机器个策略跟授权。

## 调度器么子时候跑 {#quando-o-agendador-roda}

桌面应用开着个时候，调度器启动时查一次策略，之后每 15 分钟查一次。窗口可以是锁个。会话个密钥环必须可用。关掉应用，这个调度器就停。在 Linux 上，可选个用户定时器每小时检查一次，桌面关着也行。更新不会安装或者打开哪个定时器。

命令 `vaultcenter-rotate tick --notify` 处理已经授权、而且到期个动作。**它可能真个做轮换。** 输出里只有计数。可选个通知用 `/usr/bin/notify-send`。两种运行方式用同一把锁，避免周期同时跑。

要用 RPM 或者 DEB 包里个文件安装这个可选定时器，启用之前，先核对单元个内容。在便携包里，把第一行换成解压出来个文件夹。要是 `~/.local/bin` 里已经有同名个可执行文件，替换之前先核对来源。

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

要停定时器，运行 `systemctl --user disable --now vaultcenter-rotate.timer`。也要把每个密钥个策略停用，才能让桌面应用不再执行。发布出来个定时器默认你用个是 Linux 上个标准数据文件夹。

另见 [AWS 临时会话](temporary-sessions.md)、[各服务商个能力](providers.md)跟[安全限制](security.md)。
