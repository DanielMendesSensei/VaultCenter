---
title: Sicherheit
---

# Sicherheit von VaultCenter

VaultCenter hat keine unabhängige Sicherheitszertifizierung. Testen Sie die Wiederherstellung mit fiktiven Daten, bevor Sie dem Tresor vertrauen. Verwenden Sie für das optionale AWS eine Entwicklungsidentität mit minimalen Rechten und trennen Sie Konten, Umgebungen und Teams.

## Vertrauensgrenzen {#limites-de-confianca}

- Verwenden Sie Ihren eigenen Systembenutzer, die Bildschirmsperre, Festplattenverschlüsselung und eine temporäre AWS-Sitzung. Vermeiden Sie das Root-Konto. Die App vertraut dem Betriebssystem, den installierten Binärdateien, den AWS-Profilen und der Integrität des Projektordners.
- Oberfläche und Terminal verwenden denselben Argon2id-Prüfer mit zufälligem Salt und ein Passwort mit mindestens 12 Zeichen. Das Fenster sperrt sich nach fünf Minuten ohne Aktivität und begrenzt falsche Versuche. Die CLI verlangt für Schreibvorgänge, Genehmigungen, Vergleiche und Exporte eine interaktive Authentifizierung. Metadaten, Zugriffsanfragen und bereits autorisierte Ausführungen bleiben verfügbar. Das Sperren des Fensters widerruft diese Berechtigungen nicht.
- Im [lokalen Tresor](local-vault.md) bewahrt das System den Verschlüsselungsschlüssel auf. Eine andere Anwendung mit denselben Benutzerrechten kann Zugriff auf den Schlüsselbund, die Dateien oder die AWS-Sitzung haben. Trennen Sie bei nicht vertrauenswürdigen Agenten Benutzer und Zugangsdaten und beschränken Sie den Zugriff auf das Dateisystem. Das MCP-Protokoll und die reduzierte Umgebung des Prozesses sind keine Sandbox.
- Der Katalog enthält potenziell sensible Metadaten, darunter die genauen Argumente der Aufgaben. Geben Sie in Namen, Pfaden oder Argumenten niemals Tokens, Passwörter oder Umgebungswerte an. Schützen Sie auch Sicherungskopien und Manifeste.
- Der MCP-Server kann nur eine zuvor genehmigte feste Aufgabe ausführen. Hat der Agent unabhängigen Zugriff auf das Terminal, das AWS-Profil oder die Dateien des Benutzers, bleiben diese Zugriffe außerhalb von MCP bestehen.
- Unter Linux hat der [optionale Starter für lokale Programme](local-apps.md) eigene Genehmigungen, standardmäßig 24 Stunden oder bis zum Widerruf auf ausdrückliche Entscheidung des Eigentümers. Sie aktivieren keine MCP-Werkzeuge. Ein Prozess desselben Kontos kann ein genehmigtes Profil aufrufen. Adapter, die Argumente erhalten, müssen sie validieren, bevor sie die Anwendung starten. Die fixierten Dateien werden vor der Ausführung nach Pfad und Hash geprüft, ohne Garantie für Unveränderlichkeit zwischen der Prüfung und dem Öffnen durch den Interpreter.
- Jede Autorisierung bezeichnet den Tresor, die Projektrevision, die Umgebung, die Verknüpfungen, den Ordner, das Programm samt SHA-256 und die Argumente. Der Kern verwirft Bestätigungen, die geändert, wiederholt oder älter als fünf Minuten sind. Die Berechtigungen gelten 1 bis 1440 Minuten, standardmäßig 60. Das Ändern eines Schlüssels behält die Verknüpfung bei und erlaubt der Aufgabe, bei der nächsten Ausführung die neue Version zu lesen. Das Ändern von Ordner oder Verknüpfungen macht die Genehmigung ungültig.
- Die Prüfung der ausführbaren Datei deckt nicht alles ab, was sie lädt. Prüfen Sie Skripte, Projektcode, Bibliotheken und Abhängigkeiten. Das Programm und seine Kindprozesse können die Werte weitergeben. Das Widerrufen einer Aufgabe blockiert neue Ausführungen, nimmt aber bereits übergebene Werte nicht zurück. Unter Linux werden ELF-Binärdateien über den geprüften Deskriptor gestartet. Skripte hängen weiterhin von der Integrität des Pfads ab.
- Die Demo ist vor dem Entsperren verfügbar. Verwenden Sie darin keine Namen oder anderen privaten Daten.

