---
title: Security
---

# VaultCenter security

VaultCenter no get independent security certification. Test di recovery with sample data before you trust di vault. For di optional AWS, use development identity with least privilege and separate accounts, environments and teams.

## Limits of trust {#limites-de-confianca}

- Use your own system user, screen lock, disk encryption and temporary AWS session. Avoid di root account. Di app dey trust di operating system, di binaries wey you install, di AWS profiles and di integrity of di folder of di projects.
- Di interface and di terminal dey use di same Argon2id verifier with random salt and password of at least 12 characters. Di window dey lock after five minutes without activity and e dey limit wrong attempts. Di CLI need interactive authentication for writes, approvals, comparisons and exports. Metadata, access requests and runs wey you don already approve still dey available. If you lock di window, e no dey cancel dis permissions.
- For di [local vault](local-vault.md), di system dey keep di encryption key. Another application wey get di same permissions as di user fit get access to di keyring, di files or di AWS session. For agents wey you no trust, separate users and credentials and restrict access to di file system. Di MCP protocol and di reduced environment of di process no be sandbox.
- Di catalogue contain metadata wey fit be sensitive, including di exact arguments of tasks. No ever put tokens, passwords or environment values inside names, paths or arguments. Protect backups and manifests too.
- Di MCP server fit run only one fixed task wey you don approve before. If di agent get independent access to di terminal, di AWS profile or di files of di user, dis access still dey outside MCP.
- For Linux, di [optional launcher of local programs](local-apps.md) get im own approvals, 24 hours by default or until cancel if di owner choose am clearly. Dem no dey enable MCP tools. Process of di same account fit invoke approved profile. Adapters wey receive arguments must validate dem before dem start di application. Dem dey check di pinned files by path and hash before run, without guarantee say dem no go change between di check and di time wey di interpreter open dem.
- Each approval dey identify di vault, di revision of di project, di environment, di links, di folder, di program, im SHA-256 and di arguments. Di core dey throw away confirmations wey change, wey repeat or wey pass five minutes. Di permissions dey last from 1 to 1440 minutes, with 60 as default. If you change key, di link remain and di task fit read di new version for di next run. If you change di folder or di links, di approval go cancel.
- Di check of di executable file no cover everything wey e load. Check scripts, code of di project, libraries and dependencies. Di program and im children fit send di values. If you cancel task, e dey block new runs, without e take back values wey dem don already give. For Linux, dem dey start ELF binaries through di descriptor wey dem check. Scripts still depend on di integrity of di path.
- Di demo dey available before you unlock. No use names or other private data inside am.

## Key change and temporary sessions {#rotacao-e-sessoes-temporarias}

Di [key change](rotation.md) dey continue even when di window dey locked, if permission and access to di keyring dey. Di vault dey authenticate di policy, di version and, for internal secrets, di set of links wey you approve. Name wey fit qualify no prove say di application accept change. Plan to restart all di consumers. Di local age dey count from di last save for di vault, wey fit be after di original issue.

Di optional integration with OpenAI dey keep admin credential wey dem encrypt outside di versions of di projects and di portable backup. E fit give wide access to di organisation. Use di least privilege wey dey available and prefer temporary identities when you fit. Di versions wey dem issue for di application dey enter di backup. Di success records na local and dem dey show di exit of one command for each project and environment. Dem no dey prove correct use of each permission or say independent processes don move. Failures wey di remote result no clear need reconciliation for di provider.

Di [temporary AWS session](temporary-sessions.md) dey inherit permissions of di identity for IAM. Di Parameter Store prefix no dey restrict di session wey dem give di program. Di process and im descendants fit copy credentials until dem expire. Use role wey be specific for di task and check di executable file, di code wey e load and di arguments.

## Optional automatic backup {#backup-automatico-opcional}

When you turn on di [series of backups for S3](s3-backup.md), you dey allow local process to read and encrypt di content of di whole vault, including earlier versions, as long as di keyring dey available. Di permission no depend on MCP and e dey active until you cancel am. Program wey get access to di keyring and di files of di user fit get di derived key of di series.

Di upload dey use dedicated IAM credential, wey dem keep inside Secret Service. Give only write permission for di destination object and keep di bucket private and versioned. Each upload dey check di account and di principal for STS, di owner of di bucket, di checksum of di file and di version wey S3 return. Anybody wey get di upload credential fit write new versions and cause costs. Check di backups from time to time and turn off di credential for IAM wen you dey retire di installation.

## Requests from AI {#pedidos-da-ia}

Di [MCP](agents.md) dey accept requests to generate, register, import and link for di project and environment wey you configure. No tool dey accept secret value or file as input. Di client fit suggest reference inside di vault. Treat di requests as proposals wey di origin no verified. Check each destination for di native window, even if you recognise di name of di variable.

