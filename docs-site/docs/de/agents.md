---
title: Agenten und MCP
---

# VaultCenter für Agenten über MCP

Der Server spricht [MCP über stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Sie legen Arbeitsbereich, Projekt, Umgebung und, falls nötig, eine einzelne Aufgabe in der Konfiguration des Clients fest. Die KI kann Änderungen an den Verknüpfungen anfragen. Die Genehmigung erfolgt in der Anwendung. Senden Sie niemals Zugangsdaten über den Chat.

Die [Rotation](rotation.md) und die [STS-Sitzungen](temporary-sessions.md) erfordern eine lokale Genehmigung außerhalb von MCP. Der Agent kann keine Zeitpläne einrichten, keine AWS-Sitzung ausstellen und den Administratorschlüssel nicht erhalten. Eine zuvor autorisierte Aufgabe verwendet bei der nächsten Ausführung die aktuelle Version. Prüfen Sie das Programm und seine Abhängigkeiten, bevor Sie diesen Zugriff erlauben.

## Mehrere lokale Projekte mit einer Konfiguration verwenden {#usar-varios-projetos-locais-com-uma-configuracao}

Wenn der Client den MCP-Prozess im Projektordner startet, registrieren Sie einen Server mit `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Dieser Modus verwendet nur den lokalen Tresor in der Umgebung `dev`, ohne Befehlsausführung. Der Server lehnt `-w`, `-p`, eine andere Umgebung und Aufgaben nach `--` ab.

Bewahren Sie die Zuordnung in einem privaten Ordner außerhalb der Repositories auf. Unter Unix muss die Datei Ihrem Benutzer gehören, die Berechtigung `0600` haben und eine reguläre Datei ohne Links sein. Verwenden Sie kanonische absolute Pfade, wie sie `pwd -P` liefert, und pro Ordner eine eindeutige Kennung. Nehmen Sie nur die Wurzeln auf, die Sie autorisieren möchten. Die Datei darf höchstens 1 MiB groß sein.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

In Clients mit dem Abschnitt `mcpServers` sieht die Konfiguration so aus.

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

Der Prozess wählt beim Start die spezifischste Wurzel. Im Beispiel verwendet `editor/api/src` das Projekt `editor-api`, `editor/docs` verwendet `editor`, und `editor-old` liegt außerhalb der Zuordnung. Ohne Treffer verbindet sich MCP mit leerer Werkzeugliste, ohne den Katalog zu öffnen. Keine Datei im Repository legt den Geltungsbereich fest. Der Agent kann ihn nicht über Argumente ändern. Ein Eintrag mit derselben Identität in einem anderen Ordner bricht die Verbindung ab.

Standardmäßig umfasst jeder Eintrag seine Unterordner. Verwenden Sie `"exact": true` bei Ordnern, die unabhängige Projekte gruppieren. Im Beispiel ist `site` autorisiert und `site/cliente` bleibt ohne Werkzeuge, selbst wenn die Zuordnung eine breitere Wurzel enthält. Ein ausdrücklicher tieferer Eintrag gilt weiterhin. Wird ein Ordner entfernt, bleiben die übrigen Routen verfügbar. Entfernen Sie den alten Eintrag, damit der Pfad nicht wieder verwendet wird.

Vor dem ersten Eintrag stehen die vier Anfragearten der Warteschlange, die Abfrage des Belegs und die lokale Prüfung zur Verfügung. Prüfen Sie in der App die Anlage des Projekts, den Ordner und die erste Verknüpfung. Bei der Genehmigung speichert die App das Projekt und die Verknüpfungen gemeinsam. Ablehnen oder Ablaufenlassen lässt den Ordner unregistriert. Nach der Genehmigung kann die ursprüngliche Sitzung den Beleg weiterhin abfragen. Verbinden Sie sich neu, um mit den neuen Verknüpfungen zu arbeiten.

Der Geltungsbereich folgt dem Ordner des Prozesses beim Start. Beenden Sie den Prozess und verbinden Sie sich neu, wenn Sie das Projekt wechseln oder die Zuordnung bearbeiten. Wenn der Client immer in einem festen Ordner startet oder denselben Prozess über mehrere Projekte hinweg wiederverwendet, nutzen Sie die lokale Auswahl oder konfigurieren Sie pro Projekt einen eigenen Server.

### Das Projekt bei jeder Anfrage unter Linux wählen {#escolher-o-projeto-a-cada-pedido-no-linux}

Verwenden Sie in einem Client ohne verlässlichen Arbeitsordner, etwa Claude Desktop, statt der vorherigen die folgenden Argumente.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Die Auswahl ignoriert den aktuellen Ordner. Bei jeder Anfrage zum Erzeugen, Registrieren eines Schlüssels, Importieren oder Verknüpfen öffnet VaultCenter über `/usr/bin/zenity` eine lokale Projektliste. Prüfen Sie das Projekt und den Ordner. Das Wählen des Ziels stellt die Anfrage nur in die Warteschlange. Die Genehmigung bleibt in der Anwendung. Abbrechen, das Fenster 45 Sekunden offen lassen oder ein Versuch ohne grafische Oberfläche bricht die Anfrage ab.

Der Client erhält die Kennung, den Zustand und die Frist. Die Karte zeigt nach der Genehmigung auch die Anzahl. Die Zuordnung und die Verknüpfungen bleiben außerhalb der Antwort. Die Abfrage akzeptiert nur die 50 jüngsten Kennungen, die von derselben Verbindung ausgestellt wurden. Neu verbinden beendet diese Abfrage. In diesem Modus gibt es keine allgemeine Diagnose, keine einzelne Zugriffsanfrage und keine Ausführung von Aufgaben.

## MCP App und Stapelprüfung {#widget-e-revisao-em-lote}

Seit Version 0.5.0 enthält VaultCenter im lokalen Server eine [MCP App](https://modelcontextprotocol.io/extensions/apps/overview): eine Prüfkarte, die innerhalb der Unterhaltung erscheint. In früheren Versionen hieß sie Widget. Die Ressource `ui://vaultcenter/review.html` verwendet das MCP-Apps-Protokoll und akzeptiert die Widget-Brücke von OpenAI, sodass dieselbe Karte in Claude und Codex funktioniert. Sie läuft ohne HTTP-Server, Tunnel oder Cloud-Konto. Die Anzeige hängt vom Client und seiner Version ab: In einem Terminal erscheint die Anfrage als Text. Die lokale Konfiguration über `stdio` muss auf dem Computer liegen, der den Tresor hat. Sie verbindet keinen entfernten Chat mit dem Computer.

Die Karte verwendet die Farben, die Schrift und die Symbole der Anwendung und folgt dem hellen oder dunklen Design des Clients. Sie zeigt den Zustand der Anfrage, die Frist und die genehmigte Anzahl, niemals Variablennamen, Pfade oder Werte.

![MCP-App-Karte mit einer fiktiven ausstehenden Anfrage und der Schaltfläche Auf diesem Computer prüfen](../assets/images/review-widget.png)

1. Fordern Sie einen Import pro Projekt oder die Verknüpfung einer vorhandenen Referenz an. Die Anfrage läuft nach 15 Minuten ab. Verweisen Sie die KI auf VaultCenter und bitten Sie sie, die Datei nicht zu öffnen und ihren Inhalt nicht anzuzeigen.
2. Klicken Sie auf der Karte auf **Auf diesem Computer prüfen**. Zeigt der Client nur Text, bitten Sie darum, `vaultcenter_review` mit der Kennung der Anfrage aufzurufen, oder öffnen Sie **Lokaler Tresor → KI-Anfragen → Stapel prüfen**. Entsperren Sie den Tresor im nativen Fenster. Prüfen Sie das hervorgehobene Projekt und die übrigen enthaltenen Anfragen.
3. Die Prüfung fasst bis zu 20 verschiedene lokale Projekte in `dev` zusammen. Für jeden Import versucht die Anwendung die `.env` im Stammordner und, falls sie fehlt, eine einzelne Datei mit der Endung `.env`. Bei Zweifeln wählen Sie die Datei in der Anwendung aus. Verwenden Sie **Vorschläge auswählen** und prüfen Sie die Namen. Eine Verknüpfung mit ausdrücklicher Referenz verlangt, dass Sie das Kästchen des Projekts oder der Variable ankreuzen. Um eine andere Referenz zu wählen oder im Tresor nach gleichen Schlüsseln zu suchen, nutzen Sie die Einzelprüfung.
4. Klicken Sie auf **Überprüfung**, prüfen Sie die Projekte, die außen vor bleiben, die Dateien und die Ziele. Setzen Sie die Bestätigung, geben Sie das lokale Passwort ein und wählen Sie **Stapel genehmigen**. Prüfen Sie den Systemdialog. Der Vorgang hält beim ersten Schreibfehler an und bewahrt, was bereits genehmigt wurde. Anfragen außerhalb der Auswahl bleiben in der Warteschlange, bis sie bearbeitet werden oder ablaufen.
5. Aktualisieren Sie die Karte, um diese Anfrage abzufragen. Das Werkzeug `vaultcenter_review_status` liefert nur die Kennung, den Zustand, die Frist und die genehmigte Anzahl. Die allgemeine Abfrage `vaultcenter_request_status` eines festen Projekts kann auch genehmigte Namen und Referenzen liefern. Keines dieser Werkzeuge liefert Werte oder autorisiert Befehle.

![Prüfung in der Anwendung mit einem von drei fiktiven Projekten ausgewählt](../assets/images/review-batch.png)

### In lokalen Clients installieren {#instalar-nos-clientes-locais}

- **Codex und Claude Code** können die oben beschriebene Zuordnung pro Ordner verwenden. Starten Sie den MCP-Prozess nach dem Aktualisieren der Binärdateien neu. Für das automatische Öffnen installieren Sie `vaultcenter` und `vaultcenter-desktop` in derselben Version im selben vertrauenswürdigen Ordner.
- **Claude Desktop** zeigt die Karte mit der Konfiguration `mcpServers` und der obigen Linux-Auswahl. Unter Linux ist die Datei `~/.config/Claude/claude_desktop_config.json`. Sie kann Geheimnisse anderer Server enthalten, also bearbeiten Sie sie selbst und fügen Sie ihren Inhalt nicht in eine Unterhaltung ein. Startet der Client die Verbindung neu, verfolgen Sie frühere Anfragen direkt in VaultCenter.
- **ChatGPT Desktop und Codex** mit Unterstützung für [lokale Plugins](https://developers.openai.com/plugins/deploy/desktop-only) verwenden das Paket `vaultcenter-widget` von der Releases-Seite, das die MCP App als Plugin mitbringt. Es fragt bei jeder Anfrage über Zenity nach dem Projekt. Legen Sie zuerst die Zuordnung in `~/.config/vaultcenter/projects.json` mit der Berechtigung `0600` an und prüfen Sie das Paket mit `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Öffnen Sie den Client erneut und prüfen Sie, ob das Plugin aktiviert ist. Gibt es bereits einen Server pro Ordner, wählen Sie nur einen von beiden, um jede Anfrage zu senden. Das Paket enthält die Binärdateien und die öffentlichen Einstellungen des Plugins. Halten Sie die private Zuordnung außerhalb davon. Installieren Sie bei jeder Version das neue Paket. Um das Paket aus dem Quellcode zu erzeugen, kompilieren Sie die beiden ausführbaren Dateien gemäß der [Kompilierungsanleitung](install.md#compilar) und führen Sie `bash scripts/package-widget.sh` mit einem neuen Ordner außerhalb des Repositorys aus.

## Ein lokales Projekt verbinden {#conectar-um-projeto-local}

Registrieren Sie das Projekt und die Umgebung in der Anwendung oder führen Sie `vaultcenter -p editor -e dev init` im Projektordner aus. Konfigurieren Sie den MCP-Client mit dem absoluten Pfad der installierten Binärdatei. Das Beispiel verwendet den lokalen Standardtresor, ohne Zugriff auf eine Aufgabe.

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

Verwenden Sie denselben Benutzer und dasselbe Datenverzeichnis wie die Anwendung. Für einen bereits registrierten AWS-Arbeitsbereich fügen Sie `"-w", "equipe"` vor `"-p"` ein. Legen Sie pro Projekt und Umgebung eine Konfiguration an.

## Eine Anfrage genehmigen {#aprovar-um-pedido}

Bitten Sie die KI zum Beispiel, `JWT_SECRET` über VaultCenter zu erzeugen und auf Ihre Genehmigung zu warten. Für Zugangsdaten, die ein anderer Dienst ausstellt, bitten Sie sie, die Registrierung der Variable über ihren Namen anzufordern.

1. Die KI erhält eine Kennung, den Zustand der Anfrage und eine Frist in Unix-Sekunden. Die Anfrage kann auch bei geschlossener Anwendung eintreffen.
2. Öffnen Sie in der Anwendung den passenden Arbeitsbereich, gehen Sie zu **KI-Anfragen** und prüfen Sie die Aktion, das Projekt, den Ordner, die Umgebung und die Verknüpfungen. Zum Ablehnen verwenden Sie **Ablehnen**.
3. Um externe Zugangsdaten zu speichern, geben Sie den Wert in das geschützte Feld der App ein. Zum Importieren wählen Sie eine Datei im Projekt und markieren in der Vorschau die Variablen. Zum Verknüpfen wählen Sie einen vorhandenen Schlüssel oder prüfen die vorgeschlagene Referenz.
4. Prüfen Sie das Ziel und bestätigen Sie die Genehmigung mit Ihrem Passwort und dem Systemdialog. Die KI kann den Beleg über die Kennung abfragen. Nur die Abfrage einer genehmigten Anfrage in einer Sitzung mit festem Projekt enthält die Namen und Pfade der autorisierten Verknüpfungen.

| Werkzeug | Beispieleingabe | Wirkung nach der Genehmigung |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Erzeugt 32 zufällige Bytes in VaultCenter, speichert sie als 64 hexadezimale Zeichen und verknüpft die Variable. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Speichert und verknüpft den Wert, den Sie in der App eingeben. |
| `vaultcenter_import` | `{}` | Importiert und verknüpft die in der App getroffene Auswahl. Der Agent gibt den Dateipfad nicht an und erhält die Vorschau nicht. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Verknüpft einen Schlüssel desselben Arbeitsbereichs. Die KI kann eine bekannte Referenz vorschlagen, zum Beispiel `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Fragt die Anfrage im selben Arbeitsbereich, Projekt und derselben Umgebung ab. Genehmigt oder verlängert die Anfrage nicht. |

Wählen Sie zum Erzeugen, Speichern oder Verknüpfen eines Schlüssels einen Variablennamen, der in der Umgebung noch frei ist. Der Import erhält bestehende Verknüpfungen und erlaubt es, Referenzen mit demselben Wert wiederzuverwenden. Im lokalen Tresor vergleicht die Vorschau bis zu 60 Schlüssel, um Duplikate vorzuschlagen. Im AWS-Arbeitsbereich durchsucht die Vorschau den Tresor nicht nach gleichen Werten.

Auf dem Bildschirm unten verwendet die erste Variable einen vorhandenen Schlüssel wieder, die zweite legt einen Schlüssel an und die dritte bleibt vom Import ausgeschlossen. Der MCP-Client erhält nach der Genehmigung nur die beiden gewählten Verknüpfungen.

![Importvorschau in der Anwendung mit einem fiktiven Projekt und verborgenen Werten](../assets/images/pedidos-da-ia.png)

Die Anfrage kann ausstehend (`pending`), in Bearbeitung (`processing`), genehmigt (`approved`), abgelehnt (`rejected`), abgelaufen (`expired`), veraltet (`stale`) oder fehlgeschlagen (`failed`) sein. Ausstehende Anfragen laufen nach 15 Minuten ab. Das Limit liegt bei 50 offenen Anfragen pro Arbeitsbereich. Der Beleg ist bis zu 24 Stunden nach der Erstellung verfügbar. Prüfen Sie bei einem Fehler den Tresor, bevor Sie den Vorgang wiederholen.

Das Ändern von Verknüpfungen widerruft die Befehlsautorisierungen in dieser Umgebung. Starten Sie den MCP-Server neu, um mit der neuen Revision zu arbeiten. Die vorherige Sitzung kann den Beleg weiterhin über die Kennung abfragen. Über die Anfragen lassen sich keine Werte lesen, nichts genehmigen, keine Schlüssel auflisten, keine Dateien auswählen und keine über das Protokoll empfangenen Werte speichern.

## Mit fiktiven Daten testen {#testar-com-dados-ficticios}

Installieren Sie die [CLI](cli.md), führen Sie einmal `vaultcenter demo` aus und registrieren Sie einen lokalen Server im MCP-Client. Das folgende Beispiel verwendet das Format von Clients mit dem Abschnitt `mcpServers`. Verwenden Sie den absoluten Pfad der vertrauenswürdigen Installation der Binärdatei.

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

Bitten Sie den Agenten, `vaultcenter_status` aufzurufen. Die Demo beginnt mit einer Variable. Führen Sie `vaultcenter -w demo save /demo/shared/openai --expected-version 1` in einem neuen Demoprofil aus, um eine Rotation zu simulieren. Die nächste Diagnose erkennt die veraltete Referenz. `vaultcenter_run` aktualisiert die synthetische Version. Die fünf Werkzeuge der Genehmigungswarteschlange erscheinen nur in lokalen oder AWS-Arbeitsbereichen.

## Weitere Werkzeuge {#outras-ferramentas}

| Werkzeug | Eingabe | Wirkung |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Liefert `ok`, die Anzahl und die Namen der fehlenden oder veralteten Variablen. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Trägt eine namentliche Anfrage in die lokale Aktivität ein. Gewährt keinen Zugriff und sendet keine Nachrichten. |
| `vaultcenter_run` | `{}` | Erscheint nur, wenn die Konfiguration eine feste Aufgabe enthält. Liefert Erfolg oder Fehler, ohne Ausgabe des Prozesses. |

Verwenden Sie in den Anfragen Bezeichner wie `MODEL_KEY`. Das ältere Werkzeug `vaultcenter_request_access` legt nur einen Eintrag in der Aktivität an. Um eine Änderung mit Genehmigung in der Anwendung anzufragen, verwenden Sie die Werkzeuge der Warteschlange.

## Eine Aufgabe verknüpfen {#vincular-uma-tarefa}

Wählen Sie ein Programm mit begrenzter Laufzeit und ohne interaktive Eingabe. Prüfen Sie das Repository, die ausführbare Datei, die Skripte und die Abhängigkeiten. Der Befehl erhält die Werte in seiner Umgebung, ebenso jeder Kindprozess, der sie erbt. Er kann weiterhin gemäß den Berechtigungen des Betriebssystems auf Dateien und das Netzwerk zugreifen.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Verwenden Sie danach dieselben Argumente in der Serverkonfiguration.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

Bei jeder Ausführung prüft der Kern die Revision des Projekts, die Identität des Ordners, die ausführbare Datei samt SHA-256, die Argumente, die Variablen und die Frist. Die Genehmigung gilt standardmäßig 60 Minuten. Legen Sie mit `approve --ttl-minutes 15 -- ...` ein Intervall von 1 bis 1440 fest. Das Sperren des Fensters hebt eine geltende Autorisierung nicht auf. Der Server fixiert die Revision beim Start. Ändern sich die Verknüpfungen, starten Sie MCP neu und prüfen Sie die Berechtigungen.

Der Prozess startet mit einer sauberen Umgebung, nur den autorisierten Variablen und, unter Unix, einem festen `PATH`. Der Agentenmodus lehnt Steuervariablen ab, verwirft die drei Datenströme des Prozesses und begrenzt die Ausführung auf fünf Minuten. Der Agent erhält nur das Ergebnis. Der Vorgang wird im lokalen Katalog protokolliert.

Um weitere Ausführungen zu verhindern, führen Sie `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check` aus. Das Widerrufen beendet keinen Prozess, der die Variablen bereits erhalten hat. Auch das Ändern der Verknüpfungen macht frühere Genehmigungen ungültig.

## Vertrauensgrenze {#fronteira-de-confianca}

- Konfigurieren Sie den Server an einem Ort, den der Eigentümer kontrolliert, außerhalb von Repositories Dritter. Verwenden Sie einen Prozess pro Umgebung und eine AWS-Identität mit minimalem Zugriff.
- Hat der Agent zusätzlich uneingeschränkten Zugriff auf das Terminal, das AWS-Profil oder die Dateien des Benutzers, kann er außerhalb der Beschränkungen des Protokolls handeln. Isolieren Sie den Agenten von dem Benutzer, der die Zugangsdaten verwaltet, wann immer das Ihr Risiko ist.
- Verwenden Sie `vaultcenter_run` nur mit vertrauenswürdigen Aufgaben. Der Server bearbeitet jeweils eine Anfrage und wartet auf das Ende der Aufgabe oder auf das Limit von fünf Minuten.
- Die Kommunikation verwendet eine JSON-RPC-Nachricht pro Zeile, mit einem Limit von 64 KiB je empfangener Nachricht. Der Client beginnt mit `initialize` und `notifications/initialized`. Der Server öffnet keinen Netzwerkport.
