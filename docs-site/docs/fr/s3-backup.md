---
title: Sauvegarde sur S3
---

# Sauvegardes portables sur S3 depuis Linux

Le service suit le coffre local tant que l’utilisateur est connecté. Après une écriture dans SQLite, il attend deux secondes, compare l’état avec le dernier envoi confirmé et crée une copie s’il y a des changements. La vérification s’exécute aussi après la connexion et environ toutes les cinq minutes. Des modifications rapprochées peuvent produire une seule copie contenant plusieurs versions des clés.

Le fichier garde le format `VCBACK01`. Utilisez la même phrase de récupération que celle de la copie choisie à l’activation de la série. Pour restaurer, téléchargez la version voulue et ouvrez **Restaurer une sauvegarde** dans un coffre vide. La copie contient les références, les valeurs et l’historique des versions. Les manifestes de projet et les permissions d’exécution restent à part. Le service ne copie vers AWS ni la base SQLite, ni les données d’authentification, ni les entrées du trousseau.

## Première installation {#primeira-instalacao}

Cette configuration est facultative. L’installateur ne crée ni comptes, ni buckets, ni utilisateurs IAM. Il utilise le coffre local par défaut dans une session graphique Linux avec systemd utilisateur et Secret Service déverrouillé. Si la machine dispose déjà du service, vérifiez son état dans la section [Fonctionnement](#operacao-no-computador-configurado). Ne répétez pas l’installation sur une configuration existante.

1. Dans VaultCenter, créez une copie portable à jour et vérifiez la récupération dans un coffre vide. Conservez la phrase séparément. Évitez de modifier les clés jusqu’à la fin de la configuration.
2. Dans le compte AWS de destination, préparez un bucket S3 privé à usage général, avec les ACL désactivées, tous les blocages d’accès public, SSE-S3 et le [versionnement activé](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Attendez 15 minutes après la première activation du versionnement. Utilisez un nom sans points. L’objet `portable/VaultCenter.vcbackup` doit être libre. Utilisez un bucket différent pour chaque coffre.
3. Créez un utilisateur IAM exclusivement dédié à l’envoi, sans chemin personnalisé, sans connexion à la console, sans groupes ni autres permissions. Remplacez `meu-bucket-de-backup` ci-dessous par le nom choisi et attribuez la politique à l’utilisateur. Créez une clé d’accès exclusive et préparez-vous à la saisir dans le terminal. N’utilisez pas d’identifiant administratif.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Vérifiez que vous disposez de Python 3.11 ou supérieur, de `/usr/bin/secret-tool`, de `/usr/bin/systemctl` et d’AWS CLI v2 dans `~/.local/bin/aws`. Si vous utilisez déjà AWS CLI v2 à un autre emplacement, créez un lien vers cet exécutable à l’emplacement attendu. Utilisez le même compte Linux que celui qui possède le coffre, sans `sudo`.
5. Avec le RPM ou le DEB installé, placez-vous dans `/usr/lib/vaultcenter`. Avec le paquet complet `.tar.gz`, placez-vous dans le dossier extrait qui contient `bin/` et `scripts/`. Exécutez la commande ci-dessous dans Bash. Les quatre premiers champs identifient la destination. Aucun n’est l’ID de la clé d’accès.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Vérifiez la destination, saisissez `ATIVAR` et fournissez le mot de passe local et la phrase de la copie dans les champs masqués. Saisissez ensuite l’ID et la clé secrète d’accès IAM dans les deux champs masqués de l’installateur. Ne placez jamais ces valeurs sur la ligne de commande. Le premier envoi utilise la copie vérifiée elle-même. Le moniteur n’est activé qu’après la confirmation de l’écriture par S3.

Si l’installateur indique qu’une reprise est possible, répétez la commande avec les mêmes paramètres et `--resume` dans la même distribution. Si l’objet existe déjà sans reçu local, vérifiez la version et le fichier dans AWS avant toute nouvelle tentative. Le premier envoi ne remplace jamais un objet existant.

## Autorisation et limites {#autorizacao-e-limites}

- L’autorisation est locale et indépendante de MCP. La commande `vaultcenter-backup enable` demande une confirmation dans le terminal, le mot de passe local et la phrase d’une sauvegarde déjà testée. Elle authentifie le fichier et compare son contenu avec le coffre avant d’autoriser.
- La série utilise un nouveau sel Argon2id. VaultCenter ne conserve que le sel et la clé dérivée de la série, chiffrés par la clé du système et liés à l’identité du coffre et à la destination S3. Chaque fichier utilise un nonce aléatoire de 192 bits et XChaCha20-Poly1305. Le mot de passe et la phrase de récupération restent hors de la configuration.
- La clé dérivée permet d’ouvrir les copies automatiques de cette série. Protégez la session locale et le trousseau. Le processus qui génère les fichiers doit accéder aux valeurs en mémoire. L’intégration avec S3 reçoit le fichier chiffré.
- L’autorisation dure jusqu’à sa révocation. Faire une nouvelle sauvegarde manuelle ou changer le mot de passe local ne change pas la phrase de la série automatique. Pour remplacer la phrase, révoquez l’accès et autorisez une nouvelle série avec une copie récente du même coffre. Les anciennes versions continuent d’exiger la phrase qui les a produites.
- L’expéditeur utilise un identifiant dédié dans Secret Service et un descripteur anonyme scellé pour AWS CLI. Il n’utilise pas le profil administratif de la machine. L’autorisation IAM nécessaire est `s3:PutObject` sur l’objet `portable/VaultCenter.vcbackup`, avec HTTPS et SSE-S3 AES256. N’accordez à l’expéditeur ni lecture, ni listage, ni suppression. La récupération exige une connexion distincte avec une permission de lecture.
- Utilisez un bucket privé, avec les ACL désactivées, le versionnement activé et le blocage de l’accès public. Le système vérifie le compte et l’utilisateur via STS, le propriétaire attendu du bucket, la réponse de somme de contrôle SHA-256 et l’identifiant de version. Le fichier et le reçu locaux ne sont mis à jour qu’après la confirmation de S3. Une réponse perdue peut créer une nouvelle version lors du renvoi.
- Le versionnement conserve les générations précédentes. Une personne disposant de pouvoirs d’administration peut quand même les supprimer. Le service n’utilise pas Object Lock et ne définit ni expiration ni suppression automatique.

## Fonctionnement sur l’ordinateur configuré {#operacao-no-computador-configurado}

La commande auxiliaire `vaultcenter-backup` est compilée séparément sous Linux. L’installation du service est facultative et locale. L’application par défaut n’active aucun compte AWS et ne crée aucune ressource dans le cloud.

| Composant | Emplacement |
| --- | --- |
| Commande d’autorisation | `~/.local/bin/vaultcenter-backup` |
| Générateur et expéditeur | `~/.local/libexec/vaultcenter-backup` et `~/.local/libexec/vaultcenter-s3.py` |
| Configuration privée | `~/.config/vaultcenter-s3/config.json` |
| Dernière copie confirmée | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Reçu S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Unités utilisateur | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Le reçu enregistre la date UTC, les compteurs, l’identifiant de version S3, la destination et l’empreinte du fichier chiffré. Le marqueur `~/.local/state/vaultcenter-s3/pending` indique l’échec de la dernière tentative. Quand la session est ouverte, le service affiche une notification d’échec au plus une fois par heure. Une copie sans modification ne génère aucun trafic vers AWS.

Pour vérifier le moniteur et les tentatives récentes, utilisez

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Pour suspendre les envois, utilisez

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Pour reprendre tant que l’autorisation est encore valide, utilisez

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Pour annuler la série, suspendez les envois et exécutez `vaultcenter-backup revoke` dans le terminal local. La commande supprime l’autorisation chiffrée. Les sauvegardes précédentes sont conservées. Lors du retrait définitif de la machine, désactivez aussi l’identifiant dédié dans IAM et supprimez l’entrée de Secret Service. Révoquer l’accès local n’invalide pas les identifiants réseau.

## Test isolé {#teste-isolado}

Le test utilise un dossier temporaire en mémoire, un autre trousseau et une simulation de l’API S3 sans connexion réseau. Il exige Linux, Bubblewrap, Secret Service de GNOME, D-Bus, Python 3 et pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
