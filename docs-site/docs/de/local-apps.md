---
title: Lokale Programme
---

# Lokale Programme unter Linux

Die optionale Binärdatei `vaultcenter-app` startet Programme, die mit Entwicklungsprojekten des lokalen Tresors verknüpft sind. Die Prüfung nimmt der Eigentümer des Tresors in einem Terminal vor. Diese Berechtigung ist unabhängig von den Befehlsgenehmigungen des MCP und fügt dem MCP-Server keine Werkzeuge hinzu.

## Bevor Sie es verwenden {#antes-de-usar}

Verwenden Sie es nur in einer persönlichen Sitzung und mit einem Adapter, dessen Code Sie geprüft haben. Jeder Adapter ist ein lokales Python-Programm. Er erhält die Werte der Variablen über die Umgebung. Der Code der Anwendung und die Kindprozesse können Zugriff auf die Zugangsdaten haben. Wählen Sie nur die nötigen Namen und entfernen Sie die Variablen aus der Umgebung von Unterprozessen, die sie nicht verwenden. Jeder Prozess desselben Benutzers, der den Starter ausführen kann, kann ein autorisiertes Profil anfordern. Schützen Sie daher auch dieses Systemkonto.

Der Starter prüft den Pfad, die Identität des Ordners, die Verknüpfungen, den Interpreter, den Adapter und die im Profil aufgelisteten Dateien. Die Prüfung deckt nicht automatisch alle Abhängigkeiten ab und verhindert keine gleichzeitigen Dateiänderungen durch einen anderen Prozess desselben Kontos. Verwenden Sie private Ordner und meiden Sie Projekte, die ungeprüften Code Dritter ausführen. Die Netzwerkisolierung muss im Prüfer jedes Projekts umgesetzt werden. Die Option `check` schließt die Standardeingabe und verwirft die Ausgaben.

## Ein Profil vorbereiten {#preparar-um-perfil}

Kompilieren Sie mit `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Installieren Sie die Binärdatei in einem geschützten persönlichen Ordner. Legen Sie in `~/.local/lib/vaultcenter/consumers/` einen privaten Ordner für Ihre Adapter an. Jede Datei muss die Berechtigung `0600` oder `0700` haben. Das System-Python führt die Datei mit `-I -B` aus. Zwischen dem Starter und dem Adapter liegt keine Befehlsshell.

Bewahren Sie den Plan in einer privaten JSON-Datei außerhalb des Repositorys auf. Verwenden Sie echte absolute Pfade. Das Beispiel setzt voraus, dass das Projekt bereits in der Umgebung `dev` registriert ist.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Fehlt das Feld `names` oder ist es leer, umfasst es alle Verknüpfungen. Das Feld `source` bezeichnet die Datei für den ersten Vergleich. Ist `forward` eingeschaltet, muss der Adapter die Argumente validieren, bevor er sie verwendet. Akzeptieren Sie niemals ein beliebiges Programm, einen Shell-Befehl, ein Plugin-Verzeichnis oder eine vom Aufrufer gewählte Konfigurationsdatei. Geben Sie keine Zugangsdaten in den Argumenten an.

## Prüfen und autorisieren {#conferir-e-autorizar}

Geben Sie bei der lokalen Genehmigung `ATIVAR` ein und verwenden Sie das VaultCenter-Passwort. Die Eingabe bleibt verborgen. Sie können bis zu dreimal pro Prüfung versuchen oder mit leerem Feld die Eingabetaste drücken, um abzubrechen.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

Die Option `--compare` prüft die verknüpften Werte im Tresor und in der Originaldatei, bevor die Autorisierungen eingetragen werden. Eine Abweichung bricht den Stapel ab. Ein brauchbarer Test sollte den Loader der Anwendung mit einer privaten Kopie der Konfiguration ohne die migrierten Zeilen öffnen. Prüfen Sie das Ergebnis, bevor Sie diese Zeilen aus dem Original entfernen. Bewahren Sie eine verschlüsselte Kopie auf und wiederholen Sie den Test nach dem Tausch.

Um die Profile für den normalen Gebrauch einzubeziehen, prüfen Sie denselben Plan und genehmigen Sie ohne `--checks-only`. Die Standardgültigkeit beträgt 24 Stunden. Die ausdrückliche Option `--until-revoked` hält die Profile autorisiert, bis sie widerrufen werden oder sich die Verknüpfungen ändern. Lassen Sie nach dem Bereinigen der Dateien `--compare` beim Erneuern weg. Eine Änderung an einer fixierten Datei verhindert die Ausführung bis zu einer neuen Prüfung.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

Der Widerruf betrifft neue Ausführungen. Bestehende Prozesse können bis zu einem Neustart mit den früheren Zugangsdaten weiterlaufen. Die Profile werden nicht mit der portablen Kopie des Tresors transportiert. Bewahren Sie den Plan und die Adapter getrennt auf und prüfen Sie die Berechtigungen, wenn Sie eine Installation wiederherstellen.

## Kennungen nach der Migration ergänzen {#acrescentar-identificadores-depois-da-migracao}

Hat eine öffentliche Kennung denselben Text wie ein Testzugang, halten Sie getrennte Referenzen. So ändert der Tausch der Zugangsdaten die Kennung nicht. Bereiten Sie einen Plan mit allen Profilen eines einzigen Projekts, demselben Ordner und derselben Quelldatei vor. Verwenden Sie `review` vor `approve` mit der Option `--add-id=EXAMPLE_CLIENT_ID`. Die Option lässt sich für Namen wiederholen, die auf `_CLIENT_ID` oder `_ACCESS_KEY_ID` enden. Jede Variable erhält eine eigene Referenz unter `/local/<projeto>/dev/`.

Die Prüfung zeigt die Namen und die Ziele. Die Datei muss bis zur Bestätigung unverändert bleiben. Die neue Revision des Projekts macht die früheren Autorisierungen ungültig und trägt nur die genehmigten Profile ein. Der Vorgang entfernt keine Zeilen aus der Quelldatei. Wiederholen Sie die Tests mit der bereinigten Konfiguration, bevor Sie die Datei bearbeiten. Aktualisieren Sie nach der Änderung die Manifeste und die Kopien.
