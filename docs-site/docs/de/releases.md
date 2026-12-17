# Versionen

VaultCenter folgt der semantischen Versionierung. Die Pakete jeder veröffentlichten Version stehen auf der [Releases-Seite von GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), mit der Datei `SHA256SUMS`. Die Versionen 0.7.3 und 0.7.2 erschienen am 17.12.2026 und Version 0.7.1 am 16.12.2026; die übrigen Versionen unten erschienen am 15.12.2026.

## 0.7.3 {#0-7-3}

Überarbeitung der App-Meldungen.

- Die Meldungen der Oberfläche wurden in 20 Sprachen überarbeitet. Manche Wörter hatten einen anderen Sinn, manche Sätze sagten das Gegenteil des Originals, und manche Passagen standen in der benachbarten Standardsprache statt in der jeweiligen Sprachvariante.
- Die Seiten dieser Dokumentation folgen in 16 Sprachen den neuen Beschriftungen.

Die Übersetzungen wurden noch nicht von Muttersprachlern geprüft.

## 0.7.2 {#0-7-2}

Sprachen der App und der MCP App.

- Die Karte der MCP App erscheint jetzt in den 50 Sprachen der App. Sie folgt der Sprache des KI-Clients und wird in den Sprachen, die es verlangen, von rechts nach links geschrieben.
- Die Beschriftungen der Oberfläche wurden in 46 Sprachen korrigiert. Manche Wörter stammten aus maschineller Übersetzung und hatten einen anderen Sinn, und derselbe Begriff hatte zwei oder drei Namen.
- Das Beispiel im Feld Projekt, der Befehl `aws login`, die Datei `desktop.phc` und die Versionsnummer werden nicht mehr übersetzt.

Die Übersetzungen wurden noch nicht von Muttersprachlern geprüft. Die Karte ist in `vaultcenter` enthalten. Starten Sie den KI-Client nach dem Update neu, damit der MCP-Prozess die neue Version lädt.

## 0.7.1 {#0-7-1}

Korrektur der MCP App.

- Die Prüfkarte funktioniert in Claude und Codex wieder. In den Versionen 0.6.0 und 0.7.0 blockierte der Client das Skript der Karte, weil dessen Hash in der Sicherheitsrichtlinie (CSP) veraltet war.
- Die Karte heißt jetzt MCP App und folgt dem Design-System der App.
- Ein neuer Test vergleicht den Hash des Skripts mit der CSP und mit der veröffentlichten Version, damit der Fehler nicht wiederkehrt.

Die Karte ist in `vaultcenter` enthalten. Starten Sie den KI-Client nach dem Update neu, damit der MCP-Prozess die neue Version lädt.

## 0.7.0 {#0-7-0}

Rotation und temporäre Zugangsdaten.

- Fristwarnungen und Verlauf pro Schlüssel unter **Lokaler Tresor → Schlüssel → Rotation und Warnungen**.
- Periodische Erzeugung kompatibler interner Geheimnisse, mit einer pro Schlüssel genehmigten Richtlinie.
- Optionale Rotation neuer Schlüssel von OpenAI-Dienstkonten.
- `vaultcenter-session`: AWS-STS-Sitzungen von 15 bis 60 Minuten für ein im Terminal genehmigtes Programm.
- Matrix der [Fähigkeiten je Anbieter](providers.md).

Die Autorisierungen für Rotation und Sitzungen erfordern eine lokale Bestätigung außerhalb von MCP. Importierte Schlüssel bleiben bei reinen Erinnerungen.

## 0.6.0 {#0-6-0}

Automatisches Backup in S3.

- Optionaler Dienst für Linux, der bei jeder Änderung am Tresor eine neue verschlüsselte Kopie sendet.
- Das Installationsprogramm des Dienstes ist jetzt in RPM, DEB und im vollständigen Paket enthalten.
- Korrektur: Lange Pfade sprengen die Zeilen der Schlüssel und Projekte nicht mehr.

## 0.5.0 {#0-5-0}

Prüfung über den Chat und im Stapel.

- MCP-App-Karte, die die Prüfung in der App öffnet und Zustand und Frist der Anfrage anzeigt, ohne Werte zu zeigen.
- Stapelprüfung von bis zu 20 Entwicklungsprojekten mit einem einzigen Passwort und einer Bestätigung.
- `vaultcenter-app`: Autorisierung lokaler Programme unter Linux, getrennt von MCP.

## 0.4.0 {#0-4-0}

Sprachen und Projekte pro Ordner.

- Oberfläche in 50 Sprachen, mit Wechsel ohne Netzwerk.
- **Einstellungen → Über VaultCenter**, mit Version, Lizenz und Quellcode.
- Private Projektzuordnung, um denselben MCP-Client in mehreren Ordnern zu verwenden, mit in der App genehmigter Registrierung.

## 0.3.0 {#0-3-0}

KI-Anfragen.

- Warteschlange **KI-Anfragen**: Der Agent bittet darum, zu erzeugen, zu speichern, zu importieren oder zu verknüpfen, und Sie genehmigen mit Passwort und Systembestätigung.
- Anfragen laufen nach 15 Minuten ab. Das Ändern von Verknüpfungen widerruft die Autorisierungen dieser Umgebung.

## 0.2.0 {#0-2-0}

Lokaler Tresor als Standard. Interne Version, ohne veröffentlichtes Paket.

- Verschlüsselter lokaler Tresor mit Schlüssel im Systemschlüsselbund. AWS wurde optional.
- Portables Backup, geschützt durch eine Wiederherstellungsphrase.
- Alte Autorisierungen echter Programme verfallen bei der Migration.

## 0.1.0 {#0-1-0}

Erste Version: Desktop-App in Rust und Tauri, CLI und MCP-Server, um Projektgeheimnisse im AWS Parameter Store zu organisieren.
