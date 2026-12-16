---
title: Terminal
---

# VaultCenter im Terminal

Die Binärdatei `vaultcenter` verwendet denselben Katalog, dasselbe Passwort und dieselben Verknüpfungen wie die Desktop-App. Ohne `-w` ist das Ziel der lokale Tresor. Bei geschützten Vorgängen wird das Passwort im Terminal ohne Echo gelesen. Bei der ersten geschützten Verwendung können Sie das Passwort einrichten. Metadaten und die Ausführung von Aufgaben mit geltender Autorisierung bleiben bei gesperrtem Fenster verfügbar.

Das vollständige Paket enthält zwei optionale Programme. Verwenden Sie [`vaultcenter-rotate`](rotation.md), um bereits genehmigte Richtlinien zu verarbeiten und ein OpenAI-Dienstkonto zu verwalten. Verwenden Sie [`vaultcenter-session`](temporary-sessions.md), um eine Aufgabe mit temporären AWS-Zugangsdaten zu autorisieren. In den RPM- und DEB-Paketen liegen diese Programme in `/usr/lib/vaultcenter/bin`.

## Lokaler Tresor {#cofre-local}

Führen Sie dies im Projektordner aus. Die Kopie enthält alle Versionen der lokalen Schlüssel. Wählen Sie eine neue Datei außerhalb des Projekts.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

