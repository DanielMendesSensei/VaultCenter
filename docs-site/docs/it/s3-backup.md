---
title: Backup su S3
---

# Backup portatili su S3 da Linux

Il servizio segue il vault locale finché l'utente è connesso. Dopo una scrittura in SQLite, attende due secondi, confronta lo stato con l'ultimo invio confermato e crea una copia quando ci sono modifiche. La verifica gira anche dopo l'accesso e circa ogni cinque minuti. Modifiche rapide possono generare una sola copia con più versioni delle chiavi.

Il file mantiene il formato `VCBACK01`. Usa la stessa frase di recupero della copia che hai scelto quando hai attivato la serie. Per ripristinare, scarica la versione desiderata e apri **Ripristina backup** in un vault vuoto. La copia contiene riferimenti, valori e cronologia delle versioni. I manifesti dei progetti e i permessi di esecuzione restano separati. Il servizio non copia su AWS il database SQLite, i dati di autenticazione né le voci del portachiavi.

## Prima installazione {#primeira-instalacao}

Questa configurazione è opzionale. L'installer non crea account, bucket né utenti IAM. Usa il vault locale predefinito in una sessione grafica Linux con systemd utente e Secret Service sbloccato. Se la macchina ha già il servizio, controlla il suo stato nella sezione [Operatività](#operacao-no-computador-configurado). Non ripetere l'installazione sopra la configurazione esistente.

