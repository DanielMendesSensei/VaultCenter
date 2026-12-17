---
title: AWS Parameter Store
---

# AWS Parameter Store

Der lokale Tresor genügt, wenn Sie allein arbeiten. Um Schlüssel mit einem Team zu teilen, verbinden Sie ein Präfix des AWS Systems Manager Parameter Store. VaultCenter arbeitet mit hierarchischen Parametern vom Typ `SecureString` und überträgt nie Werte zwischen dem lokalen Tresor und AWS.

## Über die App verbinden {#conectar-pelo-app}

1. Richten Sie ein AWS-CLI-v2-Profil mit [auf das Projektpräfix beschränktem Zugriff](#exemplo-de-politica-de-leitura) ein. Öffnen Sie die Tresorauswahl und wählen Sie, ein Konto zu verbinden. Wählen Sie das Profil und die Region.
2. Prüfen Sie das Konto, das STS erkannt hat. Geben Sie dem Tresor einen Namen und einen Ordner an, zum Beispiel `/equipe/dev`. Verwenden Sie getrennte Tresore für das persönliche Konto und das der Organisation.
3. Wählen Sie unter **Schlüssel** einen vorhandenen Parameter oder erstellen Sie einen `SecureString`. Registrieren Sie unter **Projekte** den Ordner und die Umgebung. Verwenden Sie **Verknüpfen**, um den Pfad dem vom Programm erwarteten Namen zuzuordnen.
4. Zum Migrieren aus einer Datei öffnen Sie **.env-Datei importieren**. Prüfen Sie Namen, Duplikate und Ziele. Die Originaldatei bleibt erhalten, und der Import weigert sich, einen abweichenden Wert zu ersetzen.
5. Autorisieren Sie einen vertrauenswürdigen Befehl und führen Sie ihn aus. Der Prozess erhält die Variablen in seiner Umgebung und bei der nächsten Ausführung die aktualisierten Versionen.

Ein einzelner Parameter kann im selben Tresor mehr als ein Projekt versorgen.

| Projekt | Empfangene Variable | Quelle in SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indexer | `API_KEY` | `/equipe/dev/shared/model` |

Der Duplikatvergleich ist optional und läuft im Arbeitsspeicher. Die normale Schlüsselabfrage ruft nur Metadaten ab. Über den Verlauf lässt sich eine frühere Version als neue Version wiederherstellen. Das Ändern in SSM stellt den Schlüssel beim externen Anbieter weder aus noch widerruft es ihn. Dieselben Schritte im Terminal stehen unter [VaultCenter im Terminal](cli.md#conectar-uma-conta).

## Die Parameter in der Konsole finden {#encontrar-os-parametros-no-console}

Der Parameter Store ist Teil von AWS Systems Manager (SSM). Wählen Sie in der [Systems-Manager-Konsole](https://console.aws.amazon.com/systems-manager/parameters/) dasselbe Konto und dieselbe Region wie beim Tresor und öffnen Sie **Parameter Store**.

## Profile {#perfis}

Verwenden Sie eine Entwicklungsidentität mit begrenzten Berechtigungen. Für IAM Identity Center richten Sie das Profil mit `aws configure sso` ein und erneuern die Sitzung mit `aws sso login --profile equipe-dev`. Profile mit Konsolen-Login verwenden `aws login --profile equipe-dev`, sofern Ihre AWS-CLI-v2-Installation das unterstützt.

Die Desktop-App nutzt die AWS CLI im `PATH`, um Profile aufzulisten und die Anmeldung zu öffnen. Das Rust-SDK löst das gewählte Profil auf und prüft das Konto über STS. Profile, die von `credential_process` abhängen, werden nicht unterstützt. Verwenden Sie kommerzielle Regionen der Partition `aws`. Die Endpunkte für STS und SSM legt die Anwendung fest. Verwenden Sie keine benutzerdefinierten Endpunkte und keine Regionen in China.

## Beispiel für eine Leserichtlinie {#exemplo-de-politica-de-leitura}

Das Beispiel verwendet ein fiktives Konto. Passen Sie Region, Konto und Präfix an, bevor Sie Berechtigungen zuweisen. Beginnen Sie in einer Testumgebung. Prüfen Sie Berechtigungen, die andere Richtlinien bereits erteilen.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

Die Aktion [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) braucht `Resource: "*"`. Auch wenn der Bildschirm die Ergebnisse filtert, erlaubt diese Berechtigung, außerhalb der Anwendung Metadaten anderer Parameter der Region abzufragen. Legen Sie keine Geheimnisse in Namen oder Beschreibungen ab. Wenn die Namen selbst isoliert sein müssen, trennen Sie die Konten.

- Um Versionen abzufragen und wiederherzustellen, fügen Sie dem zweiten Block `ssm:GetParameterHistory` hinzu. Diese Berechtigung kann auch die aktuelle Version offenlegen. Behandeln Sie sie als Lesezugriff auf Geheimnisse.
- Zum Erstellen, Importieren, Aktualisieren oder Wiederherstellen fügen Sie dem zweiten Block `ssm:PutParameter` hinzu. Die Schreibprüfung setzt Lesezugriff voraus. Kein Ablauf verlangt eine Löschberechtigung.
- Vergleich und Ausführung nutzen `GetParameter` einzeln. Sie müssen weder `GetParametersByPath` freigeben noch breiten Zugriff auf alle Pfade.
- Prüfen Sie bei Parametern, die mit einem vom Kunden verwalteten KMS-Schlüssel geschützt sind, auch die Richtlinie dieses Schlüssels. Beschränken Sie die Berechtigungen auf den richtigen Schlüssel. Das Lesen erfordert `kms:Decrypt`, das Schreiben in Standard verwendet `kms:Encrypt` und in Advanced `kms:GenerateDataKey`. Siehe die [Dokumentation zur Verschlüsselung im Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- Neue Parameter verwenden die Stufe Standard. Um beim Schreiben einen eigenen Schlüssel zu erzwingen, geben Sie beim Verbinden des Arbeitsbereichs den vollständigen ARN des KMS-Schlüssels an oder verwenden `connect --kms-key-id ARN`. Der Schlüssel muss zur gewählten Region und zum gewählten Konto gehören. Fehlt der ARN, ist der Standard bei der Erstellung `alias/aws/ssm`. Aktualisierungen behalten den vorhandenen Schlüssel und die vorhandene Stufe bei und werden abgelehnt, wenn die Kennung vom verlangten ARN abweicht. Die Option migriert keine vorhandenen Parameter und beschränkt keine Lesezugriffe über KMS. Setzen Sie die Leseeinschränkung über IAM und die Schlüsselrichtlinie durch. Das Schreiblimit der Anwendung beträgt 4096 Byte.

Die Anwendung legt keine Benutzer an, ändert keine IAM-Richtlinien, gewährt keinen kontoübergreifenden Zugriff und richtet keine KMS-Schlüssel ein. Lesen Sie die [Hinweise zum Zugriff auf den Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html), bevor Sie das Schreiben aktivieren.
