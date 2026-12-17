---
title: Rotation und Warnungen
---

# Rotation und Warnungen im lokalen Tresor

Das Update behält die vorhandenen Schlüssel bei. **Es ist keine automatische Rotation aktiviert.** VaultCenter zeigt das Alter der lokalen Schlüssel und lässt Sie für jede Referenz eine Richtlinie wählen. Eine Verbindung zum Parameter Store allein gewährt keine Berechtigung, Zugangsdaten auszustellen oder zu widerrufen.

## Fristen verfolgen {#acompanhar-vencimentos}

1. Öffnen Sie beim gewünschten Schlüssel **Lokaler Tresor → Schlüssel → Rotation und Warnungen**. Prüfen Sie den Pfad, die Version und die verknüpften Anwendungen.
2. Aktivieren Sie den Zeitplan und nutzen Sie die Erinnerung für Zugangsdaten, die externe Dienste ausstellen. Legen Sie ein Intervall von 1 bis 365 Tagen und eine Vorlaufzeit fest, die kleiner als das Intervall ist. Sie können auch das Ablaufdatum der aktuellen Version beim Anbieter angeben.
3. Prüfen Sie die Revision, geben Sie das lokale Passwort ein und genehmigen Sie die native Bestätigung. Der Richtlinienverlauf zeigt die 50 jüngsten Ereignisse mit Datum, Ergebnis und Versionen. Der Wertverlauf ist davon getrennt.

Die nächste Warnung berücksichtigt die zuerst eintretende Frist: das Alter der lokalen Version oder das angegebene Datum. Die Altersberechnung beginnt beim lokalen Speichern, das nach der Ausstellung erfolgt sein kann. Das angegebene Ablaufdatum gilt bis zum Ende des Tages nach Ortszeit und verfällt, wenn sich die Version ändert. Warten Sie nicht auf den letzten Tag, um Zugangsdaten zu tauschen, die früher ablaufen könnten. Der Bildschirm markiert außerdem Referenzen ohne Richtlinie ab 83 Tagen, mit Prüfung nach 90 Tagen. Das ist ein Altershinweis, ohne Löschen oder Ändern von Werten.

## Ein internes Geheimnis erzeugen {#gerar-um-segredo-de-uso-interno}

Verwenden Sie **Neues internes Geheimnis erzeugen** nur, wenn alle Seiten der Integration dieselbe Referenz lesen und Sie sie koordiniert neu starten können. Die letzte Komponente des Pfads muss `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` oder `landing_bff_service_token` sein. Der Name ist nur ein erster Filter. Prüfen Sie den Zweck und das vom Programm verlangte Format.

Die Option erzeugt 32 zufällige Bytes, dargestellt durch 64 hexadezimale Zeichen. Der Tresor authentifiziert die aktuelle Version, schreibt den Kandidaten, liest den Wert und prüft ihn innerhalb derselben Transaktion. Ein Fehler bricht das Schreiben ab. Die Prüfung umfasst die verknüpften Projekte, Umgebungen und Variablen. Änderungen an der Version oder den Verknüpfungen erfordern eine neue Prüfung. Um die Rotation vorzuziehen, verwenden Sie **Jetzt rotieren** bei einer bereits genehmigten Erzeugungsrichtlinie.

**Starten Sie die Verbraucher neu.** Bestehende Prozesse behalten die alte Umgebung. Die lokale Prüfung schützt das Schreiben, testet aber keine externen Dienste. Automatisieren Sie keine Integration, die keinen Übergang zwischen Versionen verträgt. Verwenden Sie für JWT, Datenverschlüsselung, Webhooks, Datenbanken und Passwörter von Drittanbietern Erinnerungen und das Verfahren des Ausstellers.

## OpenAI mit Dienstkonto {#openai-com-conta-de-servico}