- Di queue dey keep metadata inside SQLite, including identifier, folder, revision, deadline, operation and di reference wey dem suggest. Di query through MCP need di identifier and di same vault, project and environment. Di approval receipt dey include only di links wey dem choose. Di entries no dey available again after 24 hours and dem dey clean dem for di next access to di queue. Di activity get separate retention.
- Di individual preview of import and di approval need unlock, password and native confirmation. Di core dey check di identity of di folder and di revision before e save. If you reject or cancel di confirmation, no key go dey created. If you cancel, di request go remain pending until you reject am, approve am or e expire.
- Import need file wey dey inside di project. Di application dey check inside memory whether di file change since di preview. When you approve di local individual preview, you dey allow comparison with up to 60 keys. Di preview for AWS dey compare only di values of di file. For di import, di app dey check conflicts for di paths wey you choose and e dey verify di new values after di save.
- Di MCP Apps card dey receive di identifier of di request, di state, di expiry and, after approval, di count. Di server dey validate di session and di destination before e signal di window. Di local signal contain only UUID, e dey expire in one minute and e no dey ever unlock di application. Di window dey check di queue again. Treat any request wey you no expect as one wey you no trust.
- For batch, di unlocked window fit read files of projects wey dey inside di review to show names and destinations. Di core dey calculate di suggestions locally, without comparing di values with di vault. Di confirmation need di password and di system dialog for di whole selection. E dey accept up to 20 different local projects for di `dev` environment. Check all di lines, including di ones from other pending requests. Classification by name fit wrong and e no dey replace human review.
- Di identifiers of di batch previews na temporary and dem dey work once. Di selection fit contain only destinations wey di preview offer. Di core dey check di requests, files and versions again before e write. Failure during di save fit leave earlier projects approved. Di remaining operations go stop. Check di result for each project and di keys wey dem don already create before you try again.
- Di request no dey replace keys or redirect links. To avoid indirect access, VaultCenter no dey allow you create, through dis flow, path wey no dey but wey projects inside di catalogue already reference. E no know consumers wey dey outside di catalogue. Link wey you approve fit give di key to di project for di next run wey you approve.
- Di request dey expire after 15 minutes if e dey pending. Operation wey don already start fit finish after di deadline. After interruption, di application no dey repeat saves by itself. Check di vault and di links before you make another request.

## Operations with real values {#operacoes-com-valores-reais}

- Di local vault no dey call AWS. Each AWS workspace dey tie to profile, expected account, region and prefix. STS and SSM dey receive di same credential wey di SDK resolve for each operation. Di IAM permissions na di real barrier. See [AWS and IAM](aws.md).
- Di listing dey use metadata. Di reading of values dey happen for di operations wey need dem, including comparison, run, export, restore, verification of write and check of conflicts for import. Di values dey pass through di memory of di components wey dey involved. No guarantee dey say dem go clear copies wey libraries, di operating system or WebView make.
- To show and copy dey ask for di password of di window again. Di reveal dey last up to 15 seconds and dem dey hide am wen focus leave. Di app dey try to clear copy after 30 seconds or when you lock and comot, if di content still dey di same. Other managers fit keep di history.
- Di export dey create new plain text file inside di project folder, with `0600` permissions for Unix. Keep am outside Git and sync tools. Di import no dey delete di original file. Check di format of quotes and escapes of di destination reader. No ever run variables file as script.
- Di local import dey save di batch of values inside one transaction. Di registration of di links na separate step. If dis step fail, check di keys wey dem don already save and make di preview again.
- For SSM, di creation dey use `Overwrite=false`. To change key, di app dey check di version before e write, e dey keep di KMS identifier and e dey verify di version wey e save by reading am again. SSM no get atomic compare-and-swap operation. Avoid edits wey dey happen together. After failure, check di history before you try again. Imports of many keys fit finish only partly.
- To restore dey create another version of di parameter. How long di credential go valid dey depend on who issue am. If you suspect say e don expose, cancel am for di origin, issue replacement and restart di consumers. Di 90-day warning na only reminder.
- Di activity dey keep di last 200 events for each vault and di system user fit change am. Use di audit controls of di AWS account for independent investigation.

## Distribution {#distribuicao}

For di local check of version 0.7.0 on 15/12/2026, `cargo audit` record three maintenance alerts inside `Cargo.lock` for `zbus_names`, `zvariant` and `zvariant_derive`. Di dependency tree of di Linux x86-64 build dey use `dbus-secret-service` and e no include dis three libraries. Check again if you change platform or enable di asynchronous backend of di keyring.

Di official packages dem dey compile and test locally. To publish tag or pull request no dey trigger builds. Di `SHA256SUMS` file dey follow di distribution for Linux. Download am together with di packages and run `sha256sum --check --ignore-missing SHA256SUMS` inside di folder of di downloads. Compare di name and di result of each file wey you download.

For person wey dey maintain fork wey get GitHub Actions, di optional workflow `checks.yml` dey accept only manual trigger. E dey pin di actions by commit, e dey query npm and RustSec and e dey test throwaway keyring. Manual run for di tag of di version fit also produce attestation. Di local publication no dey receive dis attestation. Check di origin wey di release notes describe.

For package wey dem distribute with attestation, check di file and di tag wey you expect with di GitHub CLI. Replace di fields with di ones for di version wey you download.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Compare di commit wey dem attest with di revision wey you want install. Checksum alone dey confirm say di copy no spoil, but e no dey identify who produce am.

## Report problems {#comunicar-problemas}

Use di [private security channel of GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) to describe di version, di impact and one reproduction with sample data. No publish keys, real account identifiers, configuration files, local databases, full logs or screenshots of personal profiles inside issues.
