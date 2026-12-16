---
title: Agents et MCP
---

# VaultCenter pour les agents via MCP

Le serveur parle [MCP par stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Vous fixez l’espace, le projet, l’environnement et, si nécessaire, une seule tâche dans la configuration du client. L’IA peut demander des modifications des liens. L’approbation se fait dans l’application. N’envoyez jamais un identifiant par le chat.

La [rotation](rotation.md) et les [sessions STS](temporary-sessions.md) exigent une approbation locale en dehors de MCP. L’agent ne peut pas configurer de planifications, émettre une session AWS ni recevoir la clé administrative. Une tâche préalablement autorisée utilise la version en vigueur à la prochaine exécution. Vérifiez le programme et ses dépendances avant d’autoriser cet accès.

## Utiliser plusieurs projets locaux avec une seule configuration {#usar-varios-projetos-locais-com-uma-configuracao}

Si le client démarre le processus MCP dans le dossier du projet, enregistrez un serveur avec `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Ce mode n’utilise que le coffre local, dans l’environnement `dev`, sans exécution de commandes. Le serveur refuse `-w`, `-p`, un autre environnement et les tâches après `--`.

Conservez la carte dans un dossier privé en dehors des dépôts. Sous Unix, le fichier doit appartenir à votre utilisateur, avoir la permission `0600` et être un fichier régulier sans liens. Utilisez des chemins absolus canoniques, comme ceux de `pwd -P`, et un identifiant unique par dossier. N’incluez que les racines que vous voulez autoriser. La limite du fichier est de 1 Mio.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Pour les clients dotés de la section `mcpServers`, la configuration ressemble à ceci.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

Le processus choisit la racine la plus spécifique au démarrage. Dans l’exemple, `editor/api/src` utilise `editor-api`, `editor/docs` utilise `editor` et `editor-old` reste hors de la carte. Sans correspondance, MCP se connecte avec une liste d’outils vide, sans ouvrir le catalogue. Aucun fichier du dépôt ne choisit la portée. L’agent ne peut pas la modifier par des arguments. Un enregistrement avec la même identité dans un autre dossier interrompt la connexion.

Par défaut, chaque entrée inclut ses sous-dossiers. Utilisez `"exact": true` pour les dossiers qui regroupent des projets indépendants. Dans l’exemple, `site` est autorisé et `site/cliente` reste sans outils, même s’il existe une racine plus large dans la carte. Une entrée explicite plus profonde reste valable. Si un dossier est supprimé, les autres routes restent disponibles. Supprimez l’ancienne entrée pour éviter que le chemin soit de nouveau utilisé.

Avant le premier enregistrement, les quatre types de demande de la file, la consultation du reçu et la vérification locale sont disponibles. Vérifiez dans l’application la création du projet, le dossier et le premier lien. À l’approbation, l’application enregistre ensemble le projet et les liens. Refuser ou laisser expirer laisse le dossier sans enregistrement. Après l’approbation, la session d’origine consulte encore le reçu. Reconnectez-vous pour travailler avec les nouveaux liens.

La portée suit le dossier du processus au démarrage. Quand vous changez de projet ou modifiez la carte, arrêtez le processus et reconnectez-vous. Si le client démarre toujours dans un dossier fixe ou réutilise le même processus entre plusieurs projets, utilisez le sélecteur local ou configurez un serveur explicite par projet.

### Choisir le projet à chaque demande sous Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

Avec un client sans dossier de travail fiable, comme Claude Desktop, utilisez les arguments suivants à la place des précédents.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Le sélecteur ignore le dossier courant. Pour chaque demande de génération, d’enregistrement de clé, d’importation ou de lien, VaultCenter ouvre une liste locale de projets via `/usr/bin/zenity`. Vérifiez le projet et le dossier. Choisir la destination ne fait que placer la demande dans la file. L’approbation reste dans l’application. Annuler, laisser la fenêtre ouverte pendant 45 secondes ou essayer sans interface graphique interrompt la demande.

Le client reçoit l’identifiant, l’état et l’échéance. La carte affiche aussi le compte après l’approbation. La carte des projets et les liens restent hors de la réponse. La consultation n’accepte que les 50 identifiants les plus récents émis par la même connexion. Se reconnecter met fin à cette consultation. Dans ce mode, il n’y a ni diagnostic général, ni demande d’accès isolée, ni exécution de tâches.

## MCP App et vérification par lot {#widget-e-revisao-em-lote}

Depuis la version 0.5.0, VaultCenter inclut une [MCP App](https://modelcontextprotocol.io/extensions/apps/overview) dans le serveur local : une carte de vérification qui apparaît dans la conversation. Dans les versions précédentes, elle s’appelait widget. La ressource `ui://vaultcenter/review.html` utilise le protocole MCP Apps et accepte le pont de widgets d’OpenAI : la même carte sert donc à Claude et à Codex. Elle fonctionne sans serveur HTTP, sans tunnel et sans compte cloud. L’affichage dépend du client et de la version : dans un terminal, la demande apparaît sous forme de texte. La configuration locale par `stdio` doit se trouver sur l’ordinateur qui possède le coffre. Elle ne connecte pas un chat distant à l’ordinateur.

La carte reprend les couleurs, la police et les icônes de l’application et suit le thème clair ou sombre du client. Elle affiche l’état de la demande, l’échéance et le compte approuvé, jamais de noms de variables, de chemins ou de valeurs.

![Carte de la MCP App avec une demande fictive en attente et le bouton Vérifier sur cet ordinateur](../assets/images/review-widget.png)

1. Demandez une importation par projet ou le lien d’une référence existante. La demande expire au bout de 15 minutes. Indiquez VaultCenter à l’IA et demandez-lui de ne pas ouvrir le fichier ni d’en afficher le contenu.
2. Sur la carte, cliquez sur **Vérifier sur cet ordinateur**. Si le client n’affiche que du texte, demandez d’appeler `vaultcenter_review` avec l’identifiant de la demande, ou ouvrez **Coffre local → Demandes de l’IA → Vérifier le lot**. Déverrouillez le coffre dans la fenêtre native. Vérifiez le projet mis en évidence et les autres demandes incluses.
3. La vérification regroupe jusqu’à 20 projets locaux distincts en `dev`. Pour chaque importation, l’application essaie le `.env` de la racine et, à défaut, un unique fichier se terminant par `.env`. En cas de doute, choisissez le fichier dans l’application. Utilisez **Sélectionner les suggestions** et vérifiez les noms. Un lien avec une référence explicite exige que vous cochiez la case du projet ou de la variable. Pour choisir une autre référence ou rechercher des clés identiques dans le coffre, utilisez la vérification individuelle.
4. Cliquez sur **Examiner**, vérifiez les projets qui resteront exclus, les fichiers et les destinations. Cochez la confirmation, saisissez le mot de passe local et sélectionnez **Approuver le lot**. Vérifiez la boîte de dialogue du système. L’opération s’arrête à la première erreur d’écriture et conserve ce qui a déjà été approuvé. Les demandes hors de la sélection restent dans la file jusqu’à leur traitement ou leur expiration.
5. Actualisez la carte pour consulter cette demande. L’outil `vaultcenter_review_status` ne renvoie que l’identifiant, l’état, l’échéance et le compte approuvé. La consultation générale `vaultcenter_request_status` d’un projet fixe peut aussi renvoyer les noms et références approuvés. Aucun de ces outils ne fournit de valeurs ni n’autorise de commandes.

![Vérification dans l’application avec un projet fictif sélectionné sur trois](../assets/images/review-batch.png)

### Installer sur les clients locaux {#instalar-nos-clientes-locais}

- **Codex et Claude Code** peuvent utiliser la carte par dossier décrite plus haut. Redémarrez le processus MCP après avoir mis à jour les binaires. Pour l’ouverture automatique, installez `vaultcenter` et `vaultcenter-desktop` de la même version dans le même dossier de confiance.
- **Claude Desktop** affiche la carte avec la configuration `mcpServers` et le sélecteur Linux ci-dessus. Sous Linux, le fichier est `~/.config/Claude/claude_desktop_config.json`. Il peut contenir des secrets d’autres serveurs : modifiez-le vous-même et ne collez pas son contenu dans une conversation. Si le client redémarre la connexion, suivez les demandes précédentes directement dans VaultCenter.
- **ChatGPT Desktop et Codex** avec prise en charge des [plugins locaux](https://developers.openai.com/plugins/deploy/desktop-only) utilisent le paquet `vaultcenter-widget` de la page des versions, qui fournit la MCP App comme plugin. Il demande le projet via Zenity à chaque requête. Créez d’abord la carte dans `~/.config/vaultcenter/projects.json` avec la permission `0600` et vérifiez le paquet avec `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Rouvrez le client et vérifiez que le plugin est activé. S’il existe déjà un serveur par dossier, n’en choisissez qu’un seul pour envoyer chaque demande. Le paquet contient les binaires et les configurations publiques du plugin. Gardez la carte privée en dehors. Installez le nouveau paquet à chaque version. Pour générer le paquet à partir du code, compilez les deux exécutables selon le [guide de compilation](install.md#compilar) et exécutez `bash scripts/package-widget.sh` avec un nouveau dossier, en dehors du dépôt.

## Connecter un projet local {#conectar-um-projeto-local}

Enregistrez le projet et l’environnement dans l’application ou exécutez `vaultcenter -p editor -e dev init` dans le dossier du projet. Configurez le client MCP avec le chemin absolu du binaire installé. L’exemple utilise le coffre local par défaut, sans accès à une tâche.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Utilisez le même utilisateur et le même répertoire de données que l’application. Pour un espace AWS déjà enregistré, ajoutez `"-w", "equipe"` avant `"-p"`. Créez une configuration par projet et par environnement.

## Approuver une demande {#aprovar-um-pedido}

Par exemple, demandez à l’IA de générer `JWT_SECRET` via VaultCenter et d’attendre votre approbation. Pour un identifiant émis par un autre service, demandez-lui de solliciter l’enregistrement de la variable par son nom.

1. L’IA reçoit un identifiant, l’état de la demande et une échéance en secondes Unix. La demande peut arriver quand l’application est fermée.
2. Ouvrez l’espace correspondant dans l’application, allez dans **Demandes de l’IA** et vérifiez l’action, le projet, le dossier, l’environnement et les liens. Pour refuser, utilisez **Refuser**.
3. Pour enregistrer un identifiant externe, saisissez la valeur dans le champ protégé de l’application. Pour importer, choisissez un fichier dans le projet et sélectionnez les variables dans l’aperçu. Pour lier, choisissez une clé existante ou vérifiez la référence suggérée.
4. Vérifiez la destination et confirmez l’approbation avec votre mot de passe et la boîte de dialogue du système. L’IA peut consulter le reçu par l’identifiant. Seule la consultation d’une demande approuvée dans une session de projet fixe inclut les noms et chemins des liens autorisés.

| Outil | Exemple d’entrée | Effet après approbation |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Génère 32 octets aléatoires dans VaultCenter, les enregistre sous forme de 64 caractères hexadécimaux et lie la variable. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Enregistre et lie la valeur que vous avez saisie dans l’application. |
| `vaultcenter_import` | `{}` | Importe et lie la sélection faite dans l’application. L’agent n’indique pas le chemin du fichier et ne reçoit pas l’aperçu. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Lie une clé du même espace. L’IA peut suggérer une référence connue, par exemple `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Consulte la demande dans le même espace, projet et environnement. N’approuve ni ne renouvelle la demande. |

Pour générer, enregistrer ou lier une clé, choisissez un nom de variable encore libre dans l’environnement. L’importation conserve les liens existants et permet de réutiliser des références ayant la même valeur. Dans le coffre local, l’aperçu compare jusqu’à 60 clés pour suggérer des doublons. Dans l’espace AWS, l’aperçu ne parcourt pas le coffre à la recherche de valeurs identiques.

Sur l’écran ci-dessous, la première variable réutilise une clé existante, la deuxième crée une clé et la troisième reste hors de l’importation. Le client MCP ne reçoit les deux liens choisis qu’après l’approbation.

![Aperçu de l’importation dans l’application avec un projet fictif et des valeurs masquées](../assets/images/pedidos-da-ia.png)

La demande peut être en attente (`pending`), en cours (`processing`), approuvée (`approved`), refusée (`rejected`), expirée (`expired`), obsolète (`stale`) ou en échec (`failed`). Les demandes en attente expirent au bout de 15 minutes. La limite est de 50 demandes ouvertes par espace. Le reçu reste disponible jusqu’à 24 heures après la création. En cas d’échec, vérifiez le coffre avant de répéter l’opération.

Modifier les liens révoque les autorisations de commandes de cet environnement. Redémarrez le serveur MCP pour travailler avec la nouvelle révision. L’ancienne session peut encore consulter le reçu par l’identifiant. Les demandes ne permettent pas de lire des valeurs, d’approuver, de lister des clés, de choisir des fichiers ou d’écrire des valeurs reçues par le protocole.

## Tester avec des données fictives {#testar-com-dados-ficticios}

Installez la [CLI](cli.md), exécutez `vaultcenter demo` une fois et enregistrez un serveur local dans le client MCP. L’exemple ci-dessous utilise le format des clients dotés de la section `mcpServers`. Utilisez le chemin absolu de l’installation de confiance du binaire.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Demandez à l’agent d’appeler `vaultcenter_status`. La démonstration commence avec une variable. Exécutez `vaultcenter -w demo save /demo/shared/openai --expected-version 1` dans un nouveau profil de démonstration pour simuler un remplacement. Le diagnostic suivant repère la référence obsolète. `vaultcenter_run` met à jour la version synthétique. Les cinq outils de la file d’approbation n’apparaissent que dans les espaces locaux ou AWS.

## Autres outils {#outras-ferramentas}

| Outil | Entrée | Effet |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Renvoie `ok`, la quantité et les noms des variables absentes ou obsolètes. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Enregistre une demande nominative dans l’activité locale. N’accorde aucun accès et n’envoie aucun message. |
| `vaultcenter_run` | `{}` | N’apparaît que s’il existe une tâche fixe dans la configuration. Renvoie un succès ou un échec, sans la sortie du processus. |

Utilisez des identifiants comme `MODEL_KEY` dans les demandes. L’ancien outil `vaultcenter_request_access` ne crée qu’un enregistrement dans l’activité. Pour demander une modification avec approbation dans l’application, utilisez les outils de la file.

## Lier une tâche {#vincular-uma-tarefa}

Choisissez un programme de durée limitée, sans entrée interactive. Vérifiez le dépôt, l’exécutable, les scripts et les dépendances. La commande reçoit les valeurs dans l’environnement, de même que tout processus enfant qui les hérite. Elle pourra encore accéder aux fichiers et au réseau selon les permissions du système d’exploitation.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Ensuite, utilisez les mêmes arguments dans la configuration du serveur.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

À chaque exécution, le noyau vérifie la révision du projet, l’identité du dossier, l’exécutable et son SHA-256, les arguments, les variables et l’échéance. L’approbation vaut 60 minutes par défaut. Définissez un intervalle de 1 à 1440 avec `approve --ttl-minutes 15 -- ...`. Le verrouillage de la fenêtre n’annule pas une autorisation en vigueur. Le serveur fige la révision au démarrage. Si les liens changent, redémarrez MCP et vérifiez les permissions.

Le processus démarre avec un environnement propre, uniquement les variables autorisées et, sous Unix, un `PATH` fixe. Le mode agent refuse les variables de contrôle, supprime les trois flux du processus et limite l’exécution à cinq minutes. L’agent ne reçoit que le résultat. L’opération est enregistrée dans le catalogue local.

Pour empêcher de nouvelles exécutions, lancez `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Révoquer n’arrête pas un processus qui a déjà reçu les variables. Modifier les liens invalide aussi les approbations précédentes.

## Frontière de confiance {#fronteira-de-confianca}

- Configurez le serveur dans un emplacement contrôlé par le propriétaire, en dehors des dépôts tiers. Utilisez un processus par environnement et une identité AWS à l’accès minimal.
- Si l’agent dispose aussi d’un accès sans restriction au terminal, au profil AWS ou aux fichiers de l’utilisateur, il pourra agir en dehors des limites du protocole. Isolez l’agent de l’utilisateur qui conserve les identifiants chaque fois que c’est le risque.
- Utilisez `vaultcenter_run` uniquement avec des tâches de confiance. Le serveur traite une requête à la fois et attend la fin de la tâche ou la limite de cinq minutes.
- La communication utilise un message JSON-RPC par ligne, avec une limite de 64 Kio par message reçu. Le client commence par `initialize` et `notifications/initialized`. Le serveur n’ouvre aucun port réseau.
