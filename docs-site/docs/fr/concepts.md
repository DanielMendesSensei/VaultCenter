# Concepts

VaultCenter sépare trois choses que l’on mélange souvent dans un `.env` : la valeur secrète, le nom que chaque programme attend et la permission d’utiliser la valeur. Cette page explique les termes qui apparaissent dans l’application, dans la CLI et dans MCP.

## Coffre {#cofre}

Un coffre (dans la CLI, un espace, choisi avec `-w`) est l’endroit où se trouvent les clés. Il en existe trois types :

| Coffre | Où se trouvent les valeurs | Quand l’utiliser |
| --- | --- | --- |
| **Coffre local** | Dans le fichier `local.sqlite3` de cet ordinateur, chiffrées avec une clé conservée dans le trousseau du système | Par défaut. Fonctionne hors ligne. Les chemins commencent par `/local/`. |
| **Compte AWS** | Dans AWS Systems Manager Parameter Store, en `SecureString` | Pour partager des clés avec une équipe. Chaque coffre AWS est lié à un profil, un compte, une région et un préfixe. |
| **Démonstration** | Nulle part : les valeurs sont synthétiques | Pour découvrir l’application sans identifiants. |

Dans la CLI, omettre `-w` choisit toujours le coffre local. Le dossier courant ne choisit jamais un compte AWS à lui seul.

## Clé et version {#chave-e-versao}

Une clé est une valeur secrète enregistrée à un chemin, comme `/local/shared/model` ou `/equipe/dev/shared/model`. Chaque écriture crée une nouvelle version (`v1`, `v2`...). L’historique conserve les versions précédentes, et une restauration copie une ancienne version comme nouvelle version, sans rien supprimer.

Changer la valeur dans VaultCenter n’émet ni ne révoque l’identifiant auprès du service d’origine. Cette partie dépend du fournisseur ; voir [Fournisseurs](providers.md).

## Projet, environnement et lien {#projeto-ambiente-e-vinculo}

- Un **projet** est un dossier enregistré avec un nom, comme `editor`.
- Un **environnement** sépare les configurations d’un même projet, comme `dev` et `prod`. La valeur par défaut est `dev`.
- Un **lien** associe le nom d’une variable au chemin d’une clé, par exemple `MODEL_KEY=/local/shared/model`.

Plusieurs projets peuvent pointer vers la même clé sous des noms différents. Quand la clé change, tous reçoivent la nouvelle version à la prochaine exécution, et le diagnostic montre qui a encore tourné avec la précédente.

## Autorisation {#autorizacao}

Une autorisation permet à une commande exacte (exécutable, arguments et dossier) de recevoir les valeurs d’un projet et d’un environnement. Elle a une échéance et tombe quand le dossier, les liens ou l’exécutable changent. Le noyau vérifie le SHA-256 de l’exécutable avant chaque exécution.

Il existe trois voies d’autorisation, indépendantes les unes des autres :

| Voie | Qui l’utilise | Où elle est approuvée |
| --- | --- | --- |
| Tâches de la CLI | `vaultcenter run` | Mot de passe et confirmation dans le terminal, de 1 à 1440 minutes |
| Tâche fixe de MCP | Un agent IA, avec `vaultcenter_run` | Approbation de la même tâche par la CLI |
| Programmes locaux | `vaultcenter-app` sous Linux | Vérification dans le terminal, 24 heures par défaut |

## Demandes de l’IA {#pedidos-da-ia}

Un agent connecté via MCP peut demander de générer, enregistrer, importer ou lier des clés. La demande entre dans la file **Demandes de l’IA** de l’application et expire au bout de 15 minutes. Vous approuvez avec le mot de passe local et la confirmation du système. L’agent ne reçoit que le résultat : les noms et chemins approuvés, jamais les valeurs. Voir [Agents et MCP](agents.md).

## Sauvegarde portable et manifeste {#backup-portatil-e-manifesto}

- La **sauvegarde portable** (`.vcbackup`) contient toutes les versions des clés locales, protégée par une phrase de récupération. Elle ne contient ni les projets, ni les liens, ni les autorisations.
- Le **manifeste** (`vault.toml`) ne contient que les références d’un projet : noms de variables et chemins, sans valeurs. Il sert à recréer les liens sur une autre machine.

## Où se trouvent les données {#onde-ficam-os-dados}

- **Coffre local :** chaque version est dans `local.sqlite3`, avec la valeur chiffrée par XChaCha20-Poly1305. La clé aléatoire de 256 bits est conservée dans le trousseau du système.
- **AWS :** les paramètres se trouvent dans Parameter Store en `SecureString`. VaultCenter vérifie le compte via STS avant d’accéder à SSM. Les nouveaux paramètres utilisent le niveau Standard et la clé KMS configurée pour l’écriture, ou celle par défaut de SSM.
- **Sur cet ordinateur :** SQLite conserve les profils par nom, compte, région, chemins, liens, versions observées, autorisations et événements. L’historique conserve jusqu’à 200 événements par coffre. Sous Linux, le dossier par défaut est `~/.local/share/vaultcenter`.
- **Le mot de passe local** protège la fenêtre et les opérations privilégiées dans le terminal. Les autorisations en cours continuent de fonctionner quand la fenêtre est verrouillée.

Un programme autorisé peut lire et transmettre les variables qu’il reçoit. L’exportation explicite crée un fichier en texte brut. Les limites complètes figurent dans le [modèle de sécurité](security.md).
