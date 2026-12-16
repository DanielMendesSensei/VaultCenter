# Premiers pas

Ce guide vous mène du premier déverrouillage jusqu’à un programme qui reçoit la bonne clé. Comptez une dizaine de minutes. Si vous préférez voir l’application en action d’abord, commencez par la [démonstration avec des données fictives](#experimentar-com-dados-de-exemplo).

## Créer le mot de passe local {#criar-a-senha-local}

Ouvrez VaultCenter dans votre session graphique et créez un mot de passe d’au moins 12 caractères. Il déverrouille la fenêtre et protège les opérations sensibles, dans l’application comme dans le terminal. Si vous utilisiez déjà la version 0.1, vous vous connectez avec le même mot de passe.

La langue suit celle du système à la première ouverture. Pour la changer, utilisez le sélecteur de l’écran de connexion ou, plus tard, **Paramètres**.

## Enregistrer la première clé {#guardar-a-primeira-chave}

1. Dans **Coffre local**, ouvrez **Clés** et cliquez sur **Nouvelle clé**. Quand le coffre est vide, le bouton s’appelle **Créer une clé**.
2. Dans **Chemin dans le coffre**, choisissez un nom qui indique à quoi sert la clé, par exemple `/local/shared/model`. Collez la valeur dans **Valeur de la clé**.
3. Enregistrez. La clé apparaît dans la liste avec la version `v1`.

Pour vérifier la valeur plus tard, **Afficher la clé** montre le contenu pendant 15 secondes, et **Copier la clé** tente d’effacer la copie du presse-papiers au bout de 30 secondes. Les deux actions demandent le mot de passe local.

Pour importer un fichier entier, utilisez **Importer un fichier .env**. L’application affiche les noms, signale les doublons et vous laisse choisir la destination de chaque variable. Le fichier d’origine reste en place, et l’importation refuse de remplacer une valeur différente déjà enregistrée.

!!! warning "Le trousseau doit être disponible"
    Sous Linux, le coffre utilise le Secret Service de la session, comme GNOME Keyring. Si l’application signale que le trousseau est indisponible, déverrouillez-le et réessayez. Voir [Dépannage](troubleshooting.md#chaveiro-indisponivel).

## Lier la clé à un projet {#ligar-a-chave-a-um-projeto}

1. Dans **Projets**, enregistrez le dossier du projet et l’environnement, normalement `dev`.
2. Cliquez sur **Lier** et associez le nom que le programme attend, comme `MODEL_KEY`, au chemin `/local/shared/model`.
3. Recommencez dans un autre projet si vous le souhaitez. Chaque projet peut utiliser un nom différent pour la même clé.

| Projet | Variable reçue | Origine |
| --- | --- | --- |
| Éditeur | `MODEL_KEY` | `/local/shared/model` |
| Indexeur | `API_KEY` | `/local/shared/model` |

## Autoriser et exécuter {#autorizar-e-executar}

VaultCenter ne remet des valeurs qu’à une commande que vous avez vérifiée. Contrôlez l’exécutable, le dossier et les arguments avant d’autoriser. L’autorisation a une durée limitée et tombe d’elle-même quand vous changez le dossier ou les liens du projet.

Dans le terminal, le déroulement est le suivant :

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Le programme reçoit les variables dans son environnement. Quand la clé passe à une nouvelle version, il reçoit la nouvelle version à la prochaine exécution. La commande `vaultcenter -p editor doctor` indique qui utilise encore l’ancienne version. Les détails se trouvent dans [VaultCenter dans le terminal](cli.md#autorizar-e-executar).

## Créer la première sauvegarde {#criar-o-primeiro-backup}

Ouvrez **Paramètres → Créer une sauvegarde**, confirmez le mot de passe et choisissez une phrase de récupération d’au moins 16 caractères. Conservez le fichier `.vcbackup` sur un autre appareil et la phrase à un autre endroit.

!!! danger "Le mot de passe seul ne récupère rien"
    Les valeurs dépendent de la clé stockée dans le trousseau du système. Si le trousseau d’origine est perdu et qu’il n’existe aucune sauvegarde récupérable, le mot de passe de VaultCenter ne ramène pas les valeurs. Le [guide du coffre local](local-vault.md#criar-uma-copia) explique comment tester la récupération.

## Essayer avec des données fictives {#experimentar-com-dados-de-exemplo}

Sur le premier écran, choisissez **Essayer avec des données fictives**. La démonstration utilise des valeurs synthétiques, n’appelle pas AWS, n’ouvre aucun fichier de secrets et ne lance aucun programme.

1. Sélectionnez **OpenAI**. Les deux projets utilisent la même clé sous des noms différents.
2. Cliquez sur **Simuler le renouvellement**. La version de la clé avance et les deux projets sont marqués comme obsolètes.
3. Cliquez sur **Redémarrer** pour un seul projet. Comparez les versions et ouvrez **Historique** pour simuler une restauration.

La démonstration conserve son état d’une session à l’autre. Le même scénario existe dans le terminal :

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Étapes suivantes {#proximos-passos}

- Découvrez le vocabulaire de l’application dans [Concepts](concepts.md).
- Connectez un compte AWS pour partager des clés avec l’équipe dans [AWS Parameter Store](aws.md).
- Laissez un agent IA demander des clés sans voir les valeurs dans [Agents et MCP](agents.md).
- Configurez des rappels d’échéance dans [Rotation et alertes](rotation.md).
