# How to start

Dis guide go take you from di first unlock reach di time wey program go receive di correct key. E go take like ten minutes. If you prefer to see di app dey work first, start with di [demo with sample data](#experimentar-com-dados-de-exemplo).

## Set di local password {#criar-a-senha-local}

Open VaultCenter for your graphical session and set password wey get at least 12 characters. E dey unlock di window and e dey protect sensitive actions, for di app and for terminal. If you don use version 0.1 before, you go enter with di same password.

Di language dey follow di system language di first time you open am. To change am, use di language selector for di login screen or, later, for **Settings**.

## Keep your first key {#guardar-a-primeira-chave}

1. For **Local vault**, open **Keys** and click **New key**. If di vault empty, di button na **Make key**.
2. For **Path for vault**, choose name wey show wetin di key dey for, for example `/local/shared/model`. Paste di value for **Di value of di key**.
3. Save am. Di key go show for di list with version `v1`.

To check di value later, **Show key** go show di content for 15 seconds, and **Copy di key** go try clear di copy from di clipboard after 30 seconds. Both actions go ask for di local password.

To bring whole file come, use **Import di .env file**. Di app go show di names, mark di duplicates and let you choose where each variable go go. Di original file go still dey where e dey, and di import no go write over different value wey you don already keep.

!!! warning "Di keyring must dey available"
    For Linux, di vault dey use di Secret Service of di session, like GNOME Keyring. If di app tell you say di keyring no dey available, unlock di keyring and try again. See [Troubleshooting](troubleshooting.md#chaveiro-indisponivel).

## Link di key to project {#ligar-a-chave-a-um-projeto}

1. For **Projects**, register di folder of di project and di environment, normally `dev`.
2. Click **Link am** and connect di name wey di program expect, like `MODEL_KEY`, to di path `/local/shared/model`.
3. Do am again for another project, if you want. Each project fit use different name for di same key.

| Project | Variable wey e receive | Where e come from |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indexer | `API_KEY` | `/local/shared/model` |

## Approve and run {#autorizar-e-executar}

VaultCenter dey give values only to command wey you don check. Check di executable file, di folder and di arguments before you approve. Di permission dey last for limited time and e dey cancel by itself if you change di folder or di links of di project.

For terminal, di flow na like dis:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Di program go receive di variables inside im environment. Wen di key get new version, di program go receive di new version next time e run. Di command `vaultcenter -p editor doctor` go show who still dey use di old version. Di details dey for [VaultCenter for terminal](cli.md#autorizar-e-executar).

## Make your first backup {#criar-o-primeiro-backup}

Open **Settings → Make backup**, confirm your password and choose recovery phrase wey get at least 16 characters. Keep di `.vcbackup` file for another device and keep di phrase for another place.

!!! danger "Password alone no fit recover anything"
    Di values dey depend on di key wey dey inside di system keyring. If you lose di original keyring and you no get backup wey you fit recover, di VaultCenter password no fit bring di values back. Di [local vault guide](local-vault.md#criar-uma-copia) explain how to test di recovery.

## Try am with sample data {#experimentar-com-dados-de-exemplo}

For di first screen, choose **Try am with sample data**. Di demo dey use synthetic values, e no dey call AWS, e no dey open secret files and e no dey start programs.

1. Choose **OpenAI**. Di two projects dey use di same key with different names.
2. Click **Simulate key change**. Di version of di key go move forward and di two projects go show say dem don old.
3. Click **Start am again** for only one project. Compare di versions and open **Wetin don happen** to simulate how to restore.

Di demo dey keep di state between sessions. Di same scenario dey for terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Wetin to do next {#proximos-passos}

- Understand di words wey di app dey use for [Concepts](concepts.md).
- Connect AWS account to share keys with your team for [AWS Parameter Store](aws.md).
- Make AI agent request keys without e see di values for [Agents and MCP](agents.md).
- Set reminders for when key go expire for [Key changes and alerts](rotation.md).
