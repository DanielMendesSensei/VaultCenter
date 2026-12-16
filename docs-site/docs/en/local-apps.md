---
title: Local programs
---

# Local programs on Linux

The optional `vaultcenter-app` binary starts programs linked to development projects in the local vault. The vault owner does the review in a terminal. This permission is independent of MCP command approvals and does not add tools to the MCP server.

## Before you use it {#antes-de-usar}

Use it only in a personal session and with an adapter whose code you have reviewed. Each adapter is a local Python program. It receives the variable values through the environment. The application code and child processes may have access to the credentials. Choose only the names you need and remove the variables from the environment of subprocesses that do not use them. Any process of the same user that can run the launcher can request an authorized profile. Protect that system account as well.

The launcher checks the path, the folder identity, the links, the interpreter, the adapter and the files listed in the profile. The check does not automatically cover every dependency, nor does it prevent another process of the same account from swapping files at the same time. Use private folders and avoid projects that run third-party code without review. Network isolation must be implemented in each project's checker. The `check` option closes standard input and discards the output.

## Prepare a profile {#preparar-um-perfil}

Build it with `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Install the binary in a protected personal folder. Create a private folder at `~/.local/lib/vaultcenter/consumers/` for your adapters. Each file must have `0600` or `0700` permissions. The system Python runs the file with `-I -B`. There is no command interpreter between the launcher and the adapter.

Keep the plan in a private JSON file, outside the repository. Use real absolute paths. The example assumes the project is already registered in the `dev` environment.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

A missing or empty `names` field includes all the links. The `source` field indicates the file used for the initial comparison. With `forward` turned on, the adapter must validate the arguments before using them. Never accept an arbitrary program, a shell command, a plugin directory or a configuration file chosen by the caller. Do not include credentials in the arguments.

## Review and authorize {#conferir-e-autorizar}

For the local approval, type `ATIVAR` and use the VaultCenter password. What you type is hidden. You can try up to three times per review, or press Enter with an empty field to cancel.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

The `--compare` option compares the linked values in the vault with those in the original file before recording the authorizations. Any difference cancels the batch. A useful test should open the application's loader with a private copy of the configuration that no longer has the migrated lines. Check the result before removing those lines from the original. Keep an encrypted copy and repeat the test after the change.

To include the profiles for everyday use, review the same plan and approve it without `--checks-only`. The default validity is 24 hours. The explicit `--until-revoked` option keeps the profiles authorized until they are revoked or the links change. After the files are cleaned up, omit `--compare` when renewing. A change to a pinned file blocks execution until a new review.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Revocation affects new runs. Existing processes may keep the previous credentials until they restart. Profiles are not included in the vault's portable copy. Keep the plan and the adapters separately and review the permissions when you restore an installation.

## Add identifiers after migration {#acrescentar-identificadores-depois-da-migracao}

When a public identifier has the same text as a test credential, keep separate references. That way, rotating the credential does not change the identifier. Prepare a plan with all the profiles of a single project, the same folder and the same source file. Use `review` before `approve` with the `--add-id=EXAMPLE_CLIENT_ID` option. The option can be repeated for names ending in `_CLIENT_ID` or `_ACCESS_KEY_ID`. Each variable gets its own reference under `/local/<projeto>/dev/`.

The review shows the names and the destinations. The file must stay unchanged until you confirm. The project's new revision invalidates earlier authorizations and records only the approved profiles. The operation does not remove lines from the source file. Repeat the tests with the cleaned-up configuration before editing the file. Update the manifests and the copies after the change.
