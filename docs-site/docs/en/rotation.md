---
title: Rotation and alerts
---

# Rotation and alerts in the local vault

Upgrading keeps your existing keys. **No automatic rotation is turned on by default.** VaultCenter shows the age of local keys and lets you choose a policy for each reference. A connection to Parameter Store does not, by itself, grant authorization to issue or revoke credentials.

## Track expiry {#acompanhar-vencimentos}

1. Open **Local vault → Keys → Rotation and alerts** on the key you want. Check the path, the version and the linked applications.
2. Enable the schedule and use the reminder for credentials issued by external services. Set an interval from 1 to 365 days and a lead time shorter than the interval. You can also enter the expiry date of the current version at the provider.
3. Check the review, type the local password and approve the native confirmation. The policy history shows the 50 most recent events with the date, result and versions. The value history is kept separately.

The next alert is based on whichever deadline comes first: the age of the local version or the date you entered. Age is counted from the local write, which may have happened after the credential was issued. The expiry date you enter is valid until the end of that day in your local time zone and no longer applies once the version changes. Do not wait until the last day to rotate a credential that may expire earlier. The screen also flags references without a policy from 83 days onward, with a review due at 90 days. This is an age warning only; it does not delete or change values.

## Generate an internal secret {#gerar-um-segredo-de-uso-interno}

Use **Generate a new internal secret** only if every side of the integration reads the same reference and you can restart them in a coordinated way. The last component of the path must be `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` or `landing_bff_service_token`. The name is only a first filter. Check the purpose and the format the program requires.

The option generates 32 random bytes represented as 64 hexadecimal characters. The vault authenticates the current version, writes the candidate, then reads and checks the value within the same transaction. Any error cancels the write. The review includes the linked projects, environments and variables. Changes to the version or to the links require a new review. To rotate ahead of schedule, use **Rotate now** on a generation policy that is already approved.

**Restart the consumers.** Running processes keep the old environment. The local check protects the write, but it does not test external services. Avoid automating an integration that cannot tolerate a transition between versions. For JWT, data encryption, webhooks, databases and third-party passwords, use reminders and the issuer's procedure.

## OpenAI with a service account {#openai-com-conta-de-servico}

This integration is optional and requires a dedicated service account in an OpenAI project. Prefer [workload identity federation](https://developers.openai.com/api/docs/guides/workload-identity-federation) when your environment can do without a permanent administrative credential. VaultCenter 0.7.0 uses the [Admin API](https://developers.openai.com/api/docs/guides/api-keys) to create a new reference. It does not adopt personal or existing keys. Check your organization's permissions and the expiry limits before enabling it.

The example uses fictitious identifiers and grants only permission to read models. For a real application, review the scopes you need and repeat `--scope` for each additional permission. The account's role and the key must allow `api.model.read`. Never put the administrative credential in arguments, project files or the chat.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Check the plan in the local terminal. Approving with `ATIVAR` and the vault password authorizes the first issuance immediately, as well as the rotations that follow. Enter the administrative key only in the hidden field. It is stored encrypted on this installation and kept out of links, MCP and the portable backup.
2. The client requires you to confirm the expiry, checks the project, the owner and the state, and tests authentication by listing models. This call does not run inference. The provider may leave the scopes out of the response. Also review the permissions in the dashboard before changing an access policy.
3. Link `/local/managed/openai/exemplo` in the app. Test an authorized command in each project and environment that actually exercises the integration. In the local launcher, use a check that receives all the links. The first cycle waits for at least one link and for success records with the current version.
4. When it is due, VaultCenter issues, validates and writes another version. The previous version stays pending. Restart the other processes before completing the checks. **A command exiting with zero for each project and environment does not prove that every process has migrated.** A new check of authentication and links comes before the revocation, which applies only to the previous key generated by VaultCenter.
5. The expiry at the provider still applies if the computer is off, the network fails, the keyring is locked or a consumer stays pending. Choose a lifetime longer than the interval, with enough margin for testing. No new key is issued while the previous rotation is pending.

### Stop or reconcile a failure {#interromper-ou-reconciliar-uma-falha}

If the provider does not confirm an issuance or a deletion, the automation stops retrying that operation. In the dashboard, check the service account and the name `VaultCenter-<alias>-v<N>`. An incomplete response may mean that a key was created. Identify which version is in use before retiring credentials. Never repeat an issuance blindly.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Disabling requires confirmation and the password. It removes the local administrative authorization and keeps the keys already issued. To start again after disabling, review the provider, use another alias and migrate the links. After you restore a backup on another installation, the encrypted history remains available, without importing the policies or authorizations of the previous machine.

## When the scheduler runs {#quando-o-agendador-roda}

With the desktop app open, the scheduler checks the policies at startup and then every 15 minutes. The window can be locked. The session keyring must be available. Closing the app stops this scheduler. On Linux, the optional user timer checks every hour, even when the desktop app is closed. Upgrading does not install or enable any timer.

The `vaultcenter-rotate tick --notify` command processes authorized actions that are already due. **It can perform real rotations.** The output contains only counts. Optional notifications use `/usr/bin/notify-send`. Both ways of running share the same lock to avoid simultaneous cycles.

To install the optional timer with the files from the RPM or DEB package, check the contents of the units before enabling them. With the portable package, replace the first line with the extracted folder. If there is already an executable with the same name in `~/.local/bin`, check where it comes from before replacing it.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

To stop the timer, run `systemctl --user disable --now vaultcenter-rotate.timer`. Also disable the policy of each key to stop runs from the desktop app. The shipped timer assumes the default data folder on Linux.

See also [temporary AWS sessions](temporary-sessions.md), [capabilities by provider](providers.md) and [security limits](security.md).
