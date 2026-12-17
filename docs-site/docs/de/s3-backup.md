---
title: Backup in S3
---

# Portable Backups in S3 unter Linux

Der Dienst begleitet den lokalen Tresor, solange der Benutzer angemeldet ist. Nach einem Schreibvorgang in SQLite wartet er zwei Sekunden, vergleicht den Zustand mit dem letzten bestätigten Upload und erstellt eine Kopie, wenn es Änderungen gibt. Die Prüfung läuft auch nach der Anmeldung und ungefähr alle fünf Minuten. Schnelle Änderungen können eine einzige Kopie mit mehreren Schlüsselversionen erzeugen.

Die Datei behält das Format `VCBACK01`. Verwenden Sie dieselbe Wiederherstellungsphrase wie für die Kopie, die Sie beim Aktivieren der Serie gewählt haben. Zum Wiederherstellen laden Sie die gewünschte Version herunter und öffnen **Backup wiederherstellen** in einem leeren Tresor. Die Kopie enthält Referenzen, Werte und den Versionsverlauf. Die Projektmanifeste und die Ausführungsberechtigungen bleiben getrennt. Der Dienst kopiert weder die SQLite-Datenbank noch Authentifizierungsdaten oder Schlüsselbund-Einträge zu AWS.

## Erstinstallation {#primeira-instalacao}