## Rotation und temporäre Sitzungen {#rotacao-e-sessoes-temporarias}

Die [Rotation](rotation.md) läuft bei gesperrtem Fenster weiter, wenn eine Autorisierung und Zugriff auf den Schlüsselbund vorliegen. Der Tresor authentifiziert die Richtlinie, die Version und, bei internen Geheimnissen, die genehmigte Menge an Verknüpfungen. Ein zulässiger Name belegt nicht, dass die Anwendung einen Tausch akzeptiert. Planen Sie ein, alle Verbraucher neu zu starten. Das lokale Alter wird ab dem letzten Schreiben im Tresor berechnet, das nach der ursprünglichen Ausstellung liegen kann.

Die optionale Integration mit OpenAI bewahrt administrative Zugangsdaten verschlüsselt außerhalb der Projektversionen und des portablen Backups auf. Sie kann breiten Zugriff auf die Organisation gewähren. Verwenden Sie das kleinste verfügbare Privileg und bevorzugen Sie, wenn möglich, temporäre Identitäten. Die für die Anwendung ausgestellten Versionen gehen ins Backup ein. Die Erfolgseinträge sind lokal und zeigen den Exitcode eines Befehls pro Projekt und Umgebung an. Sie belegen weder die korrekte Nutzung jeder Berechtigung noch die Migration unabhängiger Prozesse. Fehler mit ungewissem Ergebnis auf der Gegenseite erfordern einen Abgleich beim Anbieter.

Die [temporäre AWS-Sitzung](temporary-sessions.md) erbt Berechtigungen der Identität in IAM. Das Präfix des Parameter Store beschränkt die dem Programm übergebene Sitzung nicht. Der Prozess und seine Nachfahren können die Zugangsdaten bis zum Ablauf kopieren. Verwenden Sie eine eigene Rolle für die Aufgabe und prüfen Sie die ausführbare Datei, den geladenen Code und die Argumente.

## Optionales automatisches Backup {#backup-automatico-opcional}

Mit dem Aktivieren der [Backup-Serie in S3](s3-backup.md) autorisieren Sie einen lokalen Prozess, den Inhalt des gesamten Tresors, einschließlich früherer Versionen, zu lesen und zu verschlüsseln, solange der Schlüsselbund verfügbar ist. Die Autorisierung ist unabhängig von MCP und bleibt bis zum Widerruf aktiv. Ein Programm mit Zugriff auf den Schlüsselbund und die Dateien des Benutzers kann den abgeleiteten Schlüssel der Serie erlangen.

Der Upload verwendet dedizierte IAM-Zugangsdaten, die im Secret Service liegen. Gewähren Sie nur das Schreiben auf das Zielobjekt und halten Sie den Bucket privat und versioniert. Jeder Upload prüft das Konto und den Principal in STS, den Eigentümer des Buckets, die Prüfsumme der Datei und die von S3 zurückgegebene Version. Wer die Upload-Zugangsdaten erlangt, kann neue Versionen schreiben und Kosten verursachen. Prüfen Sie die Backups regelmäßig und deaktivieren Sie die Zugangsdaten in IAM, wenn Sie die Installation ausmustern.

## KI-Anfragen {#pedidos-da-ia}

[MCP](agents.md) akzeptiert Anfragen zum Erzeugen, Registrieren, Importieren und Verknüpfen für das konfigurierte Projekt und die konfigurierte Umgebung. Kein Werkzeug akzeptiert einen geheimen Wert oder eine Datei als Eingabe. Der Client kann eine Referenz im Tresor vorschlagen. Behandeln Sie die Anfragen als Vorschläge unüberprüfter Herkunft. Prüfen Sie jedes Ziel im nativen Fenster, auch wenn Sie den Variablennamen wiedererkennen.

