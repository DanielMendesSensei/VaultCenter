---
title: Terminal
---

# VaultCenter dans le terminal

Le binaire `vaultcenter` utilise le même catalogue, le même mot de passe et les mêmes liens que le bureau. Sans `-w`, la destination est le coffre local. Pour les opérations protégées, le mot de passe est lu dans le terminal sans écho. La première utilisation protégée permet de configurer le mot de passe. Les métadonnées et l’exécution de tâches dont l’autorisation est en cours restent disponibles quand la fenêtre est verrouillée.

Le paquet complet inclut deux programmes facultatifs. Utilisez [`vaultcenter-rotate`](rotation.md) pour traiter des politiques déjà approuvées et gérer un compte de service OpenAI. Utilisez [`vaultcenter-session`](temporary-sessions.md) pour autoriser une tâche avec des identifiants AWS temporaires. Dans les paquets RPM et DEB, ces programmes se trouvent dans `/usr/lib/vaultcenter/bin`.

## Coffre local {#cofre-local}

Exécutez dans le dossier du projet. La copie inclut toutes les versions des clés locales. Choisissez un nouveau fichier en dehors du projet.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Sur une installation dont le coffre est vide, utilisez `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Consultez le [guide de récupération](local-vault.md) avant de changer d’ordinateur.

## Test sans compte AWS {#teste-sem-conta-aws}

À la racine du dépôt, installez la CLI avec Rust stable.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Le profil `demo` ne conserve que des versions et des données fictives. La commande `simular` met à jour la version consommée sans lancer de processus. La démonstration ignore l’entrée de `save` et refuse la lecture et l’exportation de fichiers de secrets.

Chaque commande accepte `--help`. Utilisez `--json` pour obtenir une ligne de JSON par résultat. L’environnement par défaut est `dev`. Sélectionnez explicitement les comptes AWS et la démonstration avec `-w`, et le projet avec `-p`. Le répertoire courant ne détermine jamais un compte à lui seul.

## Connecter un compte {#conectar-uma-conta}

Les exemples suivants utilisent des noms fictifs. Configurez un profil dans AWS CLI v2 avec les permissions minimales pour votre préfixe. Utilisez `--sso` avec IAM Identity Center. Retirez cette option si le profil utilise `aws login`. Définissez `ACCOUNT_ID` avec les 12 chiffres du compte attendu et comparez avec le résultat de `identify` avant de connecter.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter valide l’identité dans STS et restreint les références au préfixe choisi. Le profil AWS et la politique IAM doivent respecter cette séparation eux aussi. Utilisez des espaces différents pour les comptes personnels, les entreprises et les environnements qui exigent des niveaux d’accès différents.

## Créer et partager une clé {#criar-e-compartilhar-uma-chave}

La commande `save` demande la valeur sans écho. Ne mettez pas le secret dans les arguments. Avec `--stdin`, fournissez la valeur directement par un canal privé d’un autre processus. Le lecteur retire un saut de ligne final et accepte jusqu’à 4096 octets. Une création ordinaire échoue si le chemin existe déjà.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Dans le dossier de chaque projet, utilisez `init` une fois par environnement. Ci-dessous, le premier bloc s’applique au dossier de l’éditeur et le second à celui de l’indexeur.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Les applications peuvent utiliser des noms différents pour un même paramètre. `bind` fusionne les références. Pour changer le chemin d’un lien existant, vérifiez l’origine et utilisez `bind --replace NOME=/caminho`. Pour supprimer uniquement le lien local, utilisez `unbind NOME`. Une modification du dossier ou des liens invalide les autorisations d’exécution de cet environnement.

Pour rechercher des doublons déjà enregistrés sous des chemins distincts, utilisez `vaultcenter -w equipe compare --confirm`. La confirmation autorise la lecture déchiffrée d’au plus 60 paramètres liés dans ce compte. La comparaison se fait en mémoire et ne renvoie que les groupes de chemins identiques. Aucune référence n’est remplacée automatiquement.

## Importer et exporter {#importar-e-exportar}

À la racine du projet, utilisez `scan` pour lister les noms des fichiers locaux et `import` sans `--apply` pour lire l’aperçu. Vérifiez les noms, les indices de données sensibles et les doublons. La classification par nom est une aide pour la vérification.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Le lecteur accepte les fichiers réguliers UTF-8 d’au plus 1 Mio, avec au plus 512 variables, aux formats `.env`, `.env.sufixo` et `nome.env`. L’importation exige un fichier situé dans le projet. Il n’y a ni exécution de shell ni expansion de variables.
- Répétez `--map` pour sélectionner plusieurs variables. Avec `--apply`, la CLI relit le fichier, vérifie la cohérence de cette lecture pendant l’écriture et utilise les valeurs présentes à cette exécution. Un aperçu antérieur ne réserve pas la version du fichier.
- Une valeur identique à la destination peut être réutilisée. Une valeur différente empêche l’importation. Une panne réseau au milieu de plusieurs créations peut laisser une partie des paramètres dans SSM. Vérifiez `list` et `audit` avant de répéter. Le fichier d’origine reste intact.
- N’exportez que si le programme exige des données sur disque. `vaultcenter -w equipe -p editor export .env.local --confirm` crée un nouveau fichier en texte brut dans le dossier du projet, avec le mode `0600` sous Unix. Les fichiers existants ne sont pas remplacés. Vérifiez les permissions du répertoire et les règles d’exclusion de Git.

## Autoriser et exécuter {#autorizar-e-executar}

Vérifiez l’exécutable, le répertoire, les scripts et les dépendances. Utilisez un chemin absolu quand c’est possible. Approuver un gestionnaire de paquets donne aussi accès au code qu’il lance. Les arguments font partie de l’enregistrement local et ne doivent jamais contenir de secrets.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

L’approbation demande le mot de passe et une confirmation dans le terminal. Elle vaut 60 minutes par défaut, de 1 à 1440 minutes. L’appel doit répéter la commande et les arguments exacts après `--`. Le noyau vérifie la révision, le dossier, les liens et le SHA-256 de l’exécutable. Les scripts chargés par un interpréteur et les dépendances restent sous votre responsabilité.

Quand les trois flux sont reliés à un terminal interactif, le programme reçoit ce terminal. Si un flux est redirigé, c’est le mode restreint des [agents](agents.md) qui s’applique, sans entrée ni sortie et avec une limite de cinq minutes. La commande `run` renvoie le code de sortie du programme quand il est compris entre 0 et 255.

## Changer la clé et trouver les consommateurs {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Utilisez les vrais numéros de l’historique. Une restauration crée une autre version dans SSM. Le service ne fournit pas de remplacement conditionnel atomique entre la vérification et l’écriture. En cas de divergence ou d’échec, consultez l’historique avant de répéter. Mettre à jour le paramètre ne crée ni ne révoque l’identifiant chez le fournisseur externe.

Le diagnostic compare les paramètres disponibles avec la dernière exécution enregistrée par VaultCenter. Une nouvelle clé n’arrive au programme qu’au prochain démarrage. `doctor` se termine avec 0 quand tout est à jour, 2 s’il manque des noms ou s’il reste des versions anciennes, et 1 si la requête échoue.

## Transporter uniquement les références {#transportar-apenas-referencias}

Pour créer un nouveau `vault.toml` dans le dossier courant, exécutez `vaultcenter -w equipe -p editor manifest write`. Le manifeste inclut les environnements enregistrés du projet. Pour un projet avec un seul environnement, le fichier peut ressembler à ceci.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Vérifiez la sensibilité des noms et des chemins avant de partager le fichier. Il n’inclut ni valeurs, ni chemins d’exécution locaux, ni autorisations. Sur une autre machine, enregistrez l’espace, placez-vous dans le dossier du projet et faites la vérification.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

La seconde ligne remplace les liens locaux **de cet environnement** par ceux qui se trouvent dans le fichier à ce moment-là. Aucune commande ne lit le manifeste automatiquement. Vérifiez de nouveau la tâche avant d’autoriser l’exécution.

## Référence des commandes {#referencia-de-comandos}

Options valables pour toutes les commandes :

| Option | Effet |
| --- | --- |
| `-w`, `--workspace` | Choisit le coffre. Sans elle, le coffre local s’applique. Pour AWS et la démonstration, le choix est toujours explicite. |
| `-p`, `--project` | Projet enregistré dans VaultCenter. |
| `-e`, `--env` | Environnement du projet. La valeur par défaut est `dev`. |
| `--json` | Une ligne de JSON par résultat, pour les scripts. |

| Commande | Ce qu’elle fait |
| --- | --- |
| `demo` | Prépare la démonstration isolée, sans accéder à AWS. |
| `profiles` | Liste les profils locaux d’AWS CLI. |
| `login --profile P --region R [--sso]` | Ouvre l’authentification du profil dans le navigateur. |
| `identify --profile P --region R` | Vérifie via STS le compte du profil. |
| `workspaces` | Liste les coffres enregistrés. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Relie le coffre de `-w` à un compte, une région et un préfixe, après validation de la session. |
| `list` | Liste uniquement les métadonnées des clés. |
| `compare --confirm` | Compare en mémoire jusqu’à 60 clés liées et n’affiche que les chemins en double. |
| `save CAMINHO [--expected-version N] [--stdin]` | Crée une clé ou enregistre une nouvelle version. Lit la valeur sans écho. |
| `history CAMINHO` | Liste les versions, sans les valeurs. |
| `restore CAMINHO --version N --expected-version M --confirm` | Copie une ancienne version comme nouvelle version. |
| `projects` | Liste les projets et les liens. |
| `init` | Enregistre le dossier courant pour `-w`, `-p` et `-e`. |
| `bind NOME=/caminho... [--replace]` | Ajoute des liens. Les modifications révoquent les autorisations de l’environnement. |
| `unbind NOME...` | Supprime le lien local sans effacer la clé. |
| `manifest write` / `manifest apply [--confirm]` | Écrit ou applique le `vault.toml` du dossier courant. |
| `scan` | Liste les fichiers `.env` du dossier courant, sans les ouvrir. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Affiche l’aperçu de l’importation. N’écrit qu’avec `--map` et `--apply`. |
| `doctor` | Signale les noms manquants et les versions anciennes. Se termine avec 2 s’il y a des points en suspens. |
| `export ARQUIVO --confirm` | Écrit les valeurs en texte brut dans un nouveau fichier, avec une permission restreinte. |
| `backup ARQUIVO` | Crée une copie chiffrée de toutes les versions du coffre local. |
| `recover ARQUIVO` | Restaure une copie dans un coffre local vide. |
| `approve [--ttl-minutes N] -- COMANDO...` | Autorise une commande exacte, de 1 à 1440 minutes (60 par défaut). |
| `revoke -- COMANDO...` | Révoque l’autorisation d’une commande exacte. |
| `run -- COMANDO...` | Exécute une tâche autorisée. |
| `audit` | Affiche les événements locaux, sans valeurs. |
| `request NOME` | Enregistre une demande dans l’activité locale, sans accorder d’accès. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Démarre le serveur MCP par stdio. Voir [Agents et MCP](agents.md). |

Chaque commande accepte `--help` avec la description complète des options.
