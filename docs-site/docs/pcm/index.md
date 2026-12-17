---
title: Start
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# One key for many projects, no `.env` file wey scatter for di disk

VaultCenter dey keep your development secrets for your computer, di system keyring dey encrypt dem, and e dey give each value only to di program wey you approve. If you wan share am with team, connect AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Install am](install.md){ .md-button .md-button--primary }
[:lucide-bot: Install am with your AI](ai-setup.md){ .md-button }
[:lucide-circle-play: How to start](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![VaultCenter keys screen: di OpenAI key dey version 2 and e dey feed two projects, one don update and di other one still dey version 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Version 0.7.3 · Linux x86-64 · MIT licence</span>

## Wetin you fit do {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Local vault**

    ---

    Make keys, import `.env` file and keep each version with XChaCha20-Poly1305. E dey work without internet and e no need account for anywhere.

    [Local vault and how to recover am](local-vault.md)

-   :lucide-folder:{ .lg } **Projects and links**

    ---

    Link di same key to many projects, each one with di variable name wey di program expect, and see which one still dey use di old version.

    [Concepts](concepts.md)

-   :lucide-bot:{ .lg } **Requests from AI**

    ---

    Di agent fit ask through MCP make e generate, save, import or link key. You go approve am for di app, with password and system confirmation. Di value no dey ever pass through di chat.

    [Agents and MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Key changes and alerts**

    ---

    Get reminders wen key go expire, create new internal secrets from time to time and renew keys of OpenAI service accounts.

    [Key changes and alerts](rotation.md)

-   :lucide-cloud:{ .lg } **AWS if you want**

    ---

    Connect one Parameter Store prefix by profile, account and region, or give program AWS session wey go expire after few minutes.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Encrypted backup**

    ---

    Make copy wey recovery phrase dey protect and, for Linux, send new copy to your S3 bucket any time something change.

    [Automatic backup to S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    Di `vaultcenter` CLI dey use di same vault as di app: e dey import, link, check versions and run tasks wey you approve.

    [VaultCenter for terminal](cli.md)

-   :lucide-languages:{ .lg } **50 languages**

    ---

    Di interface dey follow di language of your system and e dey work without internet. Dis documentation dey follow di same languages.

    [Languages](languages.md)

</div>

## How e dey work {#como-funciona}

1. **You go keep di key once.** Di value dey encrypted inside di local vault. Di encryption key dey inside di system keyring, outside di database.
2. **Each project go point to am.** Di editor go receive `MODEL_KEY` and di indexer go receive `API_KEY`, both of dem na from `/local/shared/model` dem read am.
3. **Na only di program wey you approve go receive di value.** You go check di executable file, di folder and di arguments, approve am and run am. Next time wey di program run, e go already receive di new version of di key.

!!! tip "No credentials to try am"
    For di first screen of di app, choose **Try am with sample data**. Di demo dey use sample values, e no dey call AWS and e no dey start programs. Di step-by-step dey for [How to start](quickstart.md#experimentar-com-dados-de-exemplo).

## Before you use am with real data {#antes-de-usar-com-dados-reais}

We test di desktop app for Fedora 44 x86-64. We never test Windows and macOS yet. Program wey you approve fit read and send di variables wey e receive, so approve only wetin you don check. Read di [security model](security.md) before you put production secrets inside di vault.
