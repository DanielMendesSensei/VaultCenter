---
title: Sécurité
---

# Sécurité de VaultCenter

VaultCenter ne dispose d’aucune certification de sécurité indépendante. Testez la récupération avec des données fictives avant de faire confiance au coffre. Pour AWS en option, utilisez une identité de développement au moindre privilège et séparez les comptes, les environnements et les équipes.

## Limites de confiance {#limites-de-confianca}

- Utilisez votre propre utilisateur système, le verrouillage d’écran, le chiffrement du disque et une session temporaire AWS. Évitez le compte racine. L’application fait confiance au système d’exploitation, aux binaires installés, aux profils AWS et à l’intégrité du dossier des projets.
- L’interface et le terminal utilisent le même vérificateur Argon2id avec un sel aléatoire et un mot de passe d’au moins 12 caractères. La fenêtre se verrouille après cinq minutes d’inactivité et limite les tentatives incorrectes. La CLI exige une authentification interactive pour les écritures, les approbations, les comparaisons et les exportations. Les métadonnées, les demandes d’accès et les exécutions déjà autorisées restent disponibles. Le verrouillage de la fenêtre ne révoque pas ces permissions.
- Dans le [coffre local](local-vault.md), le système conserve la clé de chiffrement. Une autre application disposant des mêmes permissions utilisateur peut avoir accès au trousseau, aux fichiers ou à la session AWS. Pour des agents non fiables, séparez les utilisateurs et les identifiants et restreignez l’accès au système de fichiers. Le protocole MCP et l’environnement réduit du processus ne constituent pas un bac à sable.
- Le catalogue contient des métadonnées potentiellement sensibles, y compris les arguments exacts des tâches. Ne mettez jamais de jetons, de mots de passe ou de valeurs d’environnement dans les noms, les chemins ou les arguments. Protégez aussi les copies de sauvegarde et les manifestes.
- Le serveur MCP ne peut exécuter qu’une tâche fixe préalablement approuvée. Si l’agent dispose d’un accès indépendant au terminal, au profil AWS ou aux fichiers de l’utilisateur, ces accès restent disponibles en dehors de MCP.
- Sous Linux, le [lanceur facultatif de programmes locaux](local-apps.md) a ses propres approbations, de 24 heures par défaut ou jusqu’à la révocation sur choix explicite du propriétaire. Elles n’activent aucun outil MCP. Un processus du même compte peut invoquer un profil approuvé. Les adaptateurs qui reçoivent des arguments doivent les valider avant de lancer l’application. Les fichiers épinglés sont vérifiés par chemin et par empreinte avant l’exécution, sans garantie d’immuabilité entre la vérification et l’ouverture par l’interpréteur.
- Chaque autorisation identifie le coffre, la révision du projet, l’environnement, les liens, le dossier, le programme, son SHA-256 et les arguments. Le noyau écarte les confirmations modifiées, répétées ou datant de plus de cinq minutes. Les permissions durent de 1 à 1440 minutes, 60 étant la valeur par défaut. Changer une clé conserve le lien et permet à la tâche de lire la nouvelle version à la prochaine exécution. Changer le dossier ou les liens invalide l’approbation.
- La vérification de l’exécutable ne couvre pas tout ce qu’il charge. Vérifiez les scripts, le code du projet, les bibliothèques et les dépendances. Le programme et ses enfants peuvent transmettre les valeurs. Révoquer une tâche bloque les nouvelles exécutions, sans retirer les valeurs déjà remises. Sous Linux, les binaires ELF sont lancés à partir du descripteur vérifié. Les scripts dépendent encore de l’intégrité du chemin.
- La démonstration est disponible avant le déverrouillage. N’y mettez ni noms ni autres données privées.

## Rotation et sessions temporaires {#rotacao-e-sessoes-temporarias}

La [rotation](rotation.md) continue quand la fenêtre est verrouillée s’il y a une autorisation et un accès au trousseau. Le coffre authentifie la politique, la version et, pour les secrets internes, l’ensemble de liens approuvé. Un nom éligible ne prouve pas que l’application accepte un remplacement. Prévoyez de redémarrer tous les consommateurs. L’âge local est calculé depuis la dernière écriture dans le coffre, qui peut être postérieure à l’émission d’origine.

L’intégration facultative avec OpenAI conserve un identifiant administratif chiffré en dehors des versions des projets et de la sauvegarde portable. Il peut donner un accès étendu à l’organisation. Utilisez le moindre privilège disponible et préférez des identités temporaires quand c’est possible. Les versions émises pour l’application sont incluses dans la sauvegarde. Les enregistrements de succès sont locaux et indiquent la sortie d’une commande par projet et par environnement. Ils ne prouvent ni l’usage correct de chaque permission, ni la migration de processus indépendants. Les échecs dont le résultat côté fournisseur est incertain exigent un rapprochement chez le fournisseur.