- Die Warteschlange speichert Metadaten in SQLite, darunter Kennung, Ordner, Revision, Frist, Vorgang und vorgeschlagene Referenz. Die Abfrage über MCP verlangt die Kennung und denselben Tresor, dasselbe Projekt und dieselbe Umgebung. Der Genehmigungsbeleg enthält nur die ausgewählten Verknüpfungen. Die Einträge sind nach 24 Stunden nicht mehr verfügbar und werden beim nächsten Zugriff auf die Warteschlange bereinigt. Die Aktivität hat eine getrennte Aufbewahrung.
- Die Einzelvorschau des Imports und die Genehmigung erfordern Entsperren, Passwort und native Bestätigung. Der Kern prüft die Identität des Ordners und die Revision vor dem Schreiben. Ablehnen oder Abbrechen der Bestätigung erzeugt keine Schlüssel. Beim Abbrechen bleibt die Anfrage ausstehend, bis sie abgelehnt, genehmigt oder abgelaufen ist.
- Ein Import erfordert eine Datei innerhalb des Projekts. Die Anwendung prüft im Arbeitsspeicher, ob sich die Datei seit der Vorschau geändert hat. Mit der Autorisierung der lokalen Einzelvorschau erlauben Sie den Vergleich mit bis zu 60 Schlüsseln. Die Vorschau in AWS vergleicht nur Werte aus der Datei. Beim Import prüft die App Konflikte in den gewählten Pfaden und verifiziert die neuen Werte nach dem Schreiben.
- Die MCP-Apps-Karte erhält die Kennung der Anfrage, den Zustand, die Frist und nach der Genehmigung die Anzahl. Der Server validiert die Sitzung und das Ziel, bevor er das Fenster signalisiert. Das lokale Signal enthält nur eine UUID, läuft nach einer Minute ab und entsperrt die Anwendung nie. Das Fenster prüft die Warteschlange erneut. Behandeln Sie jede unerwartete Anforderung als nicht vertrauenswürdig.
- Im Stapel kann das entsperrte Fenster Dateien der in der Prüfung enthaltenen Projekte lesen, um Namen und Ziele anzuzeigen. Der Kern berechnet die Vorschläge lokal, ohne die Werte mit dem Tresor zu vergleichen. Die Bestätigung verlangt für die gesamte Auswahl das Passwort und den Systemdialog. Es werden bis zu 20 verschiedene lokale Projekte in der Umgebung `dev` akzeptiert. Prüfen Sie alle Zeilen, auch die anderer ausstehender Anfragen. Die Einstufung nach Namen kann irren und ersetzt keine menschliche Prüfung.
- Die Kennungen der Stapelvorschauen sind temporär und nur einmal verwendbar. Die Auswahl darf nur in der Vorschau angebotene Ziele enthalten. Der Kern prüft Anfragen, Dateien und Versionen vor dem Schreiben erneut. Ein Fehler während des Schreibens kann frühere Projekte genehmigt zurücklassen. Die übrigen Vorgänge halten an. Prüfen Sie das Ergebnis pro Projekt und die bereits erstellten Schlüssel, bevor Sie es erneut versuchen.
- Die Anfrage ersetzt keine Schlüssel und leitet keine Verknüpfungen um. Um indirekten Zugriff zu vermeiden, verhindert VaultCenter, dass in diesem Ablauf ein fehlender Pfad angelegt wird, auf den Projekte des Katalogs bereits verweisen. Es kennt keine Verbraucher außerhalb des Katalogs. Eine autorisierte Verknüpfung kann dem Projekt den Schlüssel bei der nächsten autorisierten Ausführung liefern.
- Die Anfrage läuft nach 15 Minuten ab, wenn sie ausstehend ist. Ein Vorgang, der bereits begonnen hat, kann nach der Frist enden. Nach einer Unterbrechung wiederholt die Anwendung Schreibvorgänge nicht von selbst. Prüfen Sie den Tresor und die Verknüpfungen, bevor Sie eine weitere Anfrage stellen.

## Vorgänge mit echten Werten {#operacoes-com-valores-reais}