Diese Konfiguration ist optional. Das Installationsprogramm erstellt keine Konten, Buckets oder IAM-Benutzer. Es verwendet den lokalen Standardtresor in einer grafischen Linux-Sitzung mit systemd für Benutzer und entsperrtem Secret Service. Hat der Rechner den Dienst bereits, prüfen Sie seinen Zustand im Abschnitt [Betrieb](#operacao-no-computador-configurado). Wiederholen Sie die Installation nicht über der bestehenden Konfiguration.

1. Erstellen Sie in VaultCenter eine aktuelle portable Kopie und prüfen Sie die Wiederherstellung in einem leeren Tresor. Bewahren Sie die Phrase getrennt auf. Vermeiden Sie bis zum Ende der Konfiguration, Schlüssel zu bearbeiten.
2. Richten Sie im AWS-Zielkonto einen privaten S3-Bucket für allgemeine Zwecke ein, mit deaktivierten ACLs, allen Sperren für öffentlichen Zugriff, SSE-S3 und [aktiviertem Versioning](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Warten Sie nach dem erstmaligen Aktivieren des Versionings 15 Minuten. Verwenden Sie einen Namen ohne Punkte. Das Objekt `portable/VaultCenter.vcbackup` muss frei sein. Verwenden Sie für jeden Tresor einen anderen Bucket.
3. Erstellen Sie einen eigenen IAM-Benutzer nur für den Upload, ohne benutzerdefinierten Pfad, Konsolenanmeldung, Gruppen oder weitere Berechtigungen. Ersetzen Sie unten `meu-bucket-de-backup` durch den gewählten Namen und weisen Sie dem Benutzer die Richtlinie zu. Erstellen Sie einen eigenen Zugriffsschlüssel und halten Sie sich bereit, ihn im Terminal einzugeben. Verwenden Sie keine administrativen Zugangsdaten.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Prüfen Sie, ob Sie Python 3.11 oder neuer, `/usr/bin/secret-tool`, `/usr/bin/systemctl` und die AWS CLI v2 unter `~/.local/bin/aws` haben. Nutzen Sie die AWS CLI v2 bereits unter einem anderen Pfad, legen Sie am erwarteten Ort einen Link auf diese ausführbare Datei an. Verwenden Sie dasselbe Linux-Konto, dem der Tresor gehört, ohne `sudo`.
5. Wechseln Sie bei installiertem RPM oder DEB nach `/usr/lib/vaultcenter`. Wechseln Sie beim vollständigen Paket `.tar.gz` in den entpackten Ordner, der `bin/` und `scripts/` enthält. Führen Sie den folgenden Befehl in Bash aus. Die ersten vier Felder bezeichnen das Ziel. Keines davon ist die ID des Zugriffsschlüssels.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Prüfen Sie das Ziel, geben Sie `ATIVAR` ein und geben Sie das lokale Passwort und die Phrase der Kopie in den verborgenen Feldern an. Geben Sie anschließend die ID und den geheimen IAM-Zugriffsschlüssel in die beiden verborgenen Felder des Installationsprogramms ein. Geben Sie diese Werte niemals in der Befehlszeile an. Der erste Upload verwendet die geprüfte Kopie selbst. Der Monitor wird erst aktiviert, nachdem S3 das Schreiben bestätigt hat.

Weist das Installationsprogramm darauf hin, dass ein Fortsetzen möglich ist, wiederholen Sie den Befehl mit denselben Parametern und `--resume` in derselben Distribution. Existiert das Objekt bereits ohne lokalen Beleg, prüfen Sie die Version und die Datei in AWS, bevor Sie es erneut versuchen. Der erste Upload ersetzt nie ein bestehendes Objekt.

## Autorisierung und Grenzen {#autorizacao-e-limites}

- Die Autorisierung ist lokal und unabhängig von MCP. Der Befehl `vaultcenter-backup enable` verlangt eine Bestätigung im Terminal, das lokale Passwort und die Phrase eines bereits getesteten Backups. Er authentifiziert die Datei und vergleicht ihren Inhalt mit dem Tresor, bevor er autorisiert.
- Die Serie verwendet einen neuen Argon2id-Salt. VaultCenter speichert nur den Salt und den abgeleiteten Schlüssel der Serie, verschlüsselt mit dem Systemschlüssel und gebunden an die Identität des Tresors und das S3-Ziel. Jede Datei verwendet eine zufällige 192-Bit-Nonce und XChaCha20-Poly1305. Das Passwort und die Wiederherstellungsphrase bleiben außerhalb der Konfiguration.
- Der abgeleitete Schlüssel erlaubt es, die automatischen Kopien dieser Serie zu öffnen. Schützen Sie die lokale Sitzung und den Schlüsselbund. Der Prozess, der die Dateien erzeugt, muss im Arbeitsspeicher auf die Werte zugreifen. Die S3-Integration erhält die verschlüsselte Datei.
- Die Autorisierung gilt, bis sie widerrufen wird. Ein neues manuelles Backup oder das Ändern des lokalen Passworts ändert die Phrase der automatischen Serie nicht. Um die Phrase zu ersetzen, widerrufen Sie den Zugriff und autorisieren Sie eine neue Serie mit einer aktuellen Kopie desselben Tresors. Die alten Versionen erfordern weiterhin die Phrase, mit der sie erstellt wurden.
- Der Absender verwendet dedizierte Zugangsdaten im Secret Service und einen versiegelten anonymen Deskriptor für die AWS CLI. Er verwendet nicht das administrative Profil des Rechners. Die erforderliche IAM-Berechtigung ist `s3:PutObject` auf das Objekt `portable/VaultCenter.vcbackup`, mit HTTPS und SSE-S3 AES256. Gewähren Sie dem Absender kein Lesen, Auflisten oder Löschen. Die Wiederherstellung erfordert eine getrennte Anmeldung mit Leseberechtigung.
- Verwenden Sie einen privaten Bucket mit deaktivierten ACLs, aktiviertem Versioning und Sperre des öffentlichen Zugriffs. Das System prüft das Konto und den Benutzer über STS, den erwarteten Eigentümer des Buckets, die SHA-256-Prüfsummenantwort und die Versionskennung. Die lokale Datei und der Beleg werden erst nach der Bestätigung von S3 aktualisiert. Eine verlorene Antwort kann beim erneuten Senden eine neue Version verursachen.
- Das Versioning bewahrt frühere Generationen auf. Eine Person mit administrativer Macht kann sie dennoch entfernen. Der Dienst verwendet kein Object Lock und legt weder Ablauf noch automatisches Löschen fest.

## Betrieb auf dem eingerichteten Computer {#operacao-no-computador-configurado}

Der Hilfsbefehl `vaultcenter-backup` wird unter Linux separat kompiliert. Die Installation des Dienstes ist optional und lokal. Die Standardanwendung aktiviert kein AWS-Konto und erstellt keine Cloud-Ressourcen.

| Komponente | Ort |
| --- | --- |
| Autorisierungsbefehl | `~/.local/bin/vaultcenter-backup` |
| Generator und Absender | `~/.local/libexec/vaultcenter-backup` und `~/.local/libexec/vaultcenter-s3.py` |
| Private Konfiguration | `~/.config/vaultcenter-s3/config.json` |
| Zuletzt bestätigte Kopie | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| S3-Beleg | `~/.local/state/vaultcenter-s3/latest.json` |
| Benutzer-Units | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

Der Beleg hält das UTC-Datum, die Zählungen, die S3-Versionskennung, das Ziel und den Digest der verschlüsselten Datei fest. Die Markierung `~/.local/state/vaultcenter-s3/pending` zeigt einen Fehler beim letzten Versuch an. Bei geöffneter Sitzung zeigt der Dienst höchstens einmal pro Stunde eine Fehlerbenachrichtigung. Eine Kopie ohne Änderungen erzeugt keinen Datenverkehr zu AWS.

Um den Monitor und die jüngsten Versuche zu prüfen, verwenden Sie

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Um die Uploads zu pausieren, verwenden Sie

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Um fortzufahren, solange die Autorisierung noch gültig ist, verwenden Sie

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Um die Serie zu beenden, pausieren Sie die Uploads und führen Sie im lokalen Terminal `vaultcenter-backup revoke` aus. Der Befehl entfernt die verschlüsselte Autorisierung. Die früheren Backups bleiben erhalten. Wenn Sie den Rechner endgültig ausmustern, deaktivieren Sie auch die dedizierten Zugangsdaten in IAM und entfernen Sie den Eintrag im Secret Service. Das Widerrufen des lokalen Zugriffs macht Netzwerkzugangsdaten nicht ungültig.

## Isolierter Test {#teste-isolado}

Der Test verwendet einen temporären Ordner im Arbeitsspeicher, einen anderen Schlüsselbund und eine Simulation der S3-API ohne Netzwerkverbindung. Er erfordert Linux, Bubblewrap, GNOME Secret Service, D-Bus, Python 3 und pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
