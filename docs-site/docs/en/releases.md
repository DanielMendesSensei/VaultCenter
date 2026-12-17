# Releases

VaultCenter follows semantic versioning. The packages for each published version are on the [GitHub releases page](https://github.com/DanielMendesSensei/VaultCenter/releases), together with the `SHA256SUMS` file. Versions 0.7.3 and 0.7.2 were released on December 17, 2026 and version 0.7.1 on December 16, 2026; the other versions below were released on December 15, 2026.

## 0.7.3 {#0-7-3}

Review of the app's messages.

- Interface messages were reviewed in 20 languages. Some words had the wrong meaning, some sentences said the opposite of the original, and some passages were written in the neighboring standard language instead of the variety.
- The pages of this documentation now match the new labels in 16 languages.

The translations have not yet been reviewed by native speakers.

## 0.7.2 {#0-7-2}

App and MCP App languages.

- The MCP App card now appears in the app's 50 languages. It follows the language of the AI client and is written right to left in the languages that need it.
- Interface labels were corrected in 46 languages. Some words came from machine translation with the wrong meaning, and some concepts had two or three names.
- The Project field example, the `aws login` command, the `desktop.phc` file and the version number are no longer translated.

The translations have not yet been reviewed by native speakers. The card ships inside `vaultcenter`. After you update, restart the AI client so that the MCP process loads the new version.

## 0.7.1 {#0-7-1}

MCP App fix.

- The review card works again in Claude and Codex. In versions 0.6.0 and 0.7.0, the client blocked the card's script because the script hash in the Content Security Policy (CSP) was out of date.
- The card is now called MCP App and follows the app's design system.
- A new test compares the script hash with the CSP and with the published version, so the defect does not come back.

The card ships inside `vaultcenter`. After you update, restart the AI client so that the MCP process loads the new version.

## 0.7.0 {#0-7-0}

Rotation and temporary credentials.

- Expiry alerts and per-key history in **Local vault → Keys → Rotation and alerts**.
- Periodic generation of compatible internal secrets, with a policy approved for each key.
- Optional rotation of new keys for OpenAI service accounts.
- `vaultcenter-session`: AWS STS sessions of 15 to 60 minutes for a program approved in the terminal.
- Matrix of [capabilities by provider](providers.md).

Rotation and session authorizations require local confirmation, outside MCP. Imported keys still get reminders only.

## 0.6.0 {#0-6-0}

Automatic backup to S3.

- Optional Linux service that uploads a new encrypted copy after every change to the vault.
- The service installer now ships in the RPM, the DEB and the full package.
- Fix: long paths no longer overflow the key and project rows.

## 0.5.0 {#0-5-0}

Review from the chat and in batches.

- MCP App card that opens the review in the app and tracks the request's state and deadline, without showing values.
- Batch review of up to 20 development projects with a single password and confirmation.
- `vaultcenter-app`: authorization of local programs on Linux, separate from MCP.

## 0.4.0 {#0-4-0}

Languages and per-folder projects.

- Interface in 50 languages, switchable without a network connection.
- **Settings → About VaultCenter**, with the version, license and source code.
- Private project map to use the same MCP client across several folders, with registration approved in the app.

## 0.3.0 {#0-3-0}

AI requests.

- **AI requests** queue: the agent asks to generate, save, import or link, and you approve with your password and a system confirmation.
- Requests expire in 15 minutes. Changing links revokes the authorizations for that environment.

## 0.2.0 {#0-2-0}

Local vault by default. Internal release, with no published package.

- Encrypted local vault, with its key in the system keyring. AWS became optional.
- Portable backup protected by a recovery phrase.
- Old authorizations for real programs expire during migration.

## 0.1.0 {#0-1-0}

First release: Rust and Tauri desktop app, CLI and MCP server to organize project secrets in AWS Parameter Store.