La [session AWS temporaire](temporary-sessions.md) hérite des permissions de l’identité dans IAM. Le préfixe de Parameter Store ne restreint pas la session remise au programme. Le processus et ses descendants peuvent copier les identifiants jusqu’à l’expiration. Utilisez un rôle spécifique à la tâche et vérifiez l’exécutable, le code chargé et les arguments.

## Sauvegarde automatique facultative {#backup-automatico-opcional}

En activant la [série de sauvegardes sur S3](s3-backup.md), vous autorisez un processus local à lire et à chiffrer le contenu de tout le coffre, y compris les versions antérieures, tant que le trousseau est disponible. L’autorisation est indépendante de MCP et reste active jusqu’à sa révocation. Un programme ayant accès au trousseau et aux fichiers de l’utilisateur peut obtenir la clé dérivée de la série.

L’envoi utilise un identifiant IAM dédié, conservé dans Secret Service. N’accordez que l’écriture sur l’objet de destination et gardez le bucket privé et versionné. Chaque envoi vérifie le compte et le principal dans STS, le propriétaire du bucket, la somme de contrôle du fichier et la version renvoyée par S3. Quiconque obtient l’identifiant d’envoi pourra écrire de nouvelles versions et générer des coûts. Vérifiez régulièrement les sauvegardes et désactivez l’identifiant dans IAM lorsque vous mettez l’installation hors service.

## Demandes de l’IA {#pedidos-da-ia}

[MCP](agents.md) accepte des demandes de génération, d’enregistrement, d’importation et de lien pour le projet et l’environnement configurés. Aucun outil n’accepte une valeur secrète ou un fichier en entrée. Le client peut suggérer une référence à l’intérieur du coffre. Traitez les demandes comme des propositions d’origine non vérifiée. Vérifiez chaque destination dans la fenêtre native, même si vous reconnaissez le nom de la variable.

- La file conserve des métadonnées dans SQLite, dont l’identifiant, le dossier, la révision, l’échéance, l’opération et la référence suggérée. La consultation par MCP exige l’identifiant et les mêmes coffre, projet et environnement. Le reçu d’approbation n’inclut que les liens sélectionnés. Les entrées cessent d’être disponibles après 24 heures et sont nettoyées au prochain accès à la file. L’activité a une conservation distincte.
- L’aperçu individuel d’importation et l’approbation exigent le déverrouillage, le mot de passe et une confirmation native. Le noyau vérifie l’identité du dossier et la révision avant l’écriture. Refuser ou annuler la confirmation ne crée aucune clé. En cas d’annulation, la demande reste en attente jusqu’au refus, à l’approbation ou à l’expiration.
- Une importation exige un fichier situé dans le projet. L’application vérifie en mémoire si le fichier a changé depuis l’aperçu. En autorisant l’aperçu individuel local, vous permettez la comparaison avec jusqu’à 60 clés. L’aperçu dans AWS ne compare que les valeurs du fichier. Lors de l’importation, l’application vérifie les conflits sur les chemins sélectionnés et contrôle les nouvelles valeurs après l’écriture.
- La carte MCP Apps reçoit l’identifiant de la demande, l’état, l’échéance et, après l’approbation, le compte. Le serveur valide la session et la destination avant de signaler la fenêtre. Le signal local ne contient qu’un UUID, expire en une minute et ne déverrouille jamais l’application. La fenêtre revérifie la file. Traitez toute demande inattendue comme non fiable.
- Pour un lot, la fenêtre déverrouillée peut lire les fichiers des projets inclus dans la vérification afin d’afficher les noms et les destinations. Le noyau calcule les suggestions localement, sans comparer les valeurs avec le coffre. La confirmation exige le mot de passe et la boîte de dialogue du système pour toute la sélection. Elle accepte jusqu’à 20 projets locaux distincts dans l’environnement `dev`. Vérifiez toutes les lignes, y compris celles des autres demandes en attente. La classification par nom peut se tromper et ne remplace pas la vérification humaine.
- Les identifiants des aperçus de lot sont temporaires et à usage unique. La sélection ne peut contenir que des destinations proposées dans l’aperçu. Le noyau revérifie les demandes, les fichiers et les versions avant d’écrire. Un échec pendant l’écriture peut laisser des projets précédents approuvés. Les opérations restantes s’arrêtent. Vérifiez le résultat par projet et les clés déjà créées avant de réessayer.
- La demande ne remplace pas de clés et ne redirige pas de liens. Pour éviter un accès indirect, VaultCenter empêche de créer par ce flux un chemin absent déjà référencé par des projets du catalogue. Il ne connaît pas les consommateurs extérieurs au catalogue. Un lien autorisé pourra fournir la clé au projet à la prochaine exécution autorisée.
- La demande expire au bout de 15 minutes si elle est en attente. Une opération déjà commencée peut se terminer après l’échéance. Après une interruption, l’application ne répète pas les écritures d’elle-même. Vérifiez le coffre et les liens avant de faire une autre demande.

