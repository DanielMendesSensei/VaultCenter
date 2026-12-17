---
title: Rotation et alertes
---

# Rotation et alertes dans le coffre local

La mise à jour conserve les clés existantes. **Aucun remplacement automatique n’est activé.** VaultCenter affiche l’âge des clés locales et vous permet de choisir une politique pour chaque référence. Une connexion à Parameter Store ne donne pas, à elle seule, l’autorisation d’émettre ou de révoquer des identifiants.

## Suivre les échéances {#acompanhar-vencimentos}

1. Ouvrez **Coffre local → Clés → Rotation et alertes** sur la clé voulue. Vérifiez le chemin, la version et les applications liées.
2. Activez la planification et utilisez le rappel pour les identifiants émis par des services externes. Définissez un intervalle de 1 à 365 jours et un préavis inférieur à l’intervalle. Vous pouvez aussi indiquer l’échéance de la version actuelle chez le fournisseur.
3. Vérifiez le récapitulatif, saisissez le mot de passe local et approuvez la confirmation native. L’historique de la politique affiche les 50 événements les plus récents avec la date, le résultat et les versions. L’historique des valeurs est séparé.

Le prochain avertissement retient la première échéance atteinte entre l’âge de la version locale et la date indiquée. Le calcul de l’âge part de l’écriture locale, qui peut être postérieure à l’émission. L’échéance indiquée est valable jusqu’à la fin de la journée dans le fuseau local et cesse de l’être quand la version change. N’attendez pas le dernier jour pour remplacer un identifiant qui peut expirer plus tôt. L’écran signale aussi les références sans politique à partir de 83 jours, avec une révision à 90 jours. C’est un avertissement d’âge, sans suppression ni modification de valeurs.

## Générer un secret à usage interne {#gerar-um-segredo-de-uso-interno}

Utilisez **Générer un nouveau secret interne** uniquement si tous les côtés de l’intégration lisent la même référence et si vous pouvez les redémarrer de façon coordonnée. Le dernier composant du chemin doit être `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` ou `landing_bff_service_token`. Le nom n’est qu’un filtre initial. Vérifiez la finalité et le format exigé par le programme.

L’option génère 32 octets aléatoires représentés par 64 caractères hexadécimaux. Le coffre authentifie la version actuelle, écrit la candidate, la relit et compare la valeur dans la même transaction. Une erreur annule l’écriture. Le récapitulatif inclut les projets, environnements et variables liés. Un changement de version ou de liens exige un nouveau récapitulatif. Pour avancer la rotation, utilisez **Effectuer la rotation maintenant** sur une politique de génération déjà approuvée.

**Redémarrez les consommateurs.** Les processus existants gardent l’ancien environnement. La vérification locale protège l’écriture, mais ne teste pas les services externes. Évitez d’automatiser une intégration qui ne tolère pas une transition entre versions. Pour les JWT, le chiffrement de données, les webhooks, les bases de données et les mots de passe tiers, utilisez des rappels et la procédure de l’émetteur.

## OpenAI avec un compte de service {#openai-com-conta-de-servico}

