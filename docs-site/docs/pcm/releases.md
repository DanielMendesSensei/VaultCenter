# Versions

VaultCenter dey follow semantic versioning. Di packages of each version wey dem publish dey for di [releases page for GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), with di `SHA256SUMS` file. Versions 0.7.3 and 0.7.2 come out on 17/12/2026 and version 0.7.1 on 16/12/2026; di other versions below come out on 15/12/2026.

## 0.7.3 {#0-7-3}

Review of di app messages.

- We don review di interface messages for 20 languages. Some words get wrong meaning, some sentences dey talk di opposite of di original, and some parts dem write for di standard language wey dey near am instead of di local variety.
- Di pages of dis documentation now match di new labels for 16 languages.

Native speakers never review di translations.

## 0.7.2 {#0-7-2}

Languages for di app and for di MCP App.

- Di MCP App card now dey show for di 50 languages of di app. E dey follow di language of di AI client and e dey write from right to left for di languages wey need am.
- We don correct di interface labels for 46 languages. Some words come from machine translation with wrong meaning, and di same idea get two or three names.
- Di example for di Project field, di `aws login` command, di `desktop.phc` file and di version number no dey translate again.

Native speakers never review di translations. Di card dey come inside `vaultcenter`. After you update, restart di AI client make di MCP process load di new version.

## 0.7.1 {#0-7-1}

Fix for di MCP App.

- Di review card dey work again for Claude and for Codex. For versions 0.6.0 and 0.7.0, di client dey block di script of di card because im hash for di security policy (CSP) don old.
- Di card now dey called MCP App and e dey follow di design system of di app.
- One new test dey compare di hash of di script with di CSP and with di version wey dem publish, so di defect no go come back.

Di card dey come inside `vaultcenter`. After you update, restart di AI client make di MCP process load di new version.

## 0.7.0 {#0-7-0}

Key change and temporary credentials.

- Expiry alerts and history for each key inside **Local vault → Keys → Key changes and alerts**.
- Periodic creation of compatible internal secrets, with policy wey you approve for each key.
- Optional key change for new keys of OpenAI service accounts.
- `vaultcenter-session`: AWS STS sessions of 15 to 60 minutes for program wey you approve for terminal.
- Matrix of [capabilities by provider](providers.md).

Di approvals for key change and for sessions need local confirmation, outside MCP. Keys wey you import still get only reminders.

## 0.6.0 {#0-6-0}

Automatic backup to S3.

- Optional service for Linux wey dey send new encrypted copy any time di vault change.
- Di installer of di service now dey come inside di RPM, di DEB and di complete package.
- Fix: long paths no dey burst di lines of keys and projects again.

## 0.5.0 {#0-5-0}

Review through chat and in batch.

- MCP App card wey dey open di review for di app and e dey follow di state and deadline of di request, without showing values.
- Review in batch of up to 20 development projects with one single password and confirmation.
- `vaultcenter-app`: approval of local programs for Linux, separate from MCP.

## 0.4.0 {#0-4-0}

Languages and projects by folder.

- Interface for 50 languages, and you fit change language without internet.
- **Settings → About VaultCenter**, with version, licence and source code.
- Private map of projects to use di same MCP client for many folders, with registration wey you approve for di app.

## 0.3.0 {#0-3-0}

Requests from AI.

- Di **Requests from AI** queue: di agent dey ask to generate, save, import or link, and you dey approve with password and system confirmation.
- Requests dey expire after 15 minutes. If you change links, e dey cancel di approvals of dat environment.

## 0.2.0 {#0-2-0}

Local vault by default. Internal version, without published package.

- Encrypted local vault with key inside di system keyring. AWS now dey optional.
- Portable backup wey recovery phrase dey protect.
- Old approvals of real programs dey expire during di migration.

## 0.1.0 {#0-1-0}

First version: desktop app for Rust and Tauri, CLI and MCP server to organise project secrets inside AWS Parameter Store.
