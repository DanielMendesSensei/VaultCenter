# Konzepte

VaultCenter trennt drei Dinge, die in einer `.env` meist vermischt sind: den geheimen Wert, den Namen, den jedes Programm erwartet, und die Erlaubnis, den Wert zu verwenden. Diese Seite erklärt die Begriffe, die in der App, in der CLI und im MCP vorkommen.

## Tresor {#cofre}

Ein Tresor (in der CLI ein Arbeitsbereich, gewählt mit `-w`) ist der Ort, an dem die Schlüssel liegen. Es gibt drei Arten:

| Tresor | Wo die Werte liegen | Wann verwenden |
| --- | --- | --- |
| **Lokaler Tresor** | In der Datei `local.sqlite3` auf diesem Computer, verschlüsselt mit einem Schlüssel aus dem Systemschlüsselbund | Standard. Funktioniert offline. Pfade beginnen mit `/local/`. |
| **AWS-Konto** | Im AWS Systems Manager Parameter Store, als `SecureString` | Zum Teilen von Schlüsseln mit einem Team. Jeder AWS-Tresor ist an ein Profil, ein Konto, eine Region und ein Präfix gebunden. |
| **Demo** | Nirgends: Die Werte sind synthetisch | Um die App ohne Zugangsdaten kennenzulernen. |

In der CLI wählt das Weglassen von `-w` immer den lokalen Tresor. Das aktuelle Verzeichnis wählt nie von selbst ein AWS-Konto.

## Schlüssel und Version {#chave-e-versao}

Ein Schlüssel ist ein geheimer Wert, der unter einem Pfad gespeichert ist, etwa `/local/shared/model` oder `/equipe/dev/shared/model`. Jedes Speichern erzeugt eine neue Version (`v1`, `v2` ...). Der Verlauf bewahrt die früheren Versionen auf, und eine Wiederherstellung kopiert eine alte Version als neue Version, ohne etwas zu löschen.

Das Ändern des Werts in VaultCenter stellt die Zugangsdaten beim ursprünglichen Dienst weder aus noch widerruft es sie. Das hängt vom Anbieter ab, siehe [Anbieter](providers.md).

## Projekt, Umgebung und Verknüpfung {#projeto-ambiente-e-vinculo}

- Ein **Projekt** ist ein registrierter Ordner mit einem Namen, etwa `editor`.
- Eine **Umgebung** trennt Konfigurationen desselben Projekts, etwa `dev` und `prod`. Der Standard ist `dev`.
- Eine **Verknüpfung** ordnet den Namen einer Variable dem Pfad eines Schlüssels zu, zum Beispiel `MODEL_KEY=/local/shared/model`.

Mehrere Projekte können unter verschiedenen Namen auf denselben Schlüssel verweisen. Ändert sich der Schlüssel, erhalten alle bei der nächsten Ausführung die neue Version, und die Diagnose zeigt, wer noch mit der vorherigen gelaufen ist.

## Autorisierung {#autorizacao}

Eine Autorisierung gibt einen genau bestimmten Befehl (ausführbare Datei, Argumente und Ordner) dafür frei, die Werte eines Projekts und einer Umgebung zu erhalten. Sie ist befristet und verfällt, wenn sich Ordner, Verknüpfungen oder die ausführbare Datei ändern. Der Kern prüft vor jeder Ausführung den SHA-256 der ausführbaren Datei.

Es gibt drei voneinander unabhängige Autorisierungswege:

| Weg | Wer ihn nutzt | Wo er genehmigt wird |
| --- | --- | --- |
| CLI-Aufgaben | `vaultcenter run` | Passwort und Bestätigung im Terminal, 1 bis 1440 Minuten |
| Feste MCP-Aufgabe | Ein KI-Agent mit `vaultcenter_run` | Genehmigung derselben Aufgabe über die CLI |
| Lokale Programme | `vaultcenter-app` unter Linux | Prüfung im Terminal, standardmäßig 24 Stunden |

## KI-Anfragen {#pedidos-da-ia}

Ein über MCP verbundener Agent kann darum bitten, Schlüssel zu erzeugen, zu speichern, zu importieren oder zu verknüpfen. Die Anfrage landet in der Warteschlange **KI-Anfragen** der App und läuft nach 15 Minuten ab. Sie genehmigen mit dem lokalen Passwort und der Systembestätigung. Der Agent erhält nur das Ergebnis: genehmigte Namen und Pfade, niemals Werte. Siehe [Agenten und MCP](agents.md).

## Portables Backup und Manifest {#backup-portatil-e-manifesto}

- Das **portable Backup** (`.vcbackup`) enthält alle Versionen der lokalen Schlüssel, geschützt durch eine Wiederherstellungsphrase. Projekte, Verknüpfungen und Autorisierungen enthält es nicht.
- Das **Manifest** (`vault.toml`) enthält nur die Referenzen eines Projekts: Variablennamen und Pfade, ohne Werte. Es dient dazu, die Verknüpfungen auf einem anderen Rechner neu anzulegen.

## Wo die Daten liegen {#onde-ficam-os-dados}

- **Lokaler Tresor:** Jede Version liegt in `local.sqlite3`, der Wert ist mit XChaCha20-Poly1305 verschlüsselt. Der zufällige 256-Bit-Schlüssel liegt im Systemschlüsselbund.
- **AWS:** Die Parameter liegen im Parameter Store als `SecureString`. VaultCenter prüft das Konto über STS, bevor es auf SSM zugreift. Neue Parameter verwenden die Stufe Standard und den für Schreibvorgänge konfigurierten KMS-Schlüssel oder den SSM-Standard.
- **Auf diesem Computer:** SQLite speichert Profile nach Name, Konto, Region, Pfade, Verknüpfungen, beobachtete Versionen, Autorisierungen und Ereignisse. Der Verlauf umfasst bis zu 200 Ereignisse pro Tresor. Unter Linux ist der Standardordner `~/.local/share/vaultcenter`.
- **Das lokale Passwort** schützt das Fenster und die privilegierten Vorgänge im Terminal. Geltende Autorisierungen funktionieren bei gesperrtem Fenster weiter.

Ein autorisiertes Programm kann die Variablen, die es erhält, lesen und weitergeben. Der ausdrückliche Export erzeugt eine Klartextdatei. Die vollständigen Grenzen stehen im [Sicherheitsmodell](security.md).
