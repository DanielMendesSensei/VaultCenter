# Dépannage

Problèmes courants, ce qu’ils signifient et ce qu’il faut faire. Si votre cas ne figure pas ici, ouvrez une [issue sur GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) avec des données fictives. Pour les failles de sécurité, utilisez le [canal privé](security.md#comunicar-problemas).

## Trousseau indisponible {#chaveiro-indisponivel}

Le coffre local conserve la clé de chiffrement dans le trousseau du système. Sous Linux, cela exige une session graphique avec Secret Service, comme GNOME Keyring.

1. Vérifiez que vous êtes connecté par la session graphique, et pas seulement par SSH.
2. Déverrouillez le trousseau et réessayez.
3. Si l’entrée du trousseau a disparu, n’effacez pas le catalogue et ne réinstallez pas l’application : cela ne récupère pas la clé. Conservez l’ancien dossier et restaurez une sauvegarde dans une installation séparée, comme le montre le [guide du coffre local](local-vault.md#recuperar-em-outro-computador).

## L’application ne s’ouvre pas : version de glibc {#o-app-nao-abre-versao-da-glibc}

Les builds publiés exigent glibc 2.39 ou plus récente. Les distributions plus anciennes affichent une erreur contenant `GLIBC_2.39 not found`. Mettez la distribution à jour ou [compilez depuis le code source](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Les paquets RPM et DEB placent la CLI dans `/usr/lib/vaultcenter/bin`, hors du `PATH`. Créez un lien dans `~/.local/bin`, comme le montre l’[installation](install.md#instalar).

## L’agent ne voit pas les outils de VaultCenter {#o-agente-nao-ve-as-ferramentas}

Avec la carte privée des projets, le serveur MCP ne propose des outils que si le processus démarre dans un dossier enregistré. En dehors de la carte, il reste sans outils, volontairement.

- Vérifiez que le client a ouvert la session dans le dossier du projet.
- Vérifiez que le dossier figure dans `~/.config/vaultcenter/projects.json`.
- Après avoir modifié des liens, redémarrez la session MCP. L’ancienne session conserve la révision précédente.

Les détails se trouvent dans [Agents et MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## La demande de l’IA a disparu {#o-pedido-da-ia-sumiu}

Les demandes en attente expirent au bout de 15 minutes. Demandez de nouveau à l’agent et ouvrez **Demandes de l’IA** dans le coffre correspondant. Si la carte de vérification n’apparaît pas dans le chat, utilisez **Coffre local → Demandes de l’IA → Vérifier le lot**.

## La carte s’affiche sans boutons {#o-cartao-aparece-sem-botoes}

Dans les versions 0.6.0 et 0.7.0, la carte de la MCP App reste figée sur « Review in VaultCenter », sans **Vérifier sur cet ordinateur**. Le client bloque le script de la carte parce que son empreinte dans la politique de sécurité (CSP) de la carte était périmée dans ces versions. La version 0.7.1 corrige le défaut : mettez VaultCenter à jour et redémarrez le client d’IA. En attendant la mise à jour, la demande reste valide : ouvrez **Coffre local → Demandes de l’IA** dans l’application et approuvez-la depuis là.

## Le sélecteur de projet n’apparaît pas {#o-seletor-de-projeto-nao-aparece}

Le mode `--choose-project`, utilisé avec les clients sans dossier fixe comme Claude Desktop, ouvre le sélecteur via Zenity. Installez Zenity et vérifiez que le client s’exécute dans votre session graphique.

## `doctor` se termine avec le code 2 {#doctor-termina-com-codigo-2}

Le diagnostic utilise trois codes de sortie :

| Code | Signification |
| --- | --- |
| `0` | Tout est à jour. |
| `2` | Il manque un nom ou un programme s’est exécuté avec une ancienne version. Redémarrez le programme ou vérifiez les liens. |
| `1` | La requête a échoué, par exemple à cause d’une session AWS expirée. |

## L’exécution a été refusée {#a-execucao-foi-recusada}

Une autorisation tombe quand le dossier, un lien ou l’exécutable change. Le noyau compare le SHA-256 de l’exécutable à chaque exécution : une mise à jour du programme demande donc aussi une nouvelle approbation. Vérifiez la commande et autorisez de nouveau.

En dehors d’un terminal interactif, l’exécution se fait en mode restreint : sans entrée ni sortie, avec une limite de cinq minutes.

## La session AWS a expiré {#a-sessao-aws-expirou}

Renouvelez la connexion du profil avec `aws sso login --profile <perfil>` ou `aws login --profile <perfil>` et réessayez. Les profils qui dépendent de `credential_process` ne sont pas pris en charge, pas plus que les régions de Chine. Voir [AWS Parameter Store](aws.md#perfis).

## L’importation a refusé une valeur {#a-importacao-recusou-um-valor}

L’importation ne remplace pas une valeur différente déjà enregistrée à la destination. Choisissez un autre chemin ou vérifiez laquelle des deux est la bonne avant d’écrire une nouvelle version. Si une panne réseau interrompt plusieurs créations dans AWS, vérifiez `list` et `audit` avant de répéter.

## Une traduction semble incorrecte {#uma-traducao-parece-errada}

Les traductions de l’application et de cette documentation ont été réalisées avec l’IA et n’ont pas encore été relues par des locuteurs natifs. Dans les boîtes de dialogue de l’application, le bouton **English** affiche le texte de référence. Avant d’approuver quoi que ce soit, vérifiez le dossier, l’environnement, l’action et la destination. Les corrections sont bienvenues ; voir [Langues](languages.md#como-contribuir).
