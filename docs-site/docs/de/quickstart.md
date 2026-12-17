# Erste Schritte

Diese Anleitung führt von der ersten Entsperrung bis zu einem Programm, das den richtigen Schlüssel erhält. Sie dauert etwa zehn Minuten. Wenn Sie die App lieber zuerst in Aktion sehen möchten, beginnen Sie mit der [Demo mit Beispieldaten](#experimentar-com-dados-de-exemplo).

## Das lokale Passwort erstellen {#criar-a-senha-local}

Öffnen Sie VaultCenter in Ihrer grafischen Sitzung und legen Sie ein Passwort mit mindestens 12 Zeichen fest. Es entsperrt das Fenster und schützt sensible Vorgänge, in der App und im Terminal. Wer bereits Version 0.1 genutzt hat, meldet sich mit demselben Passwort an.

Beim ersten Start folgt die Sprache der des Systems. Zum Wechseln verwenden Sie die Sprachauswahl direkt auf dem Anmeldebildschirm oder später unter **Einstellungen**.

## Den ersten Schlüssel speichern {#guardar-a-primeira-chave}

1. Öffnen Sie unter **Lokaler Tresor** den Bereich **Schlüssel** und klicken Sie auf **Neuer Schlüssel**. Bei leerem Tresor heißt die Schaltfläche **Schlüssel erstellen**.
2. Wählen Sie unter **Tresorpfad** einen Namen, der den Zweck des Schlüssels beschreibt, zum Beispiel `/local/shared/model`. Fügen Sie den Wert unter **Schlüsselwert** ein.
3. Speichern Sie. Der Schlüssel erscheint in der Liste mit der Version `v1`.

Um den Wert später zu prüfen, zeigt **Schlüssel anzeigen** den Inhalt 15 Sekunden lang an, und **Schlüssel kopieren** versucht, die Kopie nach 30 Sekunden aus der Zwischenablage zu löschen. Beide Aktionen verlangen das lokale Passwort.

Um eine ganze Datei zu übernehmen, verwenden Sie **.env-Datei importieren**. Die App zeigt die Namen an, weist auf Duplikate hin und lässt Sie das Ziel jeder Variable wählen. Die Originaldatei bleibt unverändert, und der Import weigert sich, einen bereits gespeicherten abweichenden Wert zu ersetzen.

!!! warning "Der Schlüsselbund muss verfügbar sein"
    Unter Linux nutzt der Tresor den Secret Service der Sitzung, etwa den GNOME Keyring. Meldet die App, dass der Schlüsselbund nicht verfügbar ist, entsperren Sie ihn und versuchen Sie es erneut. Siehe [Fehlerbehebung](troubleshooting.md#chaveiro-indisponivel).

## Den Schlüssel mit einem Projekt verknüpfen {#ligar-a-chave-a-um-projeto}

1. Registrieren Sie unter **Projekte** den Projektordner und die Umgebung, normalerweise `dev`.
2. Klicken Sie auf **Verknüpfen** und ordnen Sie den vom Programm erwarteten Namen, etwa `MODEL_KEY`, dem Pfad `/local/shared/model` zu.
3. Wiederholen Sie das bei Bedarf in einem anderen Projekt. Jedes Projekt kann für denselben Schlüssel einen anderen Namen verwenden.

| Projekt | Empfangene Variable | Quelle |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indexer | `API_KEY` | `/local/shared/model` |

## Autorisieren und ausführen {#autorizar-e-executar}

VaultCenter übergibt Werte nur an einen Befehl, den Sie geprüft haben. Kontrollieren Sie vor der Autorisierung die ausführbare Datei, den Ordner und die Argumente. Die Autorisierung gilt für begrenzte Zeit und verfällt von selbst, wenn Sie den Ordner oder die Verknüpfungen des Projekts ändern.

Im Terminal sieht der Ablauf so aus:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Das Programm erhält die Variablen in seiner Umgebung. Wenn der Schlüssel eine neue Version bekommt, erhält es sie bei der nächsten Ausführung. Der Befehl `vaultcenter -p editor doctor` zeigt, wer noch die alte Version hat. Details stehen unter [VaultCenter im Terminal](cli.md#autorizar-e-executar).

## Das erste Backup erstellen {#criar-o-primeiro-backup}

Öffnen Sie **Einstellungen → Backup erstellen**, bestätigen Sie das Passwort und wählen Sie eine Wiederherstellungsphrase mit mindestens 16 Zeichen. Bewahren Sie die Datei `.vcbackup` auf einem anderen Gerät auf und die Phrase an einem anderen Ort.

!!! danger "Das Passwort allein stellt nichts wieder her"
    Die Werte hängen von dem Schlüssel ab, der im Systemschlüsselbund liegt. Geht der ursprüngliche Schlüsselbund verloren und gibt es kein wiederherstellbares Backup, bringt das VaultCenter-Passwort die Werte nicht zurück. Die [Anleitung zum lokalen Tresor](local-vault.md#criar-uma-copia) erklärt, wie Sie die Wiederherstellung testen.

## Mit Beispieldaten ausprobieren {#experimentar-com-dados-de-exemplo}

Wählen Sie auf dem ersten Bildschirm **Mit Beispieldaten ausprobieren**. Die Demo verwendet synthetische Werte, ruft AWS nicht auf, öffnet keine Geheimnisdateien und startet keine Programme.

1. Wählen Sie **OpenAI**. Die beiden Projekte nutzen denselben Schlüssel unter verschiedenen Namen.
2. Klicken Sie auf **Rotation simulieren**. Die Version des Schlüssels rückt vor, und beide Projekte werden als veraltet markiert.
3. Klicken Sie nur bei einem Projekt auf **Neu starten**. Vergleichen Sie die Versionen und öffnen Sie **Verlauf**, um eine Wiederherstellung zu simulieren.

Die Demo speichert den Zustand zwischen den Sitzungen. Dasselbe Szenario gibt es im Terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Nächste Schritte {#proximos-passos}

- Lernen Sie das Vokabular der App unter [Konzepte](concepts.md) kennen.
- Verbinden Sie ein AWS-Konto, um Schlüssel mit dem Team zu teilen, unter [AWS Parameter Store](aws.md).
- Lassen Sie einen KI-Agenten Schlüssel anfragen, ohne die Werte zu sehen, unter [Agenten und MCP](agents.md).
- Richten Sie Fristerinnerungen unter [Rotation und Warnungen](rotation.md) ein.
