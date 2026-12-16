---
title: Temporäre AWS-Sitzungen
---

# Temporäre AWS-Sitzungen für eine lokale Aufgabe

`vaultcenter-session` übergibt temporäre Zugangsdaten an ein Programm, das der Eigentümer des Tresors auswählt. Es verwendet das Profil, das Konto und die Region eines [bereits verbundenen AWS-Arbeitsbereichs](aws.md). Es arbeitet über das Terminal, ohne Ausführungswerkzeug im MCP und ohne einen Schlüssel im Tresor, in SSM oder in einer `.env`-Datei anzulegen.

## Wann es sich eignet {#quando-usar}

Verwenden Sie es für eine kurze Aufgabe, deren Ergebnis sich am Exitcode oder an der erwarteten Wirkung auf den Dienst überprüfen lässt. Das Programm läuft im aktuellen Ordner, ohne Standardeingabe, Standardausgabe oder Fehlerausgabe. VaultCenter meldet den Exitcode. Verwenden Sie es nicht mit Diensten, die dauerhaft laufen müssen oder ein interaktives Terminal öffnen.

Kompilieren Sie mit `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Die Beispiele verwenden fiktive Namen. Ersetzen Sie den Arbeitsbereich, die Rolle und den Pfad durch das installierte Programm.

### Eine Rolle für 15 Minuten übernehmen {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Die Rolle muss im Konto des Arbeitsbereichs existieren und dem Principal des Profils erlauben, sie zu übernehmen. Wählen Sie eine Rolle mit den minimalen Berechtigungen für die Aufgabe. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) stellt nach der Genehmigung eine neue Sitzung aus. Bei diesem Befehl beträgt der Standard 15 Minuten und das Limit 60. Dauerhafte Zugangsdaten des Profils können die Anfrage an STS signieren, werden aber nie an das Programm übergeben. Es werden weder Rollen angelegt noch IAM-Richtlinien geändert.

### Die Restzeit einer Profilsitzung wiederverwenden {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Ohne `--role-arn` muss das Profil temporäre Zugangsdaten mit Token, bekanntem Ablaufdatum und einer verbleibenden Gültigkeit zwischen 30 Sekunden und 60 Minuten liefern. Dauert die SSO-Sitzung länger, verwenden Sie eine Rolle mit kürzerer Dauer. Der Befehl öffnet weder den Browser noch erneuert er die Anmeldung interaktiv noch akzeptiert er dauerhafte Zugangsdaten als Alternative.

## Was Sie vor dem Genehmigen prüfen sollten {#o-que-conferir-antes-de-aprovar}

1. Prüfen Sie das Konto, das Profil, die Region, die Rolle oder den Sitzungsmodus, den Ordner, die ausführbare Datei, den SHA-256 und die Argumente. Geben Sie keine Geheimnisse in den Argumenten an. Sie erscheinen in der Prüfung und können im Verlauf des Terminals gespeichert werden.
2. Geben Sie `EXECUTAR` und das lokale Passwort von VaultCenter ein. Die Prüfung läuft nach fünf Minuten ab und gilt einmal. Das Programm wird vor dem Start erneut geprüft. Eine neue Ausführung erfordert eine weitere Autorisierung.
3. Prüfen Sie den Exitcode. Das Ereignis `awsSession` hält nach dem Versuch den Arbeitsbereich, die Region, die Uhrzeit und das Ergebnis fest, ohne die Argumente oder die Werte der Zugangsdaten.

Der Client fragt [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) ab, um das Konto der Quelle zu bestätigen. Bei einer Rolle prüft er außerdem die Identität der neuen Sitzung mit den ausgestellten Zugangsdaten. Ein anderes Konto, eine abweichende Rolle, ein fehlendes Token, ein dauerhafter Schlüssel, ein unbekanntes Ablaufdatum oder eine Dauer außerhalb des Bereichs brechen den Vorgang ab.

Das Programm erhält `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` und `AWS_DEFAULT_REGION` in einer sauberen Umgebung. Die Abfrage von EC2-Metadaten und das Überschreiben von Endpunkten per Konfiguration sind deaktiviert. Das Quellprofil und andere Schlüssel des Tresors werden nicht injiziert. Der Starter begrenzt das Warten auf die verbleibende Frist der Sitzung und versucht, die Aufgabe beim Erreichen dieser Grenze zu beenden. Das tatsächliche Ablaufen setzt AWS durch.

**Das Programm und seine Nachfahren können die Zugangsdaten verwenden oder kopieren.** Führen Sie nur vertrauenswürdigen Code aus. Die Prüfung der ausführbaren Datei erfasst weder Abhängigkeiten noch als Argumente übergebene Skripte noch Zugriffe des Programms selbst. Das SSM-Präfix des Arbeitsbereichs beschränkt die Vorgänge von VaultCenter, nicht die Berechtigungen der Sitzung in IAM. Das Beenden der Aufgabe widerruft die Sitzung in AWS nicht. Die Zugangsdaten können bis zum Ablauf gültig bleiben.

## Amazon Bedrock {#amazon-bedrock}

Ein Programm, das ein AWS-SDK mit SigV4-Authentifizierung verwendet, kann die obige Sitzung nutzen, sofern die Rolle den Vorgang und das Modell erlaubt. Ein Client, der `AWS_BEARER_TOKEN_BEDROCK` verlangt, braucht ein anderes Format. AWS bietet einen [offiziellen Generator für kurzlebige Bedrock-Tokens](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) für Python, JavaScript und Java. Ein kompatibler Verbraucher kann den Generator im Arbeitsspeicher aus der temporären Sitzung aufrufen. Das Token erbt die Berechtigungen des Principals und läuft spätestens mit der Ursprungssitzung ab. VaultCenter wandelt den dauerhaften Bedrock-Schlüssel nicht um und speichert das erzeugte Token nicht.
