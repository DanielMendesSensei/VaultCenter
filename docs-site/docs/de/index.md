---
title: Startseite
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Ein Schlüssel für viele Projekte, ohne verstreute `.env`-Dateien auf der Festplatte

VaultCenter speichert Ihre Entwicklungsgeheimnisse auf Ihrem Computer, verschlüsselt mit dem Systemschlüsselbund, und übergibt jeden Wert nur an das Programm, das Sie autorisiert haben. Wenn Sie Schlüssel mit einem Team teilen möchten, verbinden Sie AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Installieren](install.md){ .md-button .md-button--primary }
[:lucide-bot: Mit Ihrer KI installieren](ai-setup.md){ .md-button }
[:lucide-circle-play: Erste Schritte](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Schlüsselübersicht von VaultCenter: Der OpenAI-Schlüssel liegt in Version 2 vor und versorgt zwei Projekte, eines davon aktuell und eines noch mit Version 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Version 0.7.1 · Linux x86-64 · MIT-Lizenz</span>

## Was Sie damit tun können {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Lokaler Tresor**

    ---

    Erstellen Sie Schlüssel, importieren Sie eine `.env` und speichern Sie jede Version mit XChaCha20-Poly1305. Funktioniert offline und braucht nirgends ein Konto.

    [Lokaler Tresor und Wiederherstellung](local-vault.md)

-   :lucide-folder:{ .lg } **Projekte und Verknüpfungen**

    ---

    Verknüpfen Sie denselben Schlüssel mit mehreren Projekten, jeweils unter dem Variablennamen, den das Programm erwartet, und sehen Sie, wer noch die alte Version nutzt.

    [Konzepte](concepts.md)

-   :lucide-bot:{ .lg } **KI-Anfragen**

    ---

    Der Agent bittet über MCP darum, einen Schlüssel zu erzeugen, zu speichern, zu importieren oder zu verknüpfen. Sie genehmigen in der App, mit Passwort und Systembestätigung. Der Wert läuft nie über den Chat.

    [Agenten und MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotation und Warnungen**

    ---

    Lassen Sie sich an Fristen erinnern, erzeugen Sie in regelmäßigen Abständen neue interne Geheimnisse und rotieren Sie Schlüssel von OpenAI-Dienstkonten.

    [Rotation und Warnungen](rotation.md)

-   :lucide-cloud:{ .lg } **AWS optional**

    ---

    Verbinden Sie ein Parameter-Store-Präfix pro Profil, Konto und Region, oder geben Sie einem Programm eine AWS-Sitzung, die nach wenigen Minuten abläuft.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Verschlüsseltes Backup**

    ---

    Erstellen Sie eine durch eine Wiederherstellungsphrase geschützte Kopie und senden Sie unter Linux bei jeder Änderung eine neue Kopie an Ihren S3-Bucket.

    [Automatisches Backup in S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    Die CLI `vaultcenter` nutzt denselben Tresor wie die App: Sie importiert, verknüpft, prüft Versionen und führt autorisierte Aufgaben aus.

    [VaultCenter im Terminal](cli.md)

-   :lucide-languages:{ .lg } **50 Sprachen**

    ---

    Die Oberfläche folgt der Systemsprache und funktioniert ohne Netzwerk. Diese Dokumentation gibt es in denselben Sprachen.

    [Sprachen](languages.md)

</div>

## So funktioniert es {#como-funciona}

1. **Sie speichern den Schlüssel einmal.** Der Wert liegt verschlüsselt im lokalen Tresor. Der Verschlüsselungsschlüssel liegt im Systemschlüsselbund, außerhalb der Datenbank.
2. **Jedes Projekt verweist darauf.** Der Editor erhält `MODEL_KEY` und der Indexer `API_KEY`, beide gelesen aus `/local/shared/model`.
3. **Nur das autorisierte Programm erhält den Wert.** Sie prüfen die ausführbare Datei, den Ordner und die Argumente, autorisieren und führen aus. Bei der nächsten Ausführung erhält das Programm bereits die neue Version des Schlüssels.

!!! tip "Ausprobieren ohne Zugangsdaten"
    Wählen Sie auf dem ersten Bildschirm der App **Mit Beispieldaten ausprobieren**. Die Demo verwendet erfundene Werte, ruft AWS nicht auf und startet keine Programme. Die Schritt-für-Schritt-Anleitung finden Sie unter [Erste Schritte](quickstart.md#experimentar-com-dados-de-exemplo).

## Bevor Sie echte Daten verwenden {#antes-de-usar-com-dados-reais}

Die Desktop-App wurde unter Fedora 44 x86-64 getestet. Windows und macOS sind noch nicht geprüft. Ein autorisiertes Programm kann die Variablen, die es erhält, lesen und weitergeben, also autorisieren Sie nur, was Sie geprüft haben. Lesen Sie das [Sicherheitsmodell](security.md), bevor Sie Produktionsgeheimnisse im Tresor ablegen.
