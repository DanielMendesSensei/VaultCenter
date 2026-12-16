---
title: 轮换搭提醒
---

# 本机密钥库里个轮换搭提醒

更新会保留已有个密钥。**呒没任何自动更换是默认开启个。** VaultCenter 显示本机密钥个年龄，让侬为每个引用选一个策略。光是连仔 Parameter Store，并勿等于授权签发或者撤销凭据。

## 跟踪到期时间 {#acompanhar-vencimentos}

1. 勒要管理个密钥上，打开 **本机密钥库 → 密钥 → 轮换与提醒**。核对路径、版本搭已关联个应用。
2. 启用计划，对外部服务签发个凭据用提醒。设一个 1 到 365 天个间隔，提前提醒个天数要比间隔小。侬还好以填当前版本勒服务提供商处个到期日。
3. 核对版本，输入本机密码，批准原生个确认框。策略历史显示最近 50 条事件，带日期、结果搭版本。值个历史是单独个。

下趟提醒按两个日期里先到个算：本机版本个年龄，搭侬填个日期。年龄从本机写入个辰光算起，搿个辰光可能比签发晚。填个到期日到当地时区当天结束为止，版本一变就失效。可能提前过期个凭据，勿要等到最后一天再换。界面也会拿从 83 天起呒没策略个引用标出来，90 天时提醒复查。搿只是年龄个提醒，勿会删除或者修改值。

## 生成内部使用个密钥 {#gerar-um-segredo-de-uso-interno}

只有勒集成个各方侪读同一个引用，而且侬可以协调着拿伊拉一道重启个辰光，才用 **生成新的内部密钥**。路径个最后一段要是 `internal_service_token`、`internal_token`、`internal_shared_secret`、`local_service_token` 或者 `landing_bff_service_token`。搿个名字只是第一道过滤。还要核对用途，搭程序要求个格式。

搿个选项生成 32 个随机字节，用 64 个十六进制字符表示。密钥库认证当前版本，写入候选值，勒同一个事务里读回来核对。碰着错误就取消写入。审核里包括已关联个项目、环境搭变量。版本或者关联一变，就要重新审核。要提前换，勒已经批准个生成策略里用 **立即轮换**。

**重启使用方。** 已经勒跑个进程保留旧个环境。本机核对保护写入，但是测试勿了外部服务。勿能容忍版本之间过渡个集成，勿要自动化。对 JWT、数据加密、webhook、数据库搭第三方密码，用提醒搭签发方个流程。

## OpenAI 服务账号 {#openai-com-conta-de-servico}

搿个集成是可选个，要求勒 OpenAI 个项目里有一个专用个服务账号。要是环境好以勿用长期个管理凭据，优先选 [身份联合](https://developers.openai.com/api/docs/guides/workload-identity-federation)。VaultCenter 0.7.0 用 [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 创建一个新引用。勿采用个人个或者已有个密钥。启用之前，核对组织个权限搭有效期个限制。

例子用虚构个标识符，只授予读取模型个权限。真实个应用要检查需要个范围，每多一项权限就重复写一趟 `--scope`。账号个角色搭密钥侪要允许 `api.model.read`。千万勿要拿管理凭据放勒参数、项目文件或者聊天里。

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. 勒本机终端里核对计划。输入 `ATIVAR` 搭密钥库个密码批准之后，立即授权第一趟签发，搭以后个更换。管理密钥只能填勒隐藏个输入框里。伊勒搿个安装里加密保存，勿勒关联、MCP 搭便携备份里。
2. 客户端要求确认有效期，核对项目、持有者搭状态，并且通过列出模型来测试认证。搿个查询勿做推理。服务商可能勒响应里省掉范围。改访问策略之前，也要勒控制面板里核对权限。
3. 勒应用里关联 `/local/managed/openai/exemplo`。勒真正用得到搿个集成个每个项目搭环境里，测试一条已授权个命令。勒本机启动器里，用一个会收到所有关联个检查。第一轮至少要等一个关联，搭带当前版本个成功记录。
4. 到期个辰光，VaultCenter 签发、验证，并写入另外一个版本。旧个版本处于待撤销状态。完成检查之前，先重启其他进程。**每个项目搭环境里有一条退出码为 0 个命令，并勿能证明所有进程侪已经迁移。** 勒单独撤销 VaultCenter 生成个旧密钥之前，要再核对一趟认证搭关联。
5. 电脑关机、网络出问题、密钥环锁住，或者有使用方还勒待处理，服务商搿面个到期时间仍旧会生效。有效期要选得比间隔长，留够测试个余量。上一次更换还勒待处理个辰光，勿会再签发。

### 中断或者核对一次失败 {#interromper-ou-reconciliar-uma-falha}

要是服务商勿确认一次签发或者删除，自动化就停止搿个操作个重试。勒控制面板里核对服务账号搭名字 `VaultCenter-<alias>-v<N>`。响应勿完整，可能意味着一把密钥已经创建出来哉。撤销凭据之前，先弄清楚用个是阿里个版本。千万勿要闭着眼睛重复签发。

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

停用需要确认搭密码。伊会删脱本机个管理授权，保留已经签发个密钥。停用之后要重新开始，先检查服务商，换一个别名，再迁移关联。勒另外一个安装里恢复备份之后，加密个历史记录仍旧可用，但是勿会导入上一台机器个策略或者授权。

## 计划任务啥辰光运行 {#quando-o-agendador-roda}

桌面应用开着个辰光，计划任务启动时查询策略，之后每 15 分钟一趟。窗口好以是锁住个。会话个密钥环要可用。关脱应用，搿个计划任务就停哉。勒 Linux 浪，可选个用户 timer 每小时检查一趟，桌面关仔也照样跑。更新勿会安装或者启用任何 timer。

命令 `vaultcenter-rotate tick --notify` 处理已经到期个、已授权个操作。**伊可能会做真实个更换。** 输出里只有计数。可选个通知用 `/usr/bin/notify-send`。两种运行方式用同一把锁，防止同时跑两个周期。

要用 RPM 或者 DEB 包里个文件安装可选个 timer，启用之前先核对单元文件个内容。勒便携包里，拿第一行换成解压出来个文件夹。要是 `~/.local/bin` 里已经有同名个可执行文件，替换之前先核对来源。

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

要停 timer，运行 `systemctl --user disable --now vaultcenter-rotate.timer`。还要停用每把密钥个策略，才好让桌面应用停止执行。发布个 timer 默认用 Linux 浪个默认数据文件夹。

另外还可以看 [AWS 临时会话](temporary-sessions.md)、[各服务提供商个能力](providers.md) 搭 [安全限制](security.md)。
