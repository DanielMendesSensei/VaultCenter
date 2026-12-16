---
title: Programmes locaux
---

# Programmes locaux sous Linux

Le binaire facultatif `vaultcenter-app` lance des programmes liés à des projets de développement du coffre local. La vérification est faite par le propriétaire du coffre dans un terminal. Cette permission est indépendante des approbations de commandes de MCP et n’ajoute aucun outil au serveur MCP.

## Avant de l’utiliser {#antes-de-usar}

Utilisez-le uniquement dans une session personnelle et avec un adaptateur dont vous avez relu le code. Chaque adaptateur est un programme Python local. Il reçoit les valeurs des variables par l’environnement. Le code de l’application et les processus enfants peuvent avoir accès aux identifiants. Choisissez uniquement les noms nécessaires et retirez les variables de l’environnement des sous-processus qui ne les utilisent pas. Tout processus du même utilisateur capable d’exécuter le lanceur peut demander un profil autorisé. Protégez donc aussi ce compte système.

Le lanceur vérifie le chemin, l’identité du dossier, les liens, l’interpréteur, l’adaptateur et les fichiers listés dans le profil. La vérification ne couvre pas automatiquement toutes les dépendances et n’empêche pas des remplacements simultanés de fichiers par un autre processus du même compte. Utilisez des dossiers privés et évitez les projets qui exécutent du code tiers sans relecture. L’isolation réseau doit être mise en œuvre dans le vérificateur de chaque projet. L’option `check` ferme l’entrée standard et supprime les sorties.

## Préparer un profil {#preparar-um-perfil}

Compilez avec `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Installez le binaire dans un dossier personnel protégé. Créez un dossier privé dans `~/.local/lib/vaultcenter/consumers/` pour vos adaptateurs. Chaque fichier doit avoir la permission `0600` ou `0700`. Le Python du système exécute le fichier avec `-I -B`. Il n’y a aucun interpréteur de commandes entre le lanceur et l’adaptateur.

Conservez le plan dans un JSON privé, hors du dépôt. Utilisez des chemins absolus réels. L’exemple suppose que le projet est déjà enregistré dans l’environnement `dev`.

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

Si le champ `names` est absent ou vide, tous les liens sont inclus. Le champ `source` indique le fichier utilisé pour la comparaison initiale. Quand `forward` est activé, l’adaptateur doit valider les arguments avant de les utiliser. N’acceptez jamais un programme arbitraire, une commande shell, un répertoire de plugins ou un fichier de configuration choisi par l’appelant. N’incluez aucun identifiant dans les arguments.

## Vérifier et autoriser {#conferir-e-autorizar}

Dans l’approbation locale, saisissez `ATIVAR` et utilisez le mot de passe de VaultCenter. La saisie reste masquée. Vous pouvez essayer jusqu’à trois fois par vérification, ou appuyer sur Entrée avec le champ vide pour annuler.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

L’option `--compare` compare les valeurs liées dans le coffre et dans le fichier d’origine avant d’enregistrer les autorisations. Une différence annule le lot. Un test utile doit ouvrir le chargeur de l’application avec une copie privée de la configuration sans les lignes migrées. Vérifiez le résultat avant de retirer ces lignes de l’original. Conservez une copie chiffrée et répétez le test après le remplacement.

Pour inclure les profils d’usage normal, vérifiez le même plan et approuvez sans `--checks-only`. La validité par défaut est de 24 heures. L’option explicite `--until-revoked` maintient les profils autorisés jusqu’à la révocation ou jusqu’à un changement des liens. Après le nettoyage des fichiers, omettez `--compare` lors du renouvellement. Une modification d’un fichier épinglé empêche l’exécution jusqu’à une nouvelle vérification.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

La révocation concerne les nouvelles exécutions. Les processus existants peuvent continuer avec les identifiants précédents jusqu’à un redémarrage. Les profils ne voyagent pas dans la copie portable du coffre. Conservez le plan et les adaptateurs séparément et vérifiez les permissions quand vous récupérez une installation.

## Ajouter des identifiants publics après la migration {#acrescentar-identificadores-depois-da-migracao}

Quand un identifiant public a le même texte qu’un identifiant de test, gardez des références distinctes. Ainsi, changer l’identifiant secret ne modifie pas l’identifiant public. Préparez un plan avec tous les profils d’un seul projet, le même dossier et le même fichier d’origine. Utilisez `review` avant `approve` avec l’option `--add-id=EXAMPLE_CLIENT_ID`. L’option peut être répétée pour les noms se terminant par `_CLIENT_ID` ou `_ACCESS_KEY_ID`. Chaque variable reçoit sa propre référence dans `/local/<projeto>/dev/`.

La vérification affiche les noms et les destinations. Le fichier doit rester identique jusqu’à la confirmation. La nouvelle révision du projet invalide les autorisations précédentes et n’enregistre que les profils approuvés. L’opération ne supprime aucune ligne du fichier d’origine. Répétez les tests avec la configuration nettoyée avant de modifier le fichier. Mettez à jour les manifestes et les copies après le changement.