Cette intégration est facultative et exige un compte de service dédié dans un projet OpenAI. Préférez la [fédération d’identité](https://developers.openai.com/api/docs/guides/workload-identity-federation) quand votre environnement peut se passer d’un identifiant administratif permanent. VaultCenter 0.7.0 utilise l’[Admin API](https://developers.openai.com/api/docs/guides/api-keys) pour créer une nouvelle référence. Il n’adopte pas les clés personnelles ou déjà existantes. Vérifiez les permissions de l’organisation et les limites de validité avant d’activer.

L’exemple utilise des identifiants fictifs et n’accorde que la lecture des modèles. Pour une application réelle, vérifiez les portées nécessaires et répétez `--scope` pour chaque permission supplémentaire. Le rôle du compte et la clé doivent autoriser `api.model.read`. Ne placez jamais l’identifiant administratif dans les arguments, les fichiers du projet ou le chat.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Vérifiez le plan dans le terminal local. L’approbation avec `ATIVAR` et le mot de passe du coffre autorise immédiatement la première émission et les remplacements suivants. Saisissez la clé administrative uniquement dans le champ masqué. Elle reste chiffrée sur cette installation et en dehors des liens, de MCP et de la sauvegarde portable.
2. Le client exige la confirmation de la durée de validité, vérifie le projet, le titulaire et l’état, puis teste l’authentification en listant les modèles. Cette requête n’exécute aucune inférence. Le fournisseur peut omettre les portées dans la réponse. Vérifiez aussi les permissions dans le tableau de bord avant de modifier une politique d’accès.
3. Liez `/local/managed/openai/exemplo` dans l’application. Testez une commande autorisée dans chaque projet et chaque environnement qui exerce réellement l’intégration. Dans le lanceur local, utilisez une vérification qui reçoit tous les liens. Le premier cycle attend au moins un lien et des enregistrements de succès avec la version actuelle.
4. À l’échéance, VaultCenter émet, valide et enregistre une autre version. La précédente reste en attente. Redémarrez les autres processus avant de terminer les vérifications. **Une commande avec code de sortie zéro par projet et par environnement ne prouve pas que tous les processus ont migré.** Une nouvelle vérification de l’authentification et des liens précède la révocation exclusive de l’ancienne clé générée par VaultCenter.
5. L’échéance chez le fournisseur continue de s’appliquer si l’ordinateur reste éteint, si le réseau tombe, si le trousseau est verrouillé ou si un consommateur reste en attente. Choisissez une durée de validité supérieure à l’intervalle, avec une marge suffisante pour les tests. Aucune autre émission n’aura lieu tant que le remplacement précédent est en attente.

### Interrompre ou rapprocher après un échec {#interromper-ou-reconciliar-uma-falha}

Si le fournisseur ne confirme pas une émission ou une suppression, l’automatisation interrompt les nouvelles tentatives de cette opération. Vérifiez dans le tableau de bord le compte de service et le nom `VaultCenter-<alias>-v<N>`. Une réponse incomplète peut signifier qu’une clé a été créée. Identifiez quelle version est utilisée avant de retirer des identifiants. Ne répétez jamais une émission à l’aveugle.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

La désactivation exige une confirmation et le mot de passe. Elle supprime l’autorisation administrative locale et conserve les clés déjà émises. Pour redémarrer après la désactivation, vérifiez le fournisseur, utilisez un autre alias et migrez les liens. Après la récupération d’une sauvegarde sur une autre installation, l’historique chiffré reste disponible sans importer les politiques ni les autorisations de la machine précédente.

## Quand le planificateur s’exécute {#quando-o-agendador-roda}

Quand le bureau est ouvert, le planificateur consulte les politiques au démarrage puis toutes les 15 minutes. La fenêtre peut être verrouillée. Le trousseau de la session doit être disponible. Fermer l’application interrompt ce planificateur. Sous Linux, le timer utilisateur facultatif vérifie toutes les heures, y compris quand le bureau est fermé. Aucun timer n’est installé ni activé par la mise à jour.

La commande `vaultcenter-rotate tick --notify` traite les actions autorisées déjà échues. **Elle peut effectuer de vrais remplacements.** La sortie ne contient que des compteurs. Les notifications facultatives utilisent `/usr/bin/notify-send`. Les deux modes d’exécution utilisent le même verrou pour éviter les cycles simultanés.

Pour installer le timer facultatif avec les fichiers du paquet RPM ou DEB, vérifiez le contenu des unités avant de les activer. Dans le paquet portable, remplacez la première ligne par le dossier extrait. S’il existe déjà un exécutable du même nom dans `~/.local/bin`, vérifiez son origine avant de le remplacer.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Pour arrêter le timer, exécutez `systemctl --user disable --now vaultcenter-rotate.timer`. Désactivez aussi la politique de chaque clé pour interrompre l’exécution par le bureau. Le timer distribué suppose le dossier de données par défaut sous Linux.

Voir aussi les [sessions AWS temporaires](temporary-sessions.md), les [capacités par fournisseur](providers.md) et les [limites de sécurité](security.md).
