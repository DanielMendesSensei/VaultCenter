---
title: Key changes and alerts
---

# Key changes and alerts for di local vault

Di update dey keep di keys wey already dey. **No automatic key change dey on by default.** VaultCenter dey show how old di local keys be and e dey allow you choose policy for each reference. If you connect to Parameter Store, e no dey give permission to issue or cancel credentials.

## Follow di expiry dates {#acompanhar-vencimentos}

1. Open **Local vault → Keys → Key changes and alerts** for di key wey you want. Check di path, di version and di apps wey you link.
2. Turn on di schedule and use di reminder for credentials wey external services issue. Set interval from 1 to 365 days and warning time wey small pass di interval. You fit also enter di expiry date of di current version for di provider.
3. Check di revision, type di local password and approve di native confirmation. Di history of di policy dey show di 50 most recent events with date, result and versions. Di history of values dey separate.

Di next warning dey use di first deadline wey reach between di age of di local version and di date wey you enter. Di age dey count from di local save, wey fit happen after di key issue. Di expiry wey you enter dey valid until di end of di day for di local time zone and e stop to dey valid wen di version change. No wait for di last day to change credential wey fit expire earlier. Di screen dey also mark references wey no get policy from 83 days, with review for 90 days. Na warning about age, without deleting or changing values.

## Create secret for internal use {#gerar-um-segredo-de-uso-interno}

Use **Create new secret for internal use** only if all sides of di integration dey read di same reference and you fit restart dem together. Di last part of di path must be `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` or `landing_bff_service_token`. Di name na only first filter. Check di purpose and di format wey di program need.

Di option dey generate 32 random bytes wey 64 hexadecimal characters represent. Di vault dey authenticate di current version, e dey save di candidate, read am and check di value inside di same transaction. If error happen, e go cancel di save. Di review dey include di projects, environments and variables wey you link. If di version or di links change, you need new review. To bring di change forward, use **Change di key now** for generation policy wey you don already approve.

**Restart di consumers.** Processes wey dey run already keep di old environment. Di local check dey protect di save, but e no dey test external services. Avoid to automate integration wey no fit tolerate transition between versions. For JWT, data encryption, webhooks, databases and passwords of third parties, use reminders and di procedure of di issuer.

## OpenAI with service account {#openai-com-conta-de-servico}

Dis integration na optional and e need service account wey be only for dis one inside OpenAI project. Prefer [identity federation](https://developers.openai.com/api/docs/guides/workload-identity-federation) wen your environment fit do without permanent admin credential. VaultCenter 0.7.0 dey use di [Admin API](https://developers.openai.com/api/docs/guides/api-keys) to create new reference. E no dey adopt personal keys or keys wey already dey. Check di permissions of di organisation and di validity limits before you turn am on.

Di example dey use sample identifiers and e dey give only read access to models. For real application, check di scopes wey you need and repeat `--scope` for each extra permission. Di role of di account and di key must allow `api.model.read`. No ever put di admin credential inside arguments, project files or di chat.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Check di plan for di local terminal. Di approval with `ATIVAR` and di password of di vault dey approve di first issue immediately and di next key changes. Put di admin key only inside di hidden field. E dey stay encrypted for dis installation and outside di links, MCP and di portable backup.
2. Di client need confirmation of di validity, e dey check di project, di owner and di state and e dey test di authentication by listing models. Dis query no dey run inference. Di provider fit leave out di scopes inside di answer. Check di permissions for di dashboard too before you change access policy.
3. Link `/local/managed/openai/exemplo` for di app. Test command wey you approve for each project and environment wey really use di integration. For di local launcher, use check wey receive all di links. Di first cycle dey wait for at least one link and success records with di current version.
4. Wen di deadline reach, VaultCenter go issue, validate and save another version. Di previous one go remain pending. Restart di other processes before you finish di checks. **One command wey exit with zero for each project and environment no prove say all di processes don move.** New check of di authentication and di links dey come before di cancel of di previous key wey VaultCenter alone generate.
5. Di expiry for di provider still dey work if di computer dey off, di network fail, di keyring dey locked or one consumer remain pending. Choose validity wey pass di interval, with enough space for tests. Another issue no go happen as long as di previous change still dey pending.

### Stop or fix failure {#interromper-ou-reconciliar-uma-falha}

If di provider no confirm issue or deletion, di automation go stop new attempts of dat action. Check di service account and di name `VaultCenter-<alias>-v<N>` for di dashboard. Incomplete answer fit mean say key don dey created. Find which version dey in use before you remove credentials. No ever repeat issue blindly.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Di turn-off need confirmation and password. E dey remove di local admin permission and e dey keep di keys wey dem don already issue. To start again after you turn am off, check di provider, use another alias and move di links. After you restore backup for another installation, di encrypted history go still dey available without importing di policies or permissions of di previous machine.

## When di scheduler dey run {#quando-o-agendador-roda}

When di desktop app dey open, di scheduler dey check di policies for start and after dat every 15 minutes. Di window fit dey locked. Di keyring of di session must dey available. If you close di application, e go stop dis scheduler. For Linux, di optional timer of di user dey check every hour, even when di desktop app close. Di update no dey install or turn on any timer.

Di command `vaultcenter-rotate tick --notify` dey process di approved actions wey deadline don reach. **E fit do real key changes.** Di output dey contain only counts. Di optional notifications dey use `/usr/bin/notify-send`. Di two ways to run am dey use di same lock to avoid cycles wey go happen together.

To install di optional timer with di files of di RPM or DEB package, check di content of di units before you enable dem. For di portable package, replace di first line with di folder wey you extract. If executable with di same name already dey inside `~/.local/bin`, check where e come from before you replace am.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

To stop di timer, run `systemctl --user disable --now vaultcenter-rotate.timer`. Turn off di policy of each key too to stop di run through di desktop app. Di timer wey dem distribute dey assume say di data folder na di default for Linux.

See also [temporary AWS sessions](temporary-sessions.md), [capabilities by provider](providers.md) and [security limits](security.md).
