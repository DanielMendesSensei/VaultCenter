---
title: Security
---

# VaultCenter security

VaultCenter has no independent security certification. Test recovery with fictitious data before you trust the vault. For the optional AWS integration, use a least-privilege development identity and keep accounts, environments and teams separate.

## Trust boundaries {#limites-de-confianca}

- Use your own system user, a screen lock, disk encryption and a temporary AWS session. Avoid the root account. The app trusts the operating system, the installed binaries, the AWS profiles and the integrity of the project folders.
- The interface and the terminal use the same Argon2id verifier, with a random salt and a password of at least 12 characters. The window locks after five minutes of inactivity and limits incorrect attempts. The CLI requires interactive authentication for writes, approvals, comparisons and exports. Metadata, access requests and runs that are already authorized remain available. Locking the window does not revoke these permissions.
- In the [local vault](local-vault.md), the system stores the encryption key. Another application with the same user permissions may have access to the keyring, the files or the AWS session. For untrusted agents, separate users and credentials and restrict access to the file system. The MCP protocol and the reduced process environment are not a sandbox.
- The catalog contains potentially sensitive metadata, including the exact arguments of tasks. Never put tokens, passwords or environment values in names, paths or arguments. Protect backups and manifests as well.
- The MCP server can only run a fixed task that was approved in advance. If the agent has independent access to the terminal, the AWS profile or the user's files, that access remains available outside MCP.
- On Linux, the [optional local program launcher](local-apps.md) has its own approvals, which last 24 hours by default, or until revoked when the owner explicitly chooses that. They do not enable MCP tools. A process running under the same account can invoke an approved profile. Adapters that receive arguments must validate them before starting the application. Pinned files are verified by path and hash before execution, with no guarantee that they stay unchanged between the check and the moment the interpreter opens them.
- Each authorization identifies the vault, the project revision, the environment, the links, the folder, the program, its SHA-256 and the arguments. The core discards confirmations that were altered, replayed or are more than five minutes old. Permissions last from 1 to 1440 minutes, with 60 as the default. Changing a key keeps the link and lets the task read the new version on its next run. Changing the folder or the links invalidates the approval.
- Checking the executable does not cover everything it loads. Review scripts, project code, libraries and dependencies. The program and its children can transmit the values. Revoking a task blocks new runs, but does not take back values already delivered. On Linux, ELF binaries are started from the verified file descriptor. Scripts still depend on the integrity of the path.
- The demo is available before unlocking. Do not use names or other private data in it.

## Rotation and temporary sessions {#rotacao-e-sessoes-temporarias}

[Rotation](rotation.md) keeps running while the window is locked, as long as there is an authorization and access to the keyring. The vault authenticates the policy, the version and, for internal secrets, the approved set of links. An eligible name does not prove that the application accepts a rotation. Plan to restart every consumer. The local age is counted from the last write to the vault, which may be later than the original issuance.

The optional OpenAI integration stores an encrypted administrative credential, kept apart from project versions and from the portable backup. It can grant broad access to the organization. Use the least privilege available and prefer temporary identities when possible. The versions issued for the application are included in the backup. Success records are local and show the exit status of one command per project and environment. They do not prove that each permission is used correctly or that independent processes have migrated. Failures with an uncertain remote result require reconciliation at the provider.

The [temporary AWS session](temporary-sessions.md) inherits the IAM permissions of the identity. The Parameter Store prefix does not restrict the session handed to the program. The process and its descendants can copy credentials until they expire. Use a role specific to the task and review the executable, the code it loads and the arguments.

## Optional automatic backup {#backup-automatico-opcional}

When you enable the [S3 backup series](s3-backup.md), you authorize a local process to read and encrypt the contents of the entire vault, including earlier versions, while the keyring is available. The authorization is independent of MCP and stays active until revoked. A program with access to the keyring and the user's files can obtain the series' derived key.

Uploads use a dedicated IAM credential stored in Secret Service. Grant only write access to the destination object and keep the bucket private and versioned. Each upload checks the account and the principal with STS, the bucket owner, the file checksum and the version returned by S3. Anyone who obtains the upload credential can write new versions and generate costs. Check the backups periodically and deactivate the credential in IAM when you retire the installation.

## AI requests {#pedidos-da-ia}

[MCP](agents.md) accepts requests to generate, register, import and link for the configured project and environment. No tool accepts a secret value or a file as input. The client can suggest a reference inside the vault. Treat requests as proposals from an unverified source. Check each destination in the native window, even when you recognize the variable name.

