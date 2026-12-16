# Troubleshooting

Common problems, what they mean and what to do. If your case is not listed here, open an [issue on GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) with fictitious data. For security flaws, use the [private channel](security.md#comunicar-problemas).

## Keyring unavailable {#chaveiro-indisponivel}

The local vault stores the encryption key in the system keyring. On Linux, this requires a graphical session with Secret Service, such as GNOME Keyring.

1. Make sure you signed in through the graphical session, not just over SSH.
2. Unlock the keyring and try again.
3. If the keyring entry has disappeared, do not delete the catalog or reinstall the app: that does not recover the key. Keep the old folder and restore a backup in a separate installation, as shown in the [local vault guide](local-vault.md#recuperar-em-outro-computador).

## The app does not open: glibc version {#o-app-nao-abre-versao-da-glibc}

The published builds require glibc 2.39 or newer. Older distributions show an error containing `GLIBC_2.39 not found`. Upgrade the distribution or [build from source](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

The RPM and DEB packages put the CLI in `/usr/lib/vaultcenter/bin`, outside the `PATH`. Create a symlink in `~/.local/bin`, as shown in [Installation](install.md#instalar).

## The agent does not see the VaultCenter tools {#o-agente-nao-ve-as-ferramentas}

With the private project map, the MCP server only offers tools when the process starts inside a registered folder. Outside the map it has no tools, by design.

- Check that the client opened the session in the project folder.
- Check that the folder is listed in `~/.config/vaultcenter/projects.json`.
- After changing links, restart the MCP session. The old session keeps the previous revision.

The details are in [Agents and MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## The AI request disappeared {#o-pedido-da-ia-sumiu}

Pending requests expire in 15 minutes. Ask the agent again and open **AI requests** in the corresponding vault. If the review card does not appear in the chat, use **Local vault → AI requests → Review batch**.

## The card appears without buttons {#o-cartao-aparece-sem-botoes}

In versions 0.6.0 and 0.7.0, the MCP App card stays stuck on "Review in VaultCenter", without **Review on this computer**. The client blocks the card's script because the script hash in the card's Content Security Policy (CSP) was out of date in those versions. Version 0.7.1 fixes it: update VaultCenter and restart the AI client. Until you update, the request is still valid: open **Local vault → AI requests** in the app and approve it there.

## The project picker does not appear {#o-seletor-de-projeto-nao-aparece}

The `--choose-project` mode, used in clients without a fixed folder such as Claude Desktop, opens the picker through Zenity. Install Zenity and check that the client runs in your graphical session.

## `doctor` exits with code 2 {#doctor-termina-com-codigo-2}

The diagnostics use three exit codes:

| Code | Meaning |
| --- | --- |
| `0` | Everything is up to date. |
| `2` | A name is missing or a program ran with an old version. Restart the program or check the links. |
| `1` | The lookup failed, for example because the AWS session expired. |

## The run was refused {#a-execucao-foi-recusada}

An authorization is dropped when the folder, a link or the executable changes. The core compares the executable's SHA-256 on every run, so updating the program also requires a new approval. Review the command and authorize it again.

Outside an interactive terminal, the program runs in restricted mode: no input and no output, with a five-minute limit.

## The AWS session expired {#a-sessao-aws-expirou}

Renew the profile sign-in with `aws sso login --profile <perfil>` or `aws login --profile <perfil>` and try again. Profiles that rely on `credential_process` are not supported, and neither are China regions. See [AWS Parameter Store](aws.md#perfis).

## The import refused a value {#a-importacao-recusou-um-valor}

Import does not replace a different value already stored at the destination. Choose another path, or check which of the two values is correct before writing a new version. If a network failure interrupts several creates in AWS, check `list` and `audit` before repeating.

## A translation looks wrong {#uma-traducao-parece-errada}

The translations of the app and of this documentation were made with AI and have not yet been reviewed by native speakers. In the app's dialogs, the **English** button shows the reference text. Before approving anything, check the folder, the environment, the action and the destination. Corrections are welcome; see [Languages](languages.md#como-contribuir).