## Opérations avec des valeurs réelles {#operacoes-com-valores-reais}

- Le coffre local n’effectue aucun appel à AWS. Chaque espace AWS est lié à un profil, un compte attendu, une région et un préfixe. STS et SSM reçoivent le même identifiant résolu par le SDK à chaque opération. Les permissions IAM sont la barrière effective. Voir [AWS et IAM](aws.md).
- Le listage utilise des métadonnées. La lecture des valeurs a lieu dans les opérations qui l’exigent, notamment la comparaison, l’exécution, l’exportation, la restauration, la vérification d’écriture et le contrôle des conflits lors de l’importation. Les valeurs transitent par la mémoire des composants concernés. Il n’y a aucune garantie d’effacement des copies faites par des bibliothèques, le système d’exploitation ou la WebView.
- Afficher et copier demandent de nouveau le mot de passe de la fenêtre. L’affichage dure jusqu’à 15 secondes et est masqué quand la fenêtre perd le focus. L’application tente d’effacer une copie après 30 secondes, ou au verrouillage et à la fermeture, si le contenu est resté identique. D’autres gestionnaires peuvent conserver l’historique.
- L’exportation crée un nouveau fichier en texte brut dans le dossier du projet, avec les permissions `0600` sous Unix. Gardez-le hors de Git et des outils de synchronisation. L’importation ne supprime pas le fichier d’origine. Vérifiez le format des guillemets et des échappements du lecteur de destination. N’exécutez jamais un fichier de variables comme un script.
- L’importation locale écrit le lot de valeurs dans une seule transaction. L’enregistrement des liens est une étape distincte. Si cette étape échoue, vérifiez les clés déjà écrites et refaites l’aperçu.
- Dans SSM, la création utilise `Overwrite=false`. Pour changer une clé, l’application consulte la version avant d’écrire, conserve l’identifiant KMS et vérifie la version écrite par relecture. SSM ne propose pas d’opération atomique de comparaison et d’échange. Évitez les modifications simultanées. Après un échec, consultez l’historique avant de réessayer. Les importations de plusieurs clés peuvent n’être menées à terme qu’en partie.
- Restaurer crée une autre version du paramètre. La validité de l’identifiant dépend de celui qui l’a émis. En cas de soupçon d’exposition, révoquez-le à la source, émettez un remplacement et redémarrez les consommateurs. L’avertissement à 90 jours n’est qu’un rappel.
- L’activité conserve les 200 derniers événements par coffre et peut être modifiée par l’utilisateur du système. Utilisez les contrôles d’audit du compte AWS pour une enquête indépendante.

## Distribution {#distribuicao}

Lors de la vérification locale de la version 0.7.0 le 15/12/2026, `cargo audit` a signalé trois alertes de maintenance dans `Cargo.lock` pour `zbus_names`, `zvariant` et `zvariant_derive`. L’arbre de dépendances du build Linux x86-64 utilise `dbus-secret-service` et exclut ces trois bibliothèques. Vérifiez de nouveau si vous changez de plateforme ou activez le backend asynchrone du trousseau.

Les paquets officiels sont compilés et testés localement. La publication d’une balise ou d’une pull request ne déclenche aucun build. Le fichier `SHA256SUMS` accompagne la distribution pour Linux. Téléchargez-le avec les paquets et exécutez `sha256sum --check --ignore-missing SHA256SUMS` dans le dossier des téléchargements. Comparez le nom et le résultat de chaque fichier téléchargé.

Pour qui maintient un fork avec GitHub Actions disponible, le workflow facultatif `checks.yml` n’accepte que le déclenchement manuel. Il épingle les actions par commit, interroge npm et RustSec et teste un trousseau jetable. Une exécution manuelle sur la balise de la version peut aussi produire une attestation. La publication locale ne reçoit pas cette attestation. Vérifiez l’origine décrite dans les notes de version.

Pour un paquet distribué avec attestation, vérifiez le fichier et la balise attendue avec GitHub CLI. Remplacez les champs par ceux de la version que vous avez téléchargée.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Comparez le commit attesté avec la révision que vous comptez installer. Une somme de contrôle isolée confirme l’intégrité de la copie, sans identifier qui l’a produite.

## Signaler des problèmes {#comunicar-problemas}

Utilisez le [canal privé de sécurité de GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) pour décrire la version, l’impact et une reproduction avec des données fictives. Ne publiez dans les issues ni clés, ni identifiants de compte réels, ni fichiers de configuration, ni bases locales, ni journaux complets, ni captures de profils personnels.
