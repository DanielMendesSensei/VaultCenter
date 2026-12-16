---
title: AWS Parameter Store
---

# AWS Parameter Store

Le coffre local suffit à qui travaille seul. Pour partager des clés avec une équipe, connectez un préfixe d’AWS Systems Manager Parameter Store. VaultCenter travaille avec des paramètres hiérarchiques de type `SecureString` et ne transfère jamais de valeurs entre le coffre local et AWS.

## Connecter depuis l’application {#conectar-pelo-app}

1. Configurez un profil AWS CLI v2 avec un [accès limité au préfixe du projet](#exemplo-de-politica-de-leitura). Ouvrez le sélecteur de coffres et choisissez de connecter un compte. Sélectionnez le profil et la région.
2. Vérifiez le compte identifié par STS. Donnez un nom au coffre et indiquez un dossier, par exemple `/equipe/dev`. Utilisez des coffres différents pour le compte personnel et celui de l’organisation.
3. Dans **Clés**, choisissez un paramètre existant ou créez un `SecureString`. Dans **Projets**, enregistrez le dossier et l’environnement. Utilisez **Lier** pour associer le chemin au nom attendu par le programme.
4. Pour migrer depuis un fichier, ouvrez **Importer un fichier .env**. Vérifiez les noms, les doublons et les destinations. Le fichier d’origine est conservé, et l’importation refuse de remplacer une valeur différente.
5. Autorisez une commande de confiance et exécutez-la. Le processus reçoit les variables dans son environnement et, à la prochaine exécution, les versions mises à jour.

Un même paramètre peut servir plusieurs projets dans le même coffre.

| Projet | Variable reçue | Origine dans SSM |
| --- | --- | --- |
| Éditeur | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexeur | `API_KEY` | `/equipe/dev/shared/model` |

La comparaison des doublons est facultative et se fait en mémoire. La consultation normale des clés ne récupère que des métadonnées. L’historique permet de restaurer une version antérieure comme nouvelle version. Le changement dans SSM n’émet ni ne révoque la clé chez le fournisseur externe. Les mêmes étapes dans le terminal figurent dans [VaultCenter dans le terminal](cli.md#conectar-uma-conta).

## Trouver les paramètres dans la console {#encontrar-os-parametros-no-console}

Parameter Store fait partie d’AWS Systems Manager (SSM). Dans la [console Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), choisissez le même compte et la même région que le coffre et ouvrez **Parameter Store**.

## Profils {#perfis}

Utilisez une identité de développement aux permissions limitées. Pour IAM Identity Center, configurez le profil avec `aws configure sso` et renouvelez la session avec `aws sso login --profile equipe-dev`. Les profils de connexion par la console utilisent `aws login --profile equipe-dev` quand ils sont compatibles avec votre installation d’AWS CLI v2.

Le bureau utilise l’AWS CLI présente dans le `PATH` pour énumérer les profils et ouvrir la connexion. Le SDK Rust résout le profil sélectionné et vérifie le compte via STS. Les profils qui dépendent de `credential_process` ne sont pas pris en charge. Utilisez des régions commerciales de la partition `aws`. Les points de terminaison de STS et de SSM sont définis par l’application. N’utilisez ni points de terminaison personnalisés ni régions de Chine.

## Exemple de politique de lecture {#exemplo-de-politica-de-leitura}

L’exemple utilise un compte fictif. Ajustez la région, le compte et le préfixe avant d’attribuer des permissions. Commencez dans un environnement de test. Vérifiez les permissions déjà accordées par d’autres politiques.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

L’action [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) exige `Resource: "*"`. Même si l’écran filtre les résultats, cette permission permet de consulter, en dehors de l’application, les métadonnées d’autres paramètres de la région. Ne mettez pas de secrets dans les noms ou les descriptions. Si les noms eux-mêmes doivent être isolés, séparez les comptes.

- Pour consulter et restaurer des versions, ajoutez `ssm:GetParameterHistory` au second bloc. Cette permission peut aussi exposer la version actuelle. Traitez-la comme un accès en lecture aux secrets.
- Pour créer, importer, mettre à jour ou restaurer, ajoutez `ssm:PutParameter` au second bloc. La vérification d’écriture exige la lecture. Aucun flux n’exige la permission de suppression.
- La comparaison et l’exécution utilisent `GetParameter` individuellement. Il n’est pas nécessaire d’autoriser `GetParametersByPath`, ni un accès large à tous les chemins.
- Pour les paramètres protégés par une clé KMS gérée par le client, vérifiez aussi la politique de cette clé. Limitez les permissions à la bonne clé. La lecture exige `kms:Decrypt`, l’écriture Standard utilise `kms:Encrypt` et l’écriture avancée utilise `kms:GenerateDataKey`. Consultez la [documentation sur le chiffrement de Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Les nouveaux paramètres utilisent le niveau Standard. Pour imposer une clé propre aux écritures, indiquez l’ARN complet de la clé KMS lors de la connexion de l’espace, ou utilisez `connect --kms-key-id ARN`. La clé doit appartenir à la région et au compte sélectionnés. Si l’ARN est absent, la valeur par défaut à la création est `alias/aws/ssm`. Les mises à jour conservent la clé et le niveau existants et sont refusées si l’identifiant diffère de l’ARN exigé. L’option ne migre pas les paramètres existants et ne restreint pas les lectures par KMS. Appliquez la restriction de lecture par IAM et par la politique de la clé. La limite d’écriture de l’application est de 4096 octets.

L’application ne crée pas d’utilisateurs, ne modifie pas les politiques IAM, n’accorde pas d’accès entre comptes et ne provisionne pas de clés KMS. Consultez les [instructions d’accès à Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) avant d’activer l’écriture.
