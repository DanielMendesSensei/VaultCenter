---
title: Sessions AWS temporaires
---

# Sessions AWS temporaires pour une tâche locale

`vaultcenter-session` remet des identifiants temporaires à un programme choisi par le propriétaire du coffre. Il utilise le profil, le compte et la région d’un [espace AWS déjà connecté](aws.md). Il fonctionne dans le terminal, sans outil d’exécution dans MCP et sans créer de clé dans le coffre, dans SSM ou dans un fichier `.env`.

## Quand l’utiliser {#quando-usar}

Utilisez-le pour une tâche courte dont le résultat peut être vérifié par le code de sortie ou par l’effet attendu sur le service. Le programme s’exécute dans le dossier courant, sans entrée standard, sortie standard ni sortie d’erreur. VaultCenter indique le code de sortie. Ne l’utilisez pas avec des services qui doivent fonctionner en continu ou ouvrir un terminal interactif.

Compilez avec `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Les exemples utilisent des noms fictifs. Remplacez l’espace, le rôle et le chemin par le programme installé.

### Endosser un rôle pendant 15 minutes {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Le rôle doit exister dans le compte de l’espace et permettre au principal du profil de l’endosser. Choisissez un rôle avec les permissions minimales de la tâche. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) émet une nouvelle session après l’approbation. Avec cette commande, la valeur par défaut est de 15 minutes et la limite de 60. Un identifiant permanent du profil peut signer la requête vers STS, mais n’est jamais remis au programme. Aucun rôle n’est créé et aucune politique IAM n’est modifiée.

### Réutiliser le temps restant d’une session de profil {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Sans `--role-arn`, le profil doit fournir un identifiant temporaire avec jeton, une échéance connue et entre 30 secondes et 60 minutes de validité restante. Si la session SSO dure plus longtemps, utilisez un rôle de moindre durée. La commande n’ouvre pas le navigateur, ne renouvelle pas la connexion de façon interactive et n’accepte pas un identifiant permanent comme solution de repli.

## Que vérifier avant d’approuver {#o-que-conferir-antes-de-aprovar}

1. Vérifiez le compte, le profil, la région, le rôle ou le mode de session, le dossier, l’exécutable, le SHA-256 et les arguments. Ne mettez pas de secrets dans les arguments. Ils apparaissent dans la vérification et peuvent rester dans l’historique du terminal.
2. Saisissez `EXECUTAR` et le mot de passe local de VaultCenter. La vérification expire au bout de cinq minutes et ne vaut qu’une fois. Le programme est revérifié avant le démarrage. Une nouvelle exécution exige une autre autorisation.
3. Vérifiez le code de sortie. L’événement `awsSession` enregistre l’espace, la région, l’heure et le résultat après la tentative, sans les arguments ni les valeurs des identifiants.

Le client interroge [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) pour confirmer le compte d’origine. Quand il y a un rôle, il vérifie aussi l’identité de la nouvelle session avec les identifiants émis. Un compte différent, un rôle divergent, l’absence de jeton, une clé permanente, une échéance inconnue ou une durée hors de l’intervalle interrompent l’opération.

Le programme reçoit `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` et `AWS_DEFAULT_REGION` dans un environnement propre. L’interrogation des métadonnées EC2 et les remplacements de point de terminaison par configuration sont désactivés. Le profil d’origine et les autres clés du coffre ne sont pas injectés. Le lanceur limite l’attente au délai restant de la session et tente d’arrêter la tâche à cette limite. L’expiration effective est appliquée par AWS.

**Le programme et ses descendants peuvent utiliser ou copier les identifiants.** N’exécutez que du code de confiance. La vérification de l’exécutable ne couvre ni les dépendances, ni les scripts passés en arguments, ni les accès faits par le programme lui-même. Le préfixe SSM de l’espace restreint les opérations de VaultCenter, pas les permissions de la session dans IAM. Arrêter la tâche ne révoque pas la session dans AWS. L’identifiant peut rester valide jusqu’à son expiration.

## Amazon Bedrock {#amazon-bedrock}

Un programme qui utilise un SDK AWS avec l’authentification SigV4 peut utiliser la session ci-dessus, à condition que le rôle autorise l’opération et le modèle. Un client qui exige `AWS_BEARER_TOKEN_BEDROCK` a besoin d’un autre format. AWS propose un [générateur officiel de jetons de courte durée pour Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) pour Python, JavaScript et Java. Un consommateur compatible peut appeler le générateur en mémoire à partir de la session temporaire. Le jeton hérite des permissions du principal et expire au plus tard avec la session d’origine. VaultCenter ne convertit pas la clé permanente de Bedrock et n’enregistre pas le jeton généré.
