# Troubleshooting

Common problems, wetin dem mean and wetin to do. If your case no dey here, open one [issue for GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) with sample data. For security failures, use di [private channel](security.md#comunicar-problemas).

## Keyring no dey available {#chaveiro-indisponivel}

Di local vault dey keep di encryption key inside di system keyring. For Linux, dis need graphical session with Secret Service, like GNOME Keyring.

1. Check say you enter through di graphical session, no be only through SSH.
2. Unlock di keyring and try again.
3. If di entry of di keyring don disappear, no delete di catalogue and no reinstall di app: dat one no dey recover di key. Keep di old folder safe and restore backup for separate installation, as di [local vault guide](local-vault.md#recuperar-em-outro-computador) show.

## Di app no open: glibc version {#o-app-nao-abre-versao-da-glibc}

Di builds wey dem publish need glibc 2.39 or newer. Older distributions dey show error with `GLIBC_2.39 not found`. Update di distribution or [build am from di source code](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Di RPM and DEB packages dey put di CLI for `/usr/lib/vaultcenter/bin`, outside `PATH`. Create link inside `~/.local/bin`, as di [installation](install.md#instalar) show.

## Di agent no see di VaultCenter tools {#o-agente-nao-ve-as-ferramentas}

With di private map of projects, di MCP server dey offer tools only wen di process start inside folder wey you register. Outside di map, e dey remain without tools, on purpose.

- Check say di client open di session inside di project folder.
- Check say di folder dey inside `~/.config/vaultcenter/projects.json`.
- After you change links, restart di MCP session. Di old session still dey use di earlier revision.

Di details dey for [Agents and MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Di request from AI don disappear {#o-pedido-da-ia-sumiu}

Pending requests dey expire after 15 minutes. Ask di agent again and open **Requests from AI** inside di matching vault. If di review card no show inside di chat, use **Local vault → Requests from AI → Check group**.

## Di card show without buttons {#o-cartao-aparece-sem-botoes}

For versions 0.6.0 and 0.7.0, di MCP App card dey stuck for "Review in VaultCenter", without **Review on dis computer**. Di client dey block di script of di card because im hash for di security policy (CSP) of di card don old for dis versions. Version 0.7.1 fix di defect: update VaultCenter and restart di AI client. Until you update, di request still dey valid: open **Local vault → Requests from AI** for di app and approve am from there.

## Di project picker no show {#o-seletor-de-projeto-nao-aparece}

Di `--choose-project` mode, wey dem dey use for clients without fixed folder like Claude Desktop, dey open di picker through Zenity. Install Zenity and check say di client dey run inside your graphical session.

## `doctor` finish with code 2 {#doctor-termina-com-codigo-2}

Di diagnostic dey use three exit codes:

| Code | Meaning |
| --- | --- |
| `0` | Everything dey up to date. |
| `2` | Some name no dey or some program run with old version. Restart di program or check di links. |
| `1` | Di query fail, for example because AWS session don expire. |

## Dem refuse di run {#a-execucao-foi-recusada}

Approval dey cancel wen di folder, one link or di executable file change. Di core dey compare di SHA-256 of di executable file for each run, so if you update di program, e go need new approval too. Check di command and approve again.

Outside interactive terminal, di run dey happen for restricted mode: without input and without output, with limit of five minutes.

## Di AWS session don expire {#a-sessao-aws-expirou}

Renew di login of di profile with `aws sso login --profile <perfil>` or `aws login --profile <perfil>` and try again. Profiles wey depend on `credential_process` no dey supported, and regions of China no dey supported too. See [AWS Parameter Store](aws.md#perfis).

## Di import refuse one value {#a-importacao-recusou-um-valor}

Di import no dey replace different value wey you don already keep for di destination. Choose another path or check which of di two na di correct one before you save new version. If network failure stop many creations for AWS, check `list` and `audit` before you repeat am.

## One translation look wrong {#uma-traducao-parece-errada}

AI make di translations of di app and of dis documentation and native speakers never review dem. For di dialogs of di app, di **English** button dey show di reference text. Before you approve anything, check di folder, di environment, di action and di destination. Corrections dey welcome; see [Languages](languages.md#como-contribuir).