Diese Integration ist optional und erfordert ein eigenes Dienstkonto in einem OpenAI-Projekt. Bevorzugen Sie die [Identitätsföderation](https://developers.openai.com/api/docs/guides/workload-identity-federation), wenn Ihre Umgebung auf dauerhafte administrative Zugangsdaten verzichten kann. VaultCenter 0.7.0 verwendet die [Admin API](https://developers.openai.com/api/docs/guides/api-keys), um eine neue Referenz anzulegen. Persönliche oder bereits vorhandene Schlüssel übernimmt es nicht. Prüfen Sie vor dem Aktivieren die Berechtigungen der Organisation und die Gültigkeitsgrenzen.

Das Beispiel verwendet fiktive Kennungen und gewährt nur das Lesen von Modellen. Prüfen Sie für eine echte Anwendung die nötigen Scopes und wiederholen Sie `--scope` für jede weitere Berechtigung. Die Rolle des Kontos und der Schlüssel müssen `api.model.read` erlauben. Geben Sie die administrativen Zugangsdaten niemals in Argumenten, Projektdateien oder im Chat an.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Prüfen Sie den Plan im lokalen Terminal. Die Genehmigung mit `ATIVAR` und dem Tresorpasswort autorisiert die erste Ausstellung sofort und die folgenden Tauschvorgänge. Geben Sie den administrativen Schlüssel nur im verborgenen Feld ein. Er wird in dieser Installation verschlüsselt gespeichert und liegt außerhalb der Verknüpfungen, des MCP und des portablen Backups.
2. Der Client verlangt eine Bestätigung der Gültigkeit, prüft das Projekt, den Inhaber und den Zustand und testet die Authentifizierung durch das Auflisten von Modellen. Diese Abfrage führt keine Inferenz aus. Der Anbieter kann die Scopes in der Antwort auslassen. Prüfen Sie die Berechtigungen auch im Dashboard, bevor Sie eine Zugriffsrichtlinie ändern.
3. Verknüpfen Sie `/local/managed/openai/exemplo` in der App. Testen Sie in jedem Projekt und jeder Umgebung einen autorisierten Befehl, der die Integration tatsächlich ausübt. Verwenden Sie im lokalen Starter eine Prüfung, die alle Verknüpfungen erhält. Der erste Zyklus wartet auf mindestens eine Verknüpfung und Erfolgseinträge mit der aktuellen Version.
4. Zur Frist stellt VaultCenter eine weitere Version aus, validiert und speichert sie. Die vorherige bleibt ausstehend. Starten Sie die übrigen Prozesse neu, bevor Sie die Prüfungen abschließen. **Ein Befehl mit Exitcode null pro Projekt und Umgebung belegt nicht, dass alle Prozesse migriert sind.** Eine erneute Prüfung der Authentifizierung und der Verknüpfungen geht dem ausschließlichen Widerruf des von VaultCenter erzeugten vorherigen Schlüssels voraus.
5. Das Ablaufdatum beim Anbieter gilt weiter, wenn der Computer ausgeschaltet bleibt, das Netzwerk ausfällt, der Schlüsselbund gesperrt ist oder ein Verbraucher aussteht. Wählen Sie eine Gültigkeit, die länger als das Intervall ist, mit genug Spielraum für Tests. Solange der vorherige Tausch aussteht, erfolgt keine weitere Ausstellung.

### Einen Fehler unterbrechen oder abgleichen {#interromper-ou-reconciliar-uma-falha}

Bestätigt der Anbieter eine Ausstellung oder Löschung nicht, beendet die Automatisierung die weiteren Versuche für diesen Vorgang. Prüfen Sie im Dashboard das Dienstkonto und den Namen `VaultCenter-<alias>-v<N>`. Eine unvollständige Antwort kann bedeuten, dass ein Schlüssel erstellt wurde. Stellen Sie fest, welche Version in Gebrauch ist, bevor Sie Zugangsdaten zurückziehen. Wiederholen Sie eine Ausstellung niemals blind.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

Das Deaktivieren verlangt Bestätigung und Passwort. Es entfernt die lokale administrative Autorisierung und lässt die bereits ausgestellten Schlüssel bestehen. Um nach dem Deaktivieren neu zu beginnen, prüfen Sie den Anbieter, verwenden Sie einen anderen Alias und migrieren Sie die Verknüpfungen. Nach dem Wiederherstellen eines Backups in einer anderen Installation bleibt der verschlüsselte Verlauf verfügbar, ohne die Richtlinien oder Autorisierungen des vorherigen Rechners zu importieren.

## Wann der Zeitplaner läuft {#quando-o-agendador-roda}

Bei geöffneter Desktop-App fragt der Zeitplaner die Richtlinien beim Start ab und danach alle 15 Minuten. Das Fenster darf gesperrt sein. Der Schlüsselbund der Sitzung muss verfügbar sein. Das Schließen der Anwendung beendet diesen Zeitplaner. Unter Linux prüft der optionale Benutzer-Timer stündlich, auch bei geschlossener Desktop-App. Das Update installiert oder aktiviert keinen Timer.

Der Befehl `vaultcenter-rotate tick --notify` verarbeitet die autorisierten Aktionen, die bereits fällig sind. **Er kann echte Tauschvorgänge durchführen.** Die Ausgabe enthält nur Zählungen. Die optionalen Benachrichtigungen verwenden `/usr/bin/notify-send`. Beide Ausführungsarten nutzen dieselbe Sperre, um gleichzeitige Zyklen zu vermeiden.

Um den optionalen Timer mit den Dateien des RPM- oder DEB-Pakets zu installieren, prüfen Sie den Inhalt der Units, bevor Sie sie aktivieren. Ersetzen Sie im portablen Paket die erste Zeile durch den entpackten Ordner. Gibt es unter `~/.local/bin` bereits eine ausführbare Datei mit demselben Namen, prüfen Sie ihre Herkunft, bevor Sie sie ersetzen.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Um den Timer zu stoppen, führen Sie `systemctl --user disable --now vaultcenter-rotate.timer` aus. Deaktivieren Sie außerdem die Richtlinie jedes Schlüssels, um die Ausführung durch die Desktop-App zu beenden. Der mitgelieferte Timer setzt den Standard-Datenordner unter Linux voraus.

Siehe auch [temporäre AWS-Sitzungen](temporary-sessions.md), [Fähigkeiten je Anbieter](providers.md) und [Sicherheitsgrenzen](security.md).