1. In VaultCenter, crea una copia portatile aggiornata e verifica il ripristino in un vault vuoto. Conserva la frase separatamente. Finché non finisci la configurazione, evita di modificare le chiavi.
2. Nell'account AWS di destinazione, prepara un bucket S3 privato di uso generale, con ACL disattivate, tutti i blocchi dell'accesso pubblico, SSE-S3 e [versionamento attivo](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Attendi 15 minuti dopo aver attivato il versionamento per la prima volta. Usa un nome senza punti. L'oggetto `portable/VaultCenter.vcbackup` deve essere libero. Usa un bucket diverso per ogni vault.
3. Crea un utente IAM esclusivo per l'invio, senza percorso personalizzato, accesso alla console, gruppi né altri permessi. Sostituisci `meu-bucket-de-backup` qui sotto con il nome scelto e assegna la policy all'utente. Crea una chiave di accesso esclusiva e preparati a digitarla nel terminale. Non usare una credenziale amministrativa.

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

4. Verifica di avere Python 3.11 o superiore, `/usr/bin/secret-tool`, `/usr/bin/systemctl` e AWS CLI v2 in `~/.local/bin/aws`. Se usi già AWS CLI v2 in un altro percorso, crea un collegamento a quell'eseguibile nella posizione attesa. Usa lo stesso account Linux che possiede il vault, senza `sudo`.
5. Con RPM o DEB installato, entra in `/usr/lib/vaultcenter`. Con il pacchetto completo `.tar.gz`, entra nella cartella estratta che contiene `bin/` e `scripts/`. Esegui il comando qui sotto in Bash. I primi quattro campi identificano la destinazione. Nessuno di essi è l'ID della chiave di accesso.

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

Controlla la destinazione, digita `ATIVAR` e fornisci la password locale e la frase della copia nei campi nascosti. Poi digita l'ID e la chiave segreta di accesso IAM nei due campi nascosti dell'installer. Non mettere mai questi valori nella riga di comando. Il primo invio usa la copia stessa già verificata. Il monitor si attiva solo dopo che S3 ha confermato la scrittura.

Se l'installer indica che è possibile riprendere, ripeti il comando con gli stessi parametri e `--resume` nella stessa distribuzione. Se l'oggetto esiste già senza una ricevuta locale, controlla la versione e il file su AWS prima di qualsiasi nuovo tentativo. Il primo invio non sostituisce mai un oggetto esistente.

## Autorizzazione e limiti {#autorizacao-e-limites}

- L'autorizzazione è locale e indipendente dall'MCP. Il comando `vaultcenter-backup enable` chiede la conferma nel terminale, la password locale e la frase di un backup già testato. Autentica il file e ne confronta il contenuto con il vault prima di autorizzare.
- La serie usa un nuovo salt Argon2id. VaultCenter conserva solo il salt e la chiave derivata della serie, crittografati con la chiave di sistema e legati all'identità del vault e alla destinazione S3. Ogni file usa un nonce casuale a 192 bit e XChaCha20-Poly1305. La password e la frase di recupero restano fuori dalla configurazione.
- La chiave derivata permette di aprire le copie automatiche di quella serie. Proteggi la sessione locale e il portachiavi. Il processo che genera i file deve accedere ai valori in memoria. L'integrazione con S3 riceve il file crittografato.
- L'autorizzazione dura fino alla revoca. Fare un nuovo backup manuale o cambiare la password locale non cambia la frase della serie automatica. Per sostituire la frase, revoca l'accesso e autorizza una nuova serie con una copia recente dello stesso vault. Le versioni vecchie continuano a richiedere la frase che le ha originate.
- Il mittente usa una credenziale dedicata nel Secret Service e un descrittore anonimo sigillato per AWS CLI. Non usa il profilo amministrativo della macchina. L'autorizzazione IAM necessaria è `s3:PutObject` sull'oggetto `portable/VaultCenter.vcbackup`, con HTTPS e SSE-S3 AES256. Non concedere al mittente lettura, elenco né eliminazione. Il ripristino richiede un accesso separato con permesso di lettura.
- Usa un bucket privato, con ACL disattivate, versionamento attivo e blocco dell'accesso pubblico. Il sistema verifica l'account e l'utente tramite STS, il proprietario atteso del bucket, la risposta del checksum SHA-256 e l'identificatore di versione. Il file e la ricevuta locali vengono aggiornati solo dopo la conferma di S3. Una risposta persa può causare una nuova versione al reinvio.
- Il versionamento conserva le generazioni precedenti. Una persona con potere amministrativo può comunque rimuoverle. Il servizio non usa Object Lock e non definisce scadenza né eliminazione automatica.

## Operatività sul computer configurato {#operacao-no-computador-configurado}

Il comando ausiliario `vaultcenter-backup` viene compilato separatamente su Linux. L'installazione del servizio è opzionale e locale. L'applicazione standard non attiva un account AWS né crea risorse nel cloud.

| Componente | Posizione |
| --- | --- |
| Comando di autorizzazione | `~/.local/bin/vaultcenter-backup` |
| Generatore e mittente | `~/.local/libexec/vaultcenter-backup` e `~/.local/libexec/vaultcenter-s3.py` |
| Configurazione privata | `~/.config/vaultcenter-s3/config.json` |
| Ultima copia confermata | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Ricevuta di S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Unità utente | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

La ricevuta registra la data UTC, i conteggi, l'identificatore della versione S3, la destinazione e il digest del file crittografato. Il marcatore `~/.local/state/vaultcenter-s3/pending` indica un errore nell'ultimo tentativo. Con la sessione aperta, il servizio mostra una notifica di errore al massimo una volta all'ora. Una copia senza modifiche non genera traffico verso AWS.

Per controllare il monitor e i tentativi recenti, usa

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Per mettere in pausa gli invii, usa

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Per riprendere mentre l'autorizzazione è ancora valida, usa

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Per annullare la serie, metti in pausa gli invii ed esegui `vaultcenter-backup revoke` nel terminale locale. Il comando rimuove l'autorizzazione crittografata. I backup precedenti restano. Quando ritiri definitivamente la macchina, disattiva anche la credenziale dedicata in IAM e rimuovi la voce dal Secret Service. Revocare l'accesso locale non invalida le credenziali di rete.

## Test isolato {#teste-isolado}

Il test usa una cartella temporanea in memoria, un altro portachiavi e una simulazione dell'API di S3 senza connessione di rete. Richiede Linux, Bubblewrap, Secret Service di GNOME, D-Bus, Python 3 e pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
