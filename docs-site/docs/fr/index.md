---
title: Accueil
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Une seule clé pour plusieurs projets, sans `.env` éparpillés sur le disque

VaultCenter conserve vos secrets de développement sur votre ordinateur, chiffrés par le trousseau du système, et ne remet chaque valeur qu’au programme que vous avez autorisé. Quand vous devez les partager avec une équipe, connectez AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Installer](install.md){ .md-button .md-button--primary }
[:lucide-bot: Installer avec votre IA](ai-setup.md){ .md-button }
[:lucide-circle-play: Premiers pas](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Écran des clés de VaultCenter : la clé OpenAI est en version 2 et alimente deux projets, l’un à jour et l’autre encore en version 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Version 0.7.3 · Linux x86-64 · licence MIT</span>

## Ce que vous pouvez faire {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Coffre local**

    ---

    Créez des clés, importez un `.env` et conservez chaque version avec XChaCha20-Poly1305. Fonctionne hors ligne et ne demande de compte nulle part.

    [Coffre local et récupération](local-vault.md)

-   :lucide-folder:{ .lg } **Projets et liens**

    ---

    Liez la même clé à plusieurs projets, chacun avec le nom de variable que son programme attend, et repérez ceux qui utilisent encore l’ancienne version.

    [Concepts](concepts.md)

-   :lucide-bot:{ .lg } **Demandes de l’IA**

    ---

    L’agent demande de générer, enregistrer, importer ou lier une clé via MCP. Vous approuvez dans l’application, avec votre mot de passe et la confirmation du système. La valeur ne passe jamais par le chat.

    [Agents et MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotation et alertes**

    ---

    Recevez des rappels d’échéance, générez régulièrement de nouveaux secrets internes et effectuez la rotation des clés des comptes de service OpenAI.

    [Rotation et alertes](rotation.md)

-   :lucide-cloud:{ .lg } **AWS en option**

    ---

    Connectez un préfixe de Parameter Store par profil, compte et région, ou remettez à un programme une session AWS qui expire en quelques minutes.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Sauvegarde chiffrée**

    ---

    Créez une copie protégée par une phrase de récupération et, sous Linux, envoyez une nouvelle copie vers votre bucket S3 à chaque modification.

    [Sauvegarde automatique sur S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    La CLI `vaultcenter` utilise le même coffre que l’application : elle importe, lie, vérifie les versions et exécute les tâches autorisées.

    [VaultCenter dans le terminal](cli.md)

-   :lucide-languages:{ .lg } **50 langues**

    ---

    L’interface suit la langue du système et fonctionne sans réseau. Cette documentation est disponible dans les mêmes langues.

    [Langues](languages.md)

</div>

## Comment ça marche {#como-funciona}

1. **Vous enregistrez la clé une seule fois.** La valeur reste chiffrée dans le coffre local. La clé de chiffrement est conservée dans le trousseau du système, hors de la base de données.
2. **Chaque projet pointe vers elle.** L’éditeur reçoit `MODEL_KEY` et l’indexeur reçoit `API_KEY`, toutes deux lues depuis `/local/shared/model`.
3. **Seul le programme autorisé reçoit la valeur.** Vous vérifiez l’exécutable, le dossier et les arguments, vous autorisez, puis vous exécutez. À la prochaine exécution, le programme reçoit déjà la nouvelle version de la clé.

!!! tip "Sans identifiants pour essayer"
    Sur le premier écran de l’application, choisissez **Essayer avec des données fictives**. La démonstration utilise des valeurs fictives, n’appelle pas AWS et ne lance aucun programme. Le pas à pas se trouve dans [Premiers pas](quickstart.md#experimentar-com-dados-de-exemplo).

## Avant de l’utiliser avec des données réelles {#antes-de-usar-com-dados-reais}

Le bureau a été testé sur Fedora 44 x86-64. Windows et macOS n’ont pas encore été validés. Un programme autorisé peut lire et transmettre les variables qu’il reçoit : n’autorisez donc que ce que vous avez vérifié. Lisez le [modèle de sécurité](security.md) avant de placer des secrets de production dans le coffre.
