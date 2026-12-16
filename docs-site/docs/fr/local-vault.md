---
title: Coffre local
---

# Coffre local et récupération

Pour lier des programmes de développement sous Linux, voir les [autorisations locales d’applications](local-apps.md).

## Première ouverture {#primeira-abertura}

Ouvrez VaultCenter dans votre session graphique. Le mot de passe local, d’au moins 12 caractères, contrôle le déverrouillage et les opérations protégées. Le système d’exploitation conserve une clé de chiffrement aléatoire pour chaque installation. L’application n’exige ni inscription, ni serveur, ni profil AWS. Le premier accès au coffre peut vous demander de déverrouiller le trousseau de la session.

| Système | Service de trousseau | Validation |
| --- | --- | --- |
| Linux | Secret Service via la session D-Bus, comme GNOME Keyring | Testé sur Fedora |
| macOS | Keychain | Intégration configurée, test natif en attente |
| Windows | Gestionnaire d’identifiants | Intégration configurée, test natif en attente |

Si le trousseau est indisponible, vérifiez votre connexion à la session graphique, déverrouillez le trousseau et réessayez. L’application refuse d’enregistrer des valeurs sans protection. Si l’entrée d’origine du trousseau a disparu, conservez l’ancien dossier et utilisez une sauvegarde dans une autre installation. Effacer le catalogue ou réinstaller l’application ne récupère pas la clé.

## Créer une copie {#criar-uma-copia}

1. Sélectionnez **Coffre local** et ouvrez **Paramètres → Créer une sauvegarde**.
2. Confirmez le mot de passe local. Choisissez une phrase de récupération longue et unique, d’au moins 16 caractères, et confirmez-la.
3. Choisissez un nouveau fichier avec l’extension `.vcbackup`. Conservez la copie sur un autre appareil et la phrase séparément. Mettez la copie à jour après avoir changé des clés.
4. Pour tester, récupérez la copie dans un coffre vide. Vérifiez le nombre de clés et les versions dans l’historique.

Le fichier contient les chemins, les valeurs, les numéros de version et les dates de toutes les versions locales. Restent hors de la sauvegarde les profils AWS, les paramètres SSM, la clé du système, le vérificateur du mot de passe, les événements, les dossiers, les projets, les liens et les commandes autorisées. Utilisez le [manifeste de références](cli.md#transportar-apenas-referencias) si vous devez aussi transporter les liens. Vérifiez chaque projet avant d’autoriser de nouveau des commandes.

## Récupérer sur un autre ordinateur {#recuperar-em-outro-computador}

Configurez le mot de passe de la nouvelle installation. Sur l’écran du coffre local vide, choisissez **Restaurer une sauvegarde**. Saisissez le mot de passe de cette installation et la phrase qui protégeait la copie. Sélectionnez le fichier et confirmez. La restauration vérifie l’authenticité du fichier, rechiffre toutes les versions avec la clé de destination et écrit l’ensemble dans une seule transaction. Une phrase incorrecte, un fichier endommagé ou un coffre contenant des clés interrompent l’opération.

Si l’ordinateur d’origine a perdu l’accès au trousseau, conservez les anciens fichiers. Il est possible d’ouvrir une autre installation sans les écraser. Sous Linux, choisissez un nouveau répertoire et utilisez toujours le même chemin absolu quand vous revenez à cette installation.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Le mot de passe de VaultCenter, le fichier de la base ou une copie sans la phrase ne suffisent pas pour récupérer les valeurs. Ne publiez pas la sauvegarde, même chiffrée.

## Copies automatiques sous Linux {#copias-automaticas-no-linux}

Le [service facultatif pour S3](s3-backup.md) génère des copies récupérables avec la même phrase pour toute la série. L’activation exige une copie récente, le mot de passe local et une autorisation indépendante dans le terminal. Le service doit être installé et configuré séparément.

## Passer de la version 0.1 {#atualizar-da-versao-0-1}

L’application conserve les comptes enregistrés, les projets, les références et le mot de passe. Le coffre local démarre vide. Si `local` était déjà le nom d’un compte AWS, l’application choisit le prochain nom libre, comme `local-2`. Dans la CLI, omettre `-w` choisit toujours le coffre de l’appareil. Les chemins locaux commencent par `/local/`.

La première ouverture du catalogue supprime les anciennes approbations de commandes réelles et limite l’historique aux 200 derniers événements par coffre. La base synthétique de la démonstration peut voir ses permissions réduites de 0644 à 0600. Pour un catalogue réel restauré sous Linux, l’application exige un dossier privé de l’utilisateur, normalement 0700, et des fichiers privés, normalement 0600. Vérifiez le propriétaire et l’origine d’une sauvegarde avant de corriger les permissions. Les liens symboliques vers ces fichiers ne sont pas acceptés.

## Format de la version 1 {#formato-da-versao-1}

Les valeurs dans SQLite utilisent XChaCha20-Poly1305 avec une clé de 256 bits et un nonce aléatoire de 192 bits à chaque écriture. L’authentification associe chaque valeur à l’identité de l’installation, au chemin, à la version et à la date. Les noms, les versions et les dates restent visibles dans la base locale. La vérification protège les enregistrements lus, sans empêcher une personne qui contrôle le disque de supprimer un fichier ou de remettre une version antérieure de toute la base.

La sauvegarde, jusqu’à 64 Mio, commence par `VCBACK01`, un sel de 16 octets et un nonce de 24 octets. Le sel est tiré à chaque sauvegarde manuelle et une fois par série automatique. Chaque fichier reçoit un nouveau nonce aléatoire. Le profil Argon2id v19 utilise 64 Mio, trois itérations, une voie et une sortie de 32 octets. Tout le contenu est authentifié par XChaCha20-Poly1305. L’application ouvre le fichier en mémoire et n’écrit aucun fichier temporaire en texte brut.