- The queue stores metadata in SQLite, including the identifier, folder, revision, deadline, operation and suggested reference. The MCP lookup requires the identifier and the same vault, project and environment. The approval receipt includes only the selected links. Entries become unavailable after 24 hours and are cleaned up the next time the queue is accessed. The activity log has its own retention.
- The individual import preview and the approval require unlocking, the password and a native confirmation. The core checks the folder identity and the revision before writing. Rejecting or canceling the confirmation creates no keys. If you cancel, the request stays pending until it is rejected, approved or expires.
- An import requires a file inside the project. The app checks in memory whether the file has changed since the preview. When you authorize the individual local preview, you allow a comparison with up to 60 keys. The AWS preview only compares values within the file. During the import, the app checks for conflicts at the selected paths and verifies the new values after writing.
- The MCP Apps card receives the request identifier, the state, the expiry and, after approval, the count. The server validates the session and the destination before signaling the window. The local signal contains only a UUID, expires in one minute and never unlocks the app. The window checks the queue again. Treat any unexpected request as untrusted.
- In a batch, the unlocked window can read files from the projects included in the review to show names and destinations. The core computes the suggestions locally, without comparing values with the vault. The confirmation requires the password and the system dialog for the whole selection. It accepts up to 20 distinct local projects in the `dev` environment. Review every row, including those from other pending requests. The classification by name can be wrong and does not replace human review.
- Batch preview identifiers are temporary and single-use. The selection can only contain destinations offered in the preview. The core checks the requests, files and versions again before writing. A failure during the write can leave earlier projects approved. The remaining operations stop. Check the result for each project and the keys already created before trying again.
- A request does not replace keys or redirect links. To prevent indirect access, VaultCenter does not let this flow create a missing path that projects in the catalog already reference. It does not know about consumers outside the catalog. An authorized link can provide the key to the project on its next authorized run.
- A pending request expires in 15 minutes. An operation that has already started may finish after the deadline. After an interruption, the app does not repeat writes on its own. Check the vault and the links before making another request.

## Operations with real values {#operacoes-com-valores-reais}

- The local vault makes no calls to AWS. Each AWS workspace is bound to a profile, an expected account, a region and a prefix. STS and SSM receive the same credential, resolved by the SDK for each operation. IAM permissions are the effective barrier. See [AWS and IAM](aws.md).
- Listing uses metadata. Values are read in the operations that need them, including comparison, execution, export, restore, write verification and conflict checks during import. Values pass through the memory of the components involved. There is no guarantee that copies made by libraries, the operating system or the WebView are cleared.
- Revealing and copying ask for the window password again. The reveal lasts up to 15 seconds and is hidden when the window loses focus. The app tries to clear a copied value after 30 seconds, or when it locks or quits, if the clipboard content is unchanged. Other clipboard managers may keep a history.
- Export creates a new plain text file in the project folder, with `0600` permissions on Unix. Keep it out of Git and out of sync tools. Import does not delete the original file. Check the quoting and escaping rules of the program that will read the file. Never run a variables file as a script.
- A local import writes the batch of values in one transaction. Registering the links is a separate step. If that step fails, check the keys already written and redo the preview.
- In SSM, creation uses `Overwrite=false`. To change a key, the app checks the version before writing, keeps the KMS identifier and verifies the written version by reading it back. SSM does not offer an atomic compare-and-swap operation. Avoid simultaneous edits. After a failure, check the history before trying again. Imports of several keys may complete only partially.
- Restoring creates another version of the parameter. The credential's validity depends on whoever issued it. If you suspect exposure, revoke it at the source, issue a replacement and restart the consumers. The 90-day warning is only a reminder.
- The activity log keeps the last 200 events per vault and can be changed by the system user. Use the AWS account's audit controls for an independent investigation.

## Distribution {#distribuicao}

In the local check of version 0.7.0 on December 15, 2026, `cargo audit` reported three maintenance warnings in `Cargo.lock` for `zbus_names`, `zvariant` and `zvariant_derive`. The dependency tree of the Linux x86-64 build uses `dbus-secret-service` and excludes those three libraries. Check again when you change platforms or enable the asynchronous keyring backend.

The official packages are built and tested locally. Pushing a tag or opening a pull request does not trigger builds. The `SHA256SUMS` file ships with the Linux distribution. Download it with the packages and run `sha256sum --check --ignore-missing SHA256SUMS` in the downloads folder. Compare the name and result of each downloaded file.

If you maintain a fork with GitHub Actions available, the optional `checks.yml` workflow only accepts manual triggers. It pins actions by commit, queries npm and RustSec, and tests a disposable keyring. A manual run on the version tag can also produce an attestation. The local release does not receive that attestation. Check the provenance described in the release notes.

For a package distributed with an attestation, verify the file and the expected tag with the GitHub CLI. Replace the fields with those of the version you downloaded.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Compare the attested commit with the revision you intend to install. A checksum on its own confirms the integrity of the copy, but does not identify who produced it.

## Report problems {#comunicar-problemas}

Use the [private GitHub security channel](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) to describe the version, the impact and a reproduction with fictitious data. Do not post keys, real account identifiers, configuration files, local databases, full logs or screenshots of personal profiles in issues.
