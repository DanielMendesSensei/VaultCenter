# Versions

VaultCenter suit le versionnement sémantique. Les paquets de chaque version publiée se trouvent sur la [page des versions de GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), avec le fichier `SHA256SUMS`. Les 0.7.3 et 0.7.2 sont sorties le 17/12/2026 et la 0.7.1 le 16/12/2026 ; les autres versions ci-dessous sont sorties le 15/12/2026.

## 0.7.3 {#0-7-3}

Révision des messages de l’application.

- Les messages de l’interface ont été révisés dans 20 langues. Certains mots avaient un autre sens, certaines phrases disaient le contraire de l’original et certains passages étaient rédigés dans la langue standard voisine au lieu de la variété concernée.
- Les pages de cette documentation suivent les nouveaux libellés dans 16 langues.

Les traductions n’ont pas encore été relues par des locuteurs natifs.

## 0.7.2 {#0-7-2}

Langues de l’application et de la MCP App.

- La carte de la MCP App s’affiche désormais dans les 50 langues de l’application. Elle suit la langue du client d’IA et s’écrit de droite à gauche dans les langues qui l’exigent.
- Les libellés de l’interface ont été corrigés dans 46 langues. Certains mots, issus de la traduction automatique, avaient un autre sens, et un même concept portait deux ou trois noms.
- L’exemple du champ Projet, la commande `aws login`, le fichier `desktop.phc` et le numéro de version ne sont plus traduits.

Les traductions n’ont pas encore été relues par des locuteurs natifs. La carte est fournie dans `vaultcenter`. Après la mise à jour, redémarrez le client d’IA pour que le processus MCP charge la nouvelle version.

## 0.7.1 {#0-7-1}

Correction de la MCP App.

- La carte de vérification refonctionne dans Claude et Codex. Dans les versions 0.6.0 et 0.7.0, le client bloquait le script de la carte parce que son empreinte dans la politique de sécurité (CSP) était périmée.
- La carte s’appelle désormais MCP App et suit le design system de l’application.
- Un nouveau test compare l’empreinte du script avec la CSP et avec la version publiée, pour que le défaut ne revienne pas.

La carte est fournie dans `vaultcenter`. Après la mise à jour, redémarrez le client d’IA pour que le processus MCP charge la nouvelle version.

## 0.7.0 {#0-7-0}

Rotation et identifiants temporaires.

- Alertes d’échéance et historique par clé dans **Coffre local → Clés → Rotation et alertes**.
- Génération périodique de secrets internes compatibles, avec une politique approuvée par clé.
- Rotation facultative des nouvelles clés de comptes de service OpenAI.
- `vaultcenter-session` : sessions AWS STS de 15 à 60 minutes pour un programme approuvé dans le terminal.
- Matrice des [capacités par fournisseur](providers.md).

Les autorisations de rotation et de session exigent une confirmation locale, en dehors de MCP. Les clés importées restent soumises aux seuls rappels.

## 0.6.0 {#0-6-0}

Sauvegarde automatique sur S3.

- Service facultatif pour Linux qui envoie une nouvelle copie chiffrée à chaque modification du coffre.
- L’installateur du service est désormais fourni dans le RPM, le DEB et le paquet complet.
- Correction : les chemins longs ne débordent plus des lignes de clés et de projets.

## 0.5.0 {#0-5-0}

Vérification par le chat et par lot.

- Carte MCP App qui ouvre la vérification dans l’application et suit l’état et l’échéance de la demande, sans afficher de valeurs.
- Vérification par lot de jusqu’à 20 projets de développement avec un seul mot de passe et une seule confirmation.
- `vaultcenter-app` : autorisation de programmes locaux sous Linux, séparée de MCP.

## 0.4.0 {#0-4-0}

Langues et projets par dossier.

- Interface en 50 langues, avec changement sans réseau.
- **Paramètres → À propos de VaultCenter**, avec la version, la licence et le code source.
- Carte privée des projets pour utiliser le même client MCP dans plusieurs dossiers, avec un enregistrement approuvé dans l’application.

## 0.3.0 {#0-3-0}

Demandes de l’IA.

- File **Demandes de l’IA** : l’agent demande de générer, enregistrer, importer ou lier, et vous approuvez avec votre mot de passe et la confirmation du système.
- Les demandes expirent au bout de 15 minutes. Modifier les liens révoque les autorisations de cet environnement.

## 0.2.0 {#0-2-0}

Coffre local par défaut. Version interne, sans paquet publié.

- Coffre local chiffré avec une clé dans le trousseau du système. AWS devient facultatif.
- Sauvegarde portable protégée par une phrase de récupération.
- Les anciennes autorisations de programmes réels expirent lors de la migration.

## 0.1.0 {#0-1-0}

Première version : bureau en Rust et Tauri, CLI et serveur MCP pour organiser les secrets de projets dans AWS Parameter Store.
