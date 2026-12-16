# Fehlerbehebung

Häufige Probleme, was sie bedeuten und was zu tun ist. Steht Ihr Fall nicht hier, öffnen Sie ein [Issue auf GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) mit fiktiven Daten. Nutzen Sie bei Sicherheitslücken den [privaten Kanal](security.md#comunicar-problemas).

## Schlüsselbund nicht verfügbar {#chaveiro-indisponivel}

Der lokale Tresor bewahrt den Verschlüsselungsschlüssel im System-Schlüsselbund auf. Unter Linux erfordert das eine grafische Sitzung mit Secret Service, etwa GNOME Keyring.

1. Prüfen Sie, ob Sie sich über die grafische Sitzung angemeldet haben und nicht nur per SSH.
2. Entsperren Sie den Schlüsselbund und versuchen Sie es erneut.
3. Ist der Schlüsselbund-Eintrag verschwunden, löschen Sie den Katalog nicht und installieren Sie die App nicht neu: Das stellt den Schlüssel nicht wieder her. Bewahren Sie den alten Ordner auf und stellen Sie ein Backup in einer getrennten Installation wieder her, wie die [Anleitung zum lokalen Tresor](local-vault.md#recuperar-em-outro-computador) zeigt.

## Die App öffnet sich nicht: glibc-Version {#o-app-nao-abre-versao-da-glibc}

Die veröffentlichten Builds erfordern glibc 2.39 oder neuer. Ältere Distributionen zeigen einen Fehler mit `GLIBC_2.39 not found`. Aktualisieren Sie die Distribution oder [kompilieren Sie aus dem Quellcode](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

Die RPM- und DEB-Pakete legen die CLI in `/usr/lib/vaultcenter/bin` ab, außerhalb des `PATH`. Legen Sie einen Link in `~/.local/bin` an, wie in der [Installation](install.md#instalar) gezeigt.

## Der Agent sieht die VaultCenter-Werkzeuge nicht {#o-agente-nao-ve-as-ferramentas}

Mit der privaten Projektzuordnung bietet der MCP-Server nur dann Werkzeuge an, wenn der Prozess in einem registrierten Ordner startet. Außerhalb der Zuordnung bleibt er absichtlich ohne Werkzeuge.

- Prüfen Sie, ob der Client die Sitzung im Projektordner geöffnet hat.
- Prüfen Sie, ob der Ordner in `~/.config/vaultcenter/projects.json` steht.
- Starten Sie nach dem Ändern von Verknüpfungen die MCP-Sitzung neu. Die alte Sitzung behält die vorherige Revision.

Details stehen unter [Agenten und MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## Die KI-Anfrage ist verschwunden {#o-pedido-da-ia-sumiu}

Ausstehende Anfragen laufen nach 15 Minuten ab. Bitten Sie den Agenten erneut und öffnen Sie **KI-Anfragen** im entsprechenden Tresor. Erscheint die Prüfkarte nicht im Chat, verwenden Sie **Lokaler Tresor → KI-Anfragen → Stapel prüfen**.

## Die Karte erscheint ohne Schaltflächen {#o-cartao-aparece-sem-botoes}

In den Versionen 0.6.0 und 0.7.0 bleibt die Karte der MCP App bei "Review in VaultCenter" stehen, ohne **Auf diesem Computer prüfen**. Der Client blockiert das Skript der Karte, weil dessen Hash in der Sicherheitsrichtlinie (CSP) der Karte in diesen Versionen veraltet war. Version 0.7.1 behebt den Fehler: Aktualisieren Sie VaultCenter und starten Sie den KI-Client neu. Bis zum Update bleibt die Anfrage gültig: Öffnen Sie in der App **Lokaler Tresor → KI-Anfragen** und genehmigen Sie dort.

## Die Projektauswahl erscheint nicht {#o-seletor-de-projeto-nao-aparece}

Der Modus `--choose-project`, der in Clients ohne festen Ordner wie Claude Desktop verwendet wird, öffnet die Auswahl über Zenity. Installieren Sie Zenity und prüfen Sie, ob der Client in Ihrer grafischen Sitzung läuft.

## `doctor` endet mit Code 2 {#doctor-termina-com-codigo-2}

Die Diagnose verwendet drei Exitcodes:

| Code | Bedeutung |
| --- | --- |
| `0` | Alles aktuell. |
| `2` | Ein Name fehlt oder ein Programm lief mit einer alten Version. Starten Sie das Programm neu oder prüfen Sie die Verknüpfungen. |
| `1` | Die Abfrage ist fehlgeschlagen, zum Beispiel wegen einer abgelaufenen AWS-Sitzung. |

## Die Ausführung wurde abgelehnt {#a-execucao-foi-recusada}

Eine Autorisierung verfällt, wenn sich der Ordner, eine Verknüpfung oder die ausführbare Datei ändert. Der Kern vergleicht bei jeder Ausführung den SHA-256 der ausführbaren Datei, sodass auch ein Update des Programms eine neue Genehmigung verlangt. Prüfen Sie den Befehl und autorisieren Sie erneut.

Außerhalb eines interaktiven Terminals läuft die Ausführung im eingeschränkten Modus: ohne Eingabe und ohne Ausgabe, mit einem Limit von fünf Minuten.

## Die AWS-Sitzung ist abgelaufen {#a-sessao-aws-expirou}

Erneuern Sie die Anmeldung des Profils mit `aws sso login --profile <perfil>` oder `aws login --profile <perfil>` und versuchen Sie es erneut. Profile, die von `credential_process` abhängen, werden nicht unterstützt, ebenso wenig Regionen in China. Siehe [AWS Parameter Store](aws.md#perfis).

## Der Import hat einen Wert abgelehnt {#a-importacao-recusou-um-valor}

Der Import ersetzt keinen abweichenden Wert, der im Ziel bereits gespeichert ist. Wählen Sie einen anderen Pfad oder prüfen Sie, welcher der beiden stimmt, bevor Sie eine neue Version schreiben. Unterbricht ein Netzwerkfehler mehrere Erstellungen in AWS, prüfen Sie `list` und `audit`, bevor Sie wiederholen.

## Eine Übersetzung wirkt falsch {#uma-traducao-parece-errada}

Die Übersetzungen der App und dieser Dokumentation wurden mit KI erstellt und noch nicht von Muttersprachlern geprüft. In den Dialogen der App zeigt die Schaltfläche **English** den Referenztext. Prüfen Sie vor dem Genehmigen den Ordner, die Umgebung, die Aktion und das Ziel. Korrekturen sind willkommen; siehe [Sprachen](languages.md#como-contribuir).
