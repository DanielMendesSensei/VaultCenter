---
title: Home
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# One key for many projects, without `.env` files scattered across your disk

VaultCenter keeps your development secrets on your computer, encrypted through the system keyring, and hands each value only to the program you authorized. When you need to share with a team, connect AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Install](install.md){ .md-button .md-button--primary }
[:lucide-bot: Install with your AI](ai-setup.md){ .md-button }
[:lucide-circle-play: Get started](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter keys screen: the OpenAI key is at version 2 and feeds two projects, one up to date and the other still on version 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Version 0.7.1 · Linux x86-64 · MIT license</span>

## What you can do {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Local vault**

    ---

    Create keys, import a `.env` file and store every version with XChaCha20-Poly1305. It works offline and needs no account anywhere.

    [Local vault and recovery](local-vault.md)

-   :lucide-folder:{ .lg } **Projects and links**

    ---

    Link the same key to several projects, each with the variable name its program expects, and see which ones still use the old version.

    [Concepts](concepts.md)

-   :lucide-bot:{ .lg } **AI requests**

    ---

    The agent asks through MCP to generate, save, import or link a key. You approve in the app, with your password and a system confirmation. The value never goes through the chat.

    [Agents and MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotation and alerts**

    ---

    Get expiry reminders, generate new internal secrets on a schedule and renew keys for OpenAI service accounts.

    [Rotation and alerts](rotation.md)

-   :lucide-cloud:{ .lg } **Optional AWS**

    ---

    Connect a Parameter Store prefix by profile, account and region, or give a program an AWS session that expires in minutes.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Encrypted backup**

    ---

    Create a copy protected by a recovery phrase and, on Linux, send a fresh copy to your S3 bucket after every change.

    [Automatic backup to S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    The `vaultcenter` CLI uses the same vault as the app: it imports, links, checks versions and runs authorized tasks.

    [VaultCenter in the terminal](cli.md)

-   :lucide-languages:{ .lg } **50 languages**

    ---

    The interface follows the system language and works without a network connection. This documentation is available in the same languages.

    [Languages](languages.md)

</div>

## How it works {#como-funciona}

1. **You store the key once.** The value is encrypted in the local vault. The encryption key lives in the system keyring, outside the database.
2. **Each project points to it.** The editor receives `MODEL_KEY` and the indexer receives `API_KEY`, both read from `/local/shared/model`.
3. **Only the authorized program receives the value.** You check the executable, the folder and the arguments, authorize, and run. On the next run, the program already receives the new version of the key.

!!! tip "Try it without credentials"
    On the app's first screen, choose **Try with sample data**. The demo uses fictitious values, does not call AWS and does not start programs. The walkthrough is in [Quickstart](quickstart.md#experimentar-com-dados-de-exemplo).

## Before using it with real data {#antes-de-usar-com-dados-reais}

The desktop app was tested on Fedora 44 x86-64. Windows and macOS have not been validated yet. An authorized program can read and transmit the variables it receives, so authorize only what you have reviewed. Read the [security model](security.md) before putting production secrets in the vault.