Verwenden Sie bei einer Installation mit leerem Tresor `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Lesen Sie die [Wiederherstellungsanleitung](local-vault.md), bevor Sie den Computer wechseln.

## Testen ohne AWS-Konto {#teste-sem-conta-aws}

Installieren Sie die CLI im Stammverzeichnis des Repositorys mit Rust stable.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Das Profil `demo` speichert nur Versionen und fiktive Daten. Der Befehl `simular` aktualisiert die verwendete Version, ohne einen Prozess zu starten. Die Demo ignoriert die Eingabe von `save` und lehnt das Lesen und Exportieren von Geheimnisdateien ab.

Jeder Befehl akzeptiert `--help`. Verwenden Sie `--json` für eine JSON-Zeile pro Ergebnis. Die Standardumgebung ist `dev`. Wählen Sie AWS-Konten und die Demo ausdrücklich mit `-w` und das Projekt mit `-p`. Das aktuelle Verzeichnis bestimmt nie von selbst ein Konto.

## Ein Konto verbinden {#conectar-uma-conta}

Die folgenden Beispiele verwenden fiktive Namen. Richten Sie in der AWS CLI v2 ein Profil mit den minimalen Berechtigungen für Ihr Präfix ein. Verwenden Sie `--sso` mit IAM Identity Center. Lassen Sie diese Option weg, wenn das Profil `aws login` verwendet. Setzen Sie `ACCOUNT_ID` auf die 12 Ziffern des erwarteten Kontos und vergleichen Sie sie vor dem Verbinden mit dem Ergebnis von `identify`.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter validiert die Identität über STS und beschränkt die Referenzen auf das gewählte Präfix. Auch das AWS-Profil und die IAM-Richtlinie müssen diese Trennung einhalten. Verwenden Sie verschiedene Arbeitsbereiche für persönliche Konten, Unternehmen und Umgebungen, die unterschiedliche Zugriffsstufen erfordern.

## Einen Schlüssel erstellen und teilen {#criar-e-compartilhar-uma-chave}

Der Befehl `save` fragt den Wert ohne Echo ab. Geben Sie das Geheimnis nicht in den Argumenten an. Mit `--stdin` übergeben Sie den Wert direkt über einen privaten Kanal eines anderen Prozesses. Der Leser entfernt einen abschließenden Zeilenumbruch und akzeptiert bis zu 4096 Byte. Ein normales Erstellen schlägt fehl, wenn der Pfad bereits existiert.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Verwenden Sie `init` im Ordner jedes Projekts einmal pro Umgebung. Unten gilt der erste Block für den Ordner des Editors und der zweite für den des Indexers.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Die Anwendungen können für denselben Parameter unterschiedliche Namen verwenden. `bind` führt Referenzen zusammen. Um den Pfad einer bestehenden Verknüpfung zu ändern, prüfen Sie die Quelle und verwenden `bind --replace NOME=/caminho`. Um nur die lokale Verknüpfung zu entfernen, verwenden Sie `unbind NOME`. Eine Änderung von Ordner oder Verknüpfungen macht die Ausführungsautorisierungen dieser Umgebung ungültig.

Um bereits unter verschiedenen Pfaden gespeicherte Duplikate zu untersuchen, verwenden Sie `vaultcenter -w equipe compare --confirm`. Die Bestätigung erlaubt das entschlüsselte Lesen von bis zu 60 verknüpften Parametern in diesem Konto. Der Vergleich läuft im Arbeitsspeicher und liefert nur die Gruppen gleicher Pfade. Keine Referenz wird automatisch ausgetauscht.

## Importieren und exportieren {#importar-e-exportar}

Verwenden Sie im Projektstamm `scan`, um die Namen lokaler Dateien aufzulisten, und `import` ohne `--apply`, um die Vorschau zu lesen. Prüfen Sie die Namen, die Hinweise auf sensible Daten und die Duplikate. Die Einstufung nach Namen ist eine Hilfe für die Prüfung.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Der Leser akzeptiert reguläre UTF-8-Dateien bis 1 MiB mit bis zu 512 Variablen in den Formaten `.env`, `.env.sufixo` und `nome.env`. Der Import verlangt eine Datei innerhalb des Projekts. Es gibt weder Shell-Ausführung noch Variablenexpansion.
- Wiederholen Sie `--map`, um mehrere Variablen auszuwählen. Mit `--apply` liest die CLI die Datei erneut, prüft die Konsistenz dieses Lesevorgangs während des Schreibens und verwendet die Werte, die in diesem Durchlauf vorliegen. Eine frühere Vorschau reserviert die Dateiversion nicht.
- Ein gleicher Wert im Ziel kann wiederverwendet werden. Ein abweichender Wert verhindert den Import. Ein Netzwerkfehler mitten in mehreren Erstellungen kann einen Teil der Parameter in SSM zurücklassen. Prüfen Sie `list` und `audit`, bevor Sie wiederholen. Die Originaldatei bleibt unberührt.
- Exportieren Sie nur, wenn das Programm Daten auf der Festplatte verlangt. `vaultcenter -w equipe -p editor export .env.local --confirm` erstellt im Projektordner eine neue Klartextdatei, unter Unix mit dem Modus `0600`. Bestehende Dateien werden nicht ersetzt. Prüfen Sie die Verzeichnisberechtigungen und die Ausschlussregeln von Git.

## Autorisieren und ausführen {#autorizar-e-executar}

Prüfen Sie die ausführbare Datei, das Verzeichnis, die Skripte und die Abhängigkeiten. Verwenden Sie nach Möglichkeit einen absoluten Pfad. Das Genehmigen eines Paketmanagers gibt auch Zugriff auf den Code, den er startet. Die Argumente sind Teil der lokalen Registrierung und dürfen nie Geheimnisse enthalten.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

Die Genehmigung verlangt das Passwort und eine Bestätigung im Terminal. Sie gilt standardmäßig 60 Minuten, einstellbar von 1 bis 1440 Minuten. Der Aufruf muss den Befehl und die genauen Argumente nach `--` wiederholen. Der Kern prüft die Revision, den Ordner, die Verknüpfungen und den SHA-256 der ausführbaren Datei. Von einem Interpreter geladene Skripte und Abhängigkeiten bleiben in Ihrer Verantwortung.

Sind alle drei Datenströme mit einem interaktiven Terminal verbunden, erhält das Programm dieses Terminal. Ist einer der Ströme umgeleitet, gilt der eingeschränkte Modus der [Agenten](agents.md), ohne Ein- oder Ausgabe und mit einem Limit von fünf Minuten. Der Befehl `run` gibt den Exitcode des Programms zurück, wenn er zwischen 0 und 255 liegt.

## Den Schlüssel tauschen und die Verbraucher finden {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Verwenden Sie die tatsächlichen Nummern aus dem Verlauf. Eine Wiederherstellung erzeugt in SSM eine weitere Version. Der Dienst bietet keinen atomaren bedingten Austausch zwischen Prüfung und Schreiben. Konsultieren Sie bei einer Abweichung oder einem Fehler den Verlauf, bevor Sie wiederholen. Das Aktualisieren des Parameters erstellt oder widerruft die Zugangsdaten beim externen Anbieter nicht.

Die Diagnose vergleicht die verfügbaren Parameter mit der letzten von VaultCenter protokollierten Ausführung. Ein neuer Schlüssel erreicht das Programm erst beim nächsten Start. `doctor` endet mit 0, wenn alles aktuell ist, mit 2 bei fehlenden Namen oder alten Versionen und mit 1, wenn die Abfrage fehlschlägt.

## Nur Referenzen transportieren {#transportar-apenas-referencias}

Um im aktuellen Ordner eine neue `vault.toml` zu erstellen, führen Sie `vaultcenter -w equipe -p editor manifest write` aus. Das Manifest enthält die registrierten Umgebungen des Projekts. Bei einem Projekt mit nur einer Umgebung kann die Datei so aussehen.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Prüfen Sie die Sensibilität der Namen und Pfade, bevor Sie die Datei teilen. Sie enthält keine Werte, keine lokalen Ausführungspfade und keine Autorisierungen. Registrieren Sie auf einem anderen Rechner den Arbeitsbereich, wechseln Sie in den Projektordner und führen Sie die Prüfung durch.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

Die zweite Zeile ersetzt die lokalen Verknüpfungen **dieser Umgebung** durch die, die zu diesem Zeitpunkt in der Datei stehen. Kein Befehl liest das Manifest automatisch. Prüfen Sie die Aufgabe erneut, bevor Sie die Ausführung autorisieren.

## Befehlsreferenz {#referencia-de-comandos}

Optionen, die für alle Befehle gelten:

| Option | Wirkung |
| --- | --- |
| `-w`, `--workspace` | Wählt den Tresor. Ohne sie gilt der lokale Tresor. Für AWS und die Demo ist die Wahl immer ausdrücklich. |
| `-p`, `--project` | In VaultCenter registriertes Projekt. |
| `-e`, `--env` | Umgebung des Projekts. Der Standard ist `dev`. |
| `--json` | Eine JSON-Zeile pro Ergebnis, für Skripte. |

| Befehl | Was er tut |
| --- | --- |
| `demo` | Bereitet die isolierte Demo vor, ohne auf AWS zuzugreifen. |
| `profiles` | Listet die lokalen Profile der AWS CLI auf. |
| `login --profile P --region R [--sso]` | Öffnet die Authentifizierung des Profils im Browser. |
| `identify --profile P --region R` | Prüft über STS das Konto des Profils. |
| `workspaces` | Listet die registrierten Tresore auf. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Verbindet den Tresor aus `-w` nach Validierung der Sitzung mit einem Konto, einer Region und einem Präfix. |
| `list` | Listet nur die Metadaten der Schlüssel auf. |
| `compare --confirm` | Vergleicht im Arbeitsspeicher bis zu 60 verknüpfte Schlüssel und zeigt nur die doppelten Pfade. |
| `save CAMINHO [--expected-version N] [--stdin]` | Erstellt einen Schlüssel oder speichert eine neue Version. Liest den Wert ohne Echo. |
| `history CAMINHO` | Listet die Versionen ohne die Werte auf. |
| `restore CAMINHO --version N --expected-version M --confirm` | Kopiert eine alte Version als neue Version. |
| `projects` | Listet die Projekte und die Verknüpfungen auf. |
| `init` | Registriert den aktuellen Ordner für `-w`, `-p` und `-e`. |
| `bind NOME=/caminho... [--replace]` | Fügt Verknüpfungen hinzu. Änderungen widerrufen die Autorisierungen der Umgebung. |
| `unbind NOME...` | Entfernt die lokale Verknüpfung, ohne den Schlüssel zu löschen. |
| `manifest write` / `manifest apply [--confirm]` | Schreibt oder wendet die `vault.toml` des aktuellen Ordners an. |
| `scan` | Listet die `.env`-Dateien des aktuellen Ordners auf, ohne sie zu öffnen. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Zeigt die Importvorschau. Schreibt nur mit `--map` und `--apply`. |
| `doctor` | Zeigt fehlende Namen und alte Versionen. Endet mit 2, wenn etwas aussteht. |
| `export ARQUIVO --confirm` | Schreibt die Werte als Klartext in eine neue Datei mit eingeschränkter Berechtigung. |
| `backup ARQUIVO` | Erstellt eine verschlüsselte Kopie aller Versionen des lokalen Tresors. |
| `recover ARQUIVO` | Stellt eine Kopie in einem leeren lokalen Tresor wieder her. |
| `approve [--ttl-minutes N] -- COMANDO...` | Autorisiert einen genau bestimmten Befehl, 1 bis 1440 Minuten (standardmäßig 60). |
| `revoke -- COMANDO...` | Widerruft die Autorisierung eines genau bestimmten Befehls. |
| `run -- COMANDO...` | Führt eine autorisierte Aufgabe aus. |
| `audit` | Zeigt die lokalen Ereignisse ohne Werte. |
| `request NOME` | Trägt eine Anfrage in die lokale Aktivität ein, ohne Zugriff zu gewähren. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Startet den MCP-Server über stdio. Siehe [Agenten und MCP](agents.md). |

Jeder Befehl akzeptiert `--help` mit der vollständigen Beschreibung der Optionen.
