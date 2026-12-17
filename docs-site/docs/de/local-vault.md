---
title: Lokaler Tresor
---

# Lokaler Tresor und Wiederherstellung

Wie Sie Entwicklungsprogramme unter Linux anbinden, steht unter [lokale Anwendungsautorisierungen](local-apps.md).

## Erster Start {#primeira-abertura}

Öffnen Sie VaultCenter in Ihrer grafischen Sitzung. Das lokale Passwort mit mindestens 12 Zeichen steuert das Entsperren und die geschützten Vorgänge. Das Betriebssystem bewahrt für jede Installation einen zufälligen Verschlüsselungsschlüssel auf. Die Anwendung verlangt weder Registrierung noch Server noch AWS-Profil. Beim ersten Zugriff auf den Tresor kann die Aufforderung erscheinen, den Schlüsselbund der Sitzung zu entsperren.

| System | Schlüsselbund-Dienst | Validierung |
| --- | --- | --- |
| Linux | Secret Service über die D-Bus-Sitzung, etwa GNOME Keyring | Unter Fedora getestet |
| macOS | Keychain | Integration konfiguriert, nativer Test steht aus |
| Windows | Anmeldeinformationsverwaltung | Integration konfiguriert, nativer Test steht aus |

Ist der Schlüsselbund nicht verfügbar, prüfen Sie die Anmeldung in der grafischen Sitzung, entsperren Sie den Schlüsselbund und versuchen Sie es erneut. Die Anwendung weigert sich, Werte ohne Schutz zu speichern. Ist der ursprüngliche Schlüsselbund-Eintrag verschwunden, bewahren Sie den alten Ordner auf und verwenden Sie ein Backup in einer anderen Installation. Das Löschen des Katalogs oder eine Neuinstallation stellt den Schlüssel nicht wieder her.

## Eine Kopie erstellen {#criar-uma-copia}

1. Wählen Sie **Lokaler Tresor** und öffnen Sie **Einstellungen → Backup erstellen**.
2. Bestätigen Sie das lokale Passwort. Wählen Sie eine lange, einzigartige Wiederherstellungsphrase mit mindestens 16 Zeichen und bestätigen Sie sie.
3. Wählen Sie eine neue Datei mit der Endung `.vcbackup`. Bewahren Sie die Kopie auf einem anderen Gerät auf und die Phrase getrennt davon. Aktualisieren Sie die Kopie nach dem Tausch von Schlüsseln.
4. Zum Testen stellen Sie die Kopie in einem leeren Tresor wieder her. Prüfen Sie die Anzahl der Schlüssel und die Versionen im Verlauf.

Die Datei enthält Pfade, Werte, Versionsnummern und Daten aller lokalen Versionen. Nicht im Backup enthalten sind AWS-Profile, SSM-Parameter, der Systemschlüssel, der Passwortprüfer, Ereignisse, Ordner, Projekte, Verknüpfungen und autorisierte Befehle. Verwenden Sie das [Referenzmanifest](cli.md#transportar-apenas-referencias), wenn Sie auch Verknüpfungen transportieren müssen. Prüfen Sie jedes Projekt, bevor Sie Befehle wieder autorisieren.

## Auf einem anderen Computer wiederherstellen {#recuperar-em-outro-computador}

Richten Sie das Passwort der neuen Installation ein. Wählen Sie auf dem Bildschirm des leeren lokalen Tresors **Backup wiederherstellen**. Geben Sie das Passwort dieser Installation und die Phrase ein, die die Kopie geschützt hat. Wählen Sie die Datei und bestätigen Sie. Die Wiederherstellung prüft die Echtheit der Datei, verschlüsselt alle Versionen mit dem Schlüssel des Ziels neu und schreibt den gesamten Bestand in einer Transaktion. Eine falsche Phrase, eine beschädigte Datei oder ein Tresor mit Schlüsseln brechen den Vorgang ab.

Hat der ursprüngliche Computer den Zugriff auf den Schlüsselbund verloren, bewahren Sie die alten Dateien auf. Sie können eine andere Installation öffnen, ohne sie zu überschreiben. Wählen Sie unter Linux ein neues Verzeichnis und verwenden Sie beim Zurückkehren zu dieser Installation immer denselben absoluten Pfad.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

Das VaultCenter-Passwort, die Datenbankdatei oder eine Kopie ohne die Phrase genügen nicht, um die Werte wiederherzustellen. Veröffentlichen Sie das Backup nicht, auch nicht verschlüsselt.

## Automatische Kopien unter Linux {#copias-automaticas-no-linux}

Der [optionale Dienst für S3](s3-backup.md) erzeugt Kopien, die sich mit derselben Phrase der Serie wiederherstellen lassen. Die Aktivierung erfordert eine aktuelle Kopie, das lokale Passwort und eine unabhängige Autorisierung im Terminal. Der Dienst muss separat installiert und konfiguriert werden.

## Von Version 0.1 aktualisieren {#atualizar-da-versao-0-1}

Die App behält die Kontoregistrierungen, die Projekte, die Referenzen und das Passwort bei. Der lokale Tresor beginnt leer. Hieß ein AWS-Konto bereits `local`, wählt die Anwendung den nächsten freien Namen, etwa `local-2`. In der CLI wählt das Weglassen von `-w` immer den Tresor des Geräts. Die lokalen Pfade beginnen mit `/local/`.

Beim ersten Öffnen des Katalogs entfernt die App alte Genehmigungen echter Befehle und begrenzt den Verlauf auf die letzten 200 Ereignisse pro Tresor. Die Berechtigungen der synthetischen Demodatenbank können von 0644 auf 0600 gesenkt werden. Für einen wiederhergestellten echten Katalog verlangt die App unter Linux einen privaten Benutzerordner, normalerweise 0700, und private Dateien, normalerweise 0600. Prüfen Sie den Eigentümer und die Herkunft eines Backups, bevor Sie Berechtigungen korrigieren. Links auf diese Dateien werden nicht akzeptiert.

## Format der Version 1 {#formato-da-versao-1}

Die Werte in SQLite verwenden XChaCha20-Poly1305 mit einem 256-Bit-Schlüssel und einer zufälligen 192-Bit-Nonce pro Schreibvorgang. Die Authentifizierung bindet jeden Wert an die Identität der Installation, den Pfad, die Version und das Datum. Namen, Versionen und Daten sind in der lokalen Datenbank sichtbar. Die Prüfung schützt die gelesenen Einträge, verhindert aber nicht, dass jemand mit Kontrolle über die Festplatte eine Datei löscht oder eine frühere Version der gesamten Datenbank wieder einspielt.

Das Backup mit bis zu 64 MiB beginnt mit `VCBACK01`, einem 16-Byte-Salt und einer 24-Byte-Nonce. Der Salt wird bei jedem manuellen Backup und einmal pro automatischer Serie neu ausgewürfelt. Jede Datei erhält eine neue zufällige Nonce. Das Profil Argon2id v19 verwendet 64 MiB, drei Iterationen, eine Lane und eine Ausgabe von 32 Byte. Der gesamte Inhalt wird mit XChaCha20-Poly1305 authentifiziert. Die Anwendung öffnet die Datei im Arbeitsspeicher und schreibt keine temporäre Klartextdatei.
