# Quickstart

This guide takes you from the first unlock to a program receiving the right key. It takes about ten minutes. If you would rather see the app working first, start with the [demo with sample data](#experimentar-com-dados-de-exemplo).

## Create the local password {#criar-a-senha-local}

Open VaultCenter in your graphical session and create a password of at least 12 characters. It unlocks the window and protects sensitive operations, both in the app and in the terminal. If you already used version 0.1, sign in with the same password.

On first launch, the language follows the system language. To change it, use the selector on the sign-in screen or, later, in **Settings**.

## Store your first key {#guardar-a-primeira-chave}

1. In the **Local vault**, open **Keys** and click **New key**. When the vault is empty, the button is labeled **Create key**.
2. In **Vault path**, choose a name that says what the key is for, for example `/local/shared/model`. Paste the value into **Key value**.
3. Save. The key appears in the list with version `v1`.

To check the value later, **Reveal key** shows the contents for 15 seconds, and **Copy key** tries to clear the copy from the clipboard after 30 seconds. Both actions ask for the local password.

To bring in a whole file, use **Import .env file**. The app shows the names, flags duplicates and lets you choose the destination of each variable. The original file stays in place, and the import refuses to replace a different value that is already stored.

!!! warning "The keyring must be available"
    On Linux, the vault uses the session's Secret Service, such as GNOME Keyring. If the app warns that the keyring is unavailable, unlock the keyring and try again. See [Troubleshooting](troubleshooting.md#chaveiro-indisponivel).

## Link the key to a project {#ligar-a-chave-a-um-projeto}

1. In **Projects**, register the project folder and the environment, usually `dev`.
2. Click **Link** and map the name the program expects, such as `MODEL_KEY`, to the path `/local/shared/model`.
3. Repeat in another project if you like. Each project can use a different name for the same key.

| Project | Variable received | Source |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indexer | `API_KEY` | `/local/shared/model` |

## Authorize and run {#autorizar-e-executar}

VaultCenter only hands values to a command you have reviewed. Check the executable, the folder and the arguments before authorizing. The authorization lasts for a limited time and is dropped automatically when you change the project's folder or links.

From the terminal, the flow looks like this:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

The program receives the variables in its environment. When the key gets a new version, the program receives it on the next run. The `vaultcenter -p editor doctor` command shows which programs are still on the old version. The details are in [VaultCenter in the terminal](cli.md#autorizar-e-executar).

## Create your first backup {#criar-o-primeiro-backup}

Open **Settings → Create backup**, confirm the password and choose a recovery phrase of at least 16 characters. Keep the `.vcbackup` file on another device and the phrase somewhere else.

!!! danger "The password alone recovers nothing"
    The values depend on the key stored in the system keyring. If the original keyring is lost and there is no backup you can restore, the VaultCenter password will not bring the values back. The [local vault guide](local-vault.md#criar-uma-copia) explains how to test recovery.

## Try with sample data {#experimentar-com-dados-de-exemplo}

On the first screen, choose **Try with sample data**. The demo uses synthetic values, does not call AWS, does not open secret files and does not start programs.

1. Select **OpenAI**. Both projects use the same key under different names.
2. Click **Simulate rotation**. The key version moves forward and both projects are marked as outdated.
3. Click **Restart** on just one project. Compare the versions and open **History** to simulate a restore.

The demo keeps its state between sessions. The same scenario exists in the terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Next steps {#proximos-passos}

- Learn the app's vocabulary in [Concepts](concepts.md).
- Connect an AWS account to share keys with your team in [AWS Parameter Store](aws.md).
- Let an AI agent request keys without seeing the values in [Agents and MCP](agents.md).
- Set up expiry reminders in [Rotation and alerts](rotation.md).