- Der lokale Tresor führt keine Aufrufe an AWS aus. Jeder AWS-Arbeitsbereich ist an Profil, erwartetes Konto, Region und Präfix gebunden. STS und SSM erhalten bei jedem Vorgang dieselben vom SDK aufgelösten Zugangsdaten. Die IAM-Berechtigungen sind die wirksame Schranke. Siehe [AWS und IAM](aws.md).
- Die Auflistung verwendet Metadaten. Das Lesen von Werten erfolgt bei den Vorgängen, die sie benötigen, darunter Vergleich, Ausführung, Export, Wiederherstellung, Schreibprüfung und Konfliktprüfung beim Import. Die Werte laufen durch den Arbeitsspeicher der beteiligten Komponenten. Es gibt keine Garantie, dass Kopien von Bibliotheken, Betriebssystem oder WebView gelöscht werden.
- Anzeigen und Kopieren fragen erneut das Passwort des Fensters ab. Die Anzeige dauert bis zu 15 Sekunden und wird beim Verlust des Fokus verborgen. Die App versucht, eine Kopie nach 30 Sekunden oder beim Sperren und Beenden zu löschen, wenn der Inhalt unverändert ist. Andere Verwaltungsprogramme können den Verlauf speichern.
- Der Export erzeugt im Projektordner eine neue Klartextdatei, unter Unix mit den Berechtigungen `0600`. Halten Sie sie aus Git und von Synchronisierungsprogrammen fern. Der Import löscht die Originaldatei nicht. Prüfen Sie das Format für Anführungszeichen und Escapes des Ziel-Lesers. Führen Sie eine Variablendatei niemals als Skript aus.
- Der lokale Import schreibt den Stapel von Werten in einer Transaktion. Die Registrierung der Verknüpfungen ist ein getrennter Schritt. Schlägt dieser Schritt fehl, prüfen Sie die bereits gespeicherten Schlüssel und erstellen Sie die Vorschau neu.
- In SSM verwendet das Erstellen `Overwrite=false`. Zum Tauschen eines Schlüssels fragt die App die Version vor dem Schreiben ab, bewahrt die KMS-Kennung und prüft die geschriebene Version durch erneutes Lesen. SSM bietet keinen atomaren Vergleichen-und-Tauschen-Vorgang. Vermeiden Sie gleichzeitige Bearbeitungen. Konsultieren Sie nach einem Fehler den Verlauf, bevor Sie es erneut versuchen. Importe mehrerer Schlüssel können teilweise abgeschlossen werden.
- Das Wiederherstellen erzeugt eine weitere Version des Parameters. Die Gültigkeit der Zugangsdaten hängt davon ab, wer sie ausgestellt hat. Bei Verdacht auf Offenlegung widerrufen Sie sie am Ursprung, stellen Sie Ersatz aus und starten Sie die Verbraucher neu. Die Warnung nach 90 Tagen ist nur eine Erinnerung.
- Die Aktivität speichert die letzten 200 Ereignisse pro Tresor und kann vom Systembenutzer geändert werden. Nutzen Sie für eine unabhängige Untersuchung die Audit-Kontrollen des AWS-Kontos.

## Verteilung {#distribuicao}

Bei der lokalen Prüfung der Version 0.7.0 am 15.12.2026 meldete `cargo audit` drei Wartungswarnungen in `Cargo.lock` für `zbus_names`, `zvariant` und `zvariant_derive`. Der Abhängigkeitsbaum des Linux-x86-64-Builds verwendet `dbus-secret-service` und schließt diese drei Bibliotheken aus. Prüfen Sie erneut, wenn Sie die Plattform wechseln oder das asynchrone Schlüsselbund-Backend aktivieren.

Die offiziellen Pakete werden lokal kompiliert und getestet. Das Veröffentlichen eines Tags oder eines Pull Requests löst keine Builds aus. Die Datei `SHA256SUMS` begleitet die Distribution für Linux. Laden Sie sie zusammen mit den Paketen herunter und führen Sie `sha256sum --check --ignore-missing SHA256SUMS` im Ordner der Downloads aus. Vergleichen Sie den Namen und das Ergebnis jeder heruntergeladenen Datei.

Für alle, die einen Fork mit verfügbaren GitHub Actions pflegen: Der optionale Workflow `checks.yml` akzeptiert nur manuelles Auslösen. Er fixiert die Actions per Commit, fragt npm und RustSec ab und testet einen wegwerfbaren Schlüsselbund. Ein manueller Lauf auf dem Tag der Version kann auch eine Attestierung erzeugen. Die lokale Veröffentlichung erhält diese Attestierung nicht. Prüfen Sie die in den Versionshinweisen beschriebene Herkunft.

Bei einem Paket, das mit Attestierung verteilt wird, prüfen Sie die Datei und den erwarteten Tag mit der GitHub CLI. Ersetzen Sie die Felder durch die der heruntergeladenen Version.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Vergleichen Sie den attestierten Commit mit der Revision, die Sie installieren möchten. Eine einzelne Prüfsumme bestätigt die Unversehrtheit der Kopie, ohne zu zeigen, wer sie erstellt hat.

## Probleme melden {#comunicar-problemas}

Nutzen Sie den [privaten Sicherheitskanal von GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new), um die Version, die Auswirkung und eine Reproduktion mit fiktiven Daten zu beschreiben. Veröffentlichen Sie in Issues keine Schlüssel, echten Kontokennungen, Konfigurationsdateien, lokalen Datenbanken, vollständigen Logs oder Screenshots persönlicher Profile.
