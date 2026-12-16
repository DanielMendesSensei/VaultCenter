---
title: 轮换与提醒
---

# 本地密钥库中的轮换与提醒

更新会保留现有的密钥。**不会默认启用任何自动更换。** VaultCenter 会显示本地密钥的存续时间，并让你为每个引用选择一项策略。仅仅连接了 Parameter Store，并不意味着授权签发或撤销凭据。

## 跟踪到期 {#acompanhar-vencimentos}

1. 对目标密钥打开 **本地密钥库 → 密钥 → 轮换与提醒**。核对路径、版本和关联的应用。
2. 启用计划，并对外部服务签发的凭据使用提醒。设置 1 到 365 天的间隔，以及小于该间隔的提前期。你还可以填写提供方处当前版本的到期时间。
3. 检查修订，输入本地密码，并批准原生确认窗口。策略历史显示最近的 50 个事件，包括日期、结果和版本。值的历史记录是分开的。

下一次提醒取本地版本的存续时间与所填日期中先到的那个期限。存续时间的计算从本地写入开始，这可能晚于签发时间。所填的到期日在本地时区当天结束时有效，版本变化后即失效。对于可能更早过期的凭据，不要等到最后一天才更换。界面还会从 83 天起标出没有策略的引用，并在 90 天时提示审查。这只是存续时间的提醒，不会删除或修改值。

## 生成内部使用的密钥 {#gerar-um-segredo-de-uso-interno}

只有当集成的各方都读取同一个引用，并且你能协调地重启它们时，才使用 **生成新的内部密钥**。路径的最后一段必须是 `internal_service_token`、`internal_token`、`internal_shared_secret`、`local_service_token` 或 `landing_bff_service_token`。名称只是初步筛选。请核实程序所要求的用途和格式。

该选项生成 32 个随机字节，以 64 个十六进制字符表示。密钥库会认证当前版本，写入候选版本，并在同一个事务内读取并核对该值。出错会取消写入。审核包含关联的项目、环境和变量。版本或关联的变化需要重新审核。要提前更换，请在已批准的生成策略上使用 **立即轮换**。

**请重启使用方。** 现有进程保留旧的环境。本地检查保护的是写入，并不测试外部服务。避免对无法容忍版本过渡的集成进行自动化。对于 JWT、数据加密、webhook、数据库和第三方密码，请使用提醒以及签发方的流程。

## 使用服务账户的 OpenAI {#openai-com-conta-de-servico}

这项集成是可选的，并且需要 OpenAI 项目中的一个专用服务账户。如果你的环境可以不用长期有效的管理凭据，请优先使用[身份联合](https://developers.openai.com/api/docs/guides/workload-identity-federation)。VaultCenter 0.7.0 使用 [Admin API](https://developers.openai.com/api/docs/guides/api-keys) 创建新的引用。它不会接管个人密钥或已有密钥。启用之前，请核对组织的权限和有效期限制。

示例使用虚构的标识符，并且只授予读取模型的权限。对于真实的应用，请检查所需的范围，并为每个额外的权限重复使用 `--scope`。账户的角色和密钥都必须允许 `api.model.read`。切勿把管理凭据放进参数、项目文件或聊天中。

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. 在本地终端中检查计划。输入 `ATIVAR` 并使用密钥库的密码来批准，即可授权立即进行第一次签发以及之后的更换。只在隐藏字段中输入管理密钥。它会加密保存在这个安装中，不在关联、MCP 和便携备份之内。
2. 客户端要求确认有效期，核对项目、持有者和状态，并通过列出模型来测试认证。这项查询不执行推理。提供方的响应可能省略范围。更改访问策略之前，请同时在控制面板中检查权限。
3. 在应用中关联 `/local/managed/openai/exemplo`。在每个真正用到这项集成的项目和环境中，测试一条已授权的命令。在本地启动器中，请使用能接收所有关联的检查。第一个周期至少要等待一个关联，以及使用当前版本的成功记录。
4. 到期时，VaultCenter 会签发、验证并写入另一个版本。之前的版本保持待定。在完成检查之前，请重启其余的进程。**每个项目和环境中一条退出码为零的命令，并不能证明所有进程都已迁移。** 只有重新核对认证和关联之后，才会撤销前一个由 VaultCenter 生成的密钥，而且只撤销这一个。
5. 如果电脑关机、网络故障、密钥环被锁定，或某个使用方仍处于待定状态，提供方处的到期时间依然有效。请选择大于间隔的有效期，并留出足够的测试余量。在上一次更换仍处于待定状态时，不会再次签发。

### 中断或核对故障 {#interromper-ou-reconciliar-uma-falha}

如果提供方没有确认签发或删除，自动化会停止对该操作的新尝试。请在控制面板中检查服务账户以及名称 `VaultCenter-<alias>-v<N>`。不完整的响应可能意味着已经创建了一个密钥。撤销凭据之前，先弄清正在使用哪个版本。切勿盲目重复签发。

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

停用需要确认和密码。它会移除本地的管理授权，并保留已经签发的密钥。停用之后若要重新开始，请检查提供方，使用另一个别名，并迁移关联。在另一个安装中恢复备份之后，加密的历史记录仍然可用，而不会导入上一台机器的策略或授权。

## 调度器何时运行 {#quando-o-agendador-roda}

桌面版打开时，调度器在启动时查询策略，之后每 15 分钟查询一次。窗口可以处于锁定状态。会话的密钥环必须可用。关闭应用会中断这个调度器。在 Linux 上，可选的用户定时器每小时检查一次，桌面版关闭时也一样。更新不会安装或启用任何定时器。

命令 `vaultcenter-rotate tick --notify` 会处理已到期的已授权操作。**它可能进行真实的更换。** 输出只包含计数。可选的通知使用 `/usr/bin/notify-send`。两种运行方式使用同一个锁，以避免同时执行周期。

要用 RPM 或 DEB 包中的文件安装可选的定时器，请在启用之前检查这些单元的内容。对于便携包，请把第一行换成解压后的文件夹。如果 `~/.local/bin` 中已有同名的可执行文件，请在替换之前核实其来源。

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

要停止定时器，请执行 `systemctl --user disable --now vaultcenter-rotate.timer`。还要停用每个密钥的策略，才能中断桌面版的执行。发行的定时器假定使用 Linux 上默认的数据文件夹。

另请参阅[临时 AWS 会话](temporary-sessions.md)、[各提供方能力](providers.md)和[安全限制](security.md)。
