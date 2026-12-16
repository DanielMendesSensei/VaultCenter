---
title: Vault locale
---

# Vault locale e ripristino

Per collegare programmi di sviluppo su Linux, vedi le [autorizzazioni locali delle applicazioni](local-apps.md).

## Prima apertura {#primeira-abertura}

Apri VaultCenter nella tua sessione grafica. La password locale, di almeno 12 caratteri, controlla lo sblocco e le operazioni protette. Il sistema operativo conserva una chiave di crittografia casuale per ogni installazione. L'applicazione non richiede registrazione, server né profilo AWS. Il primo accesso al vault può chiederti di sbloccare il portachiavi della sessione.

| Sistema | Servizio del portachiavi | Validazione |
| --- | --- | --- |
| Linux | Secret Service tramite la sessione D-Bus, come GNOME Keyring | Testato su Fedora |
| macOS | Keychain | Integrazione configurata, test nativo in sospeso |
| Windows | Gestione credenziali | Integrazione configurata, test nativo in sospeso |

Se il portachiavi non è disponibile, controlla l'accesso nella sessione grafica, sblocca il portachiavi e riprova. L'applicazione rifiuta di salvare valori senza protezione. Se la voce originale del portachiavi è sparita, conserva la vecchia cartella e usa un backup in un'altra installazione. Cancellare il catalogo o reinstallare l'applicazione non recupera la chiave.

## Creare una copia {#criar-uma-copia}

1. Seleziona **Vault locale** e apri **Impostazioni → Crea backup**.
2. Conferma la password locale. Scegli una frase di recupero lunga, esclusiva, di almeno 16 caratteri, e confermala.
3. Scegli un file nuovo con estensione `.vcbackup`. Conserva la copia su un altro dispositivo e la frase separatamente. Aggiorna la copia dopo aver cambiato le chiavi.
4. Per testare, ripristina la copia in un vault vuoto. Controlla la quantità di chiavi e le versioni nella cronologia.

Il file contiene percorsi, valori, numeri di versione e date di tutte le versioni locali. Restano fuori dal backup i profili AWS, i parametri di SSM, la chiave di sistema, il verificatore della password, gli eventi, le cartelle, i progetti, i collegamenti e i comandi autorizzati. Usa il [manifesto dei riferimenti](cli.md#transportar-apenas-referencias) se devi trasportare anche i collegamenti. Esamina ogni progetto prima di tornare ad autorizzare i comandi.

## Ripristinare su un altro computer {#recuperar-em-outro-computador}

Configura la password della nuova installazione. Nella schermata del vault locale vuoto, scegli **Ripristina backup**. Digita la password di questa installazione e la frase che ha protetto la copia. Seleziona il file e conferma. Il ripristino verifica l'autenticità del file, crittografa di nuovo tutte le versioni con la chiave della destinazione e scrive l'insieme in un'unica transazione. Una frase errata, un file danneggiato o un vault che contiene già chiavi interrompono l'operazione.

Se il computer originale ha perso l'accesso al portachiavi, conserva i vecchi file. È possibile aprire un'altra installazione senza sovrascriverli. Su Linux, scegli una nuova directory e usa sempre lo stesso percorso assoluto quando torni a quell'installazione.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

La password di VaultCenter, il file del database o una copia senza la frase non bastano per recuperare i valori. Non pubblicare il backup nemmeno se crittografato.

## Copie automatiche su Linux {#copias-automaticas-no-linux}

Il [servizio opzionale per S3](s3-backup.md) genera copie recuperabili con la stessa frase della serie. L'attivazione richiede una copia recente, la password locale e un'autorizzazione indipendente nel terminale. Il servizio deve essere installato e configurato separatamente.

## Aggiornare dalla versione 0.1 {#atualizar-da-versao-0-1}

L'app conserva le registrazioni degli account, i progetti, i riferimenti e la password. Il vault locale parte vuoto. Se `local` era già il nome di un account AWS, l'applicazione sceglie il nome libero successivo, come `local-2`. Nella CLI, omettere `-w` sceglie sempre il vault del dispositivo. I percorsi locali iniziano con `/local/`.

La prima apertura del catalogo rimuove le vecchie approvazioni di comandi reali e limita la cronologia agli ultimi 200 eventi per vault. Il database sintetico della demo può vedere i suoi permessi ridotti da 0644 a 0600. Per un catalogo reale ripristinato su Linux, l'app richiede una cartella privata dell'utente, normalmente 0700, e file privati, normalmente 0600. Controlla il proprietario e l'origine di un backup prima di correggere i permessi. I collegamenti simbolici a questi file non sono accettati.

## Formato della versione 1 {#formato-da-versao-1}

I valori in SQLite usano XChaCha20-Poly1305 con chiave a 256 bit e nonce casuale a 192 bit per ogni scrittura. L'autenticazione associa ogni valore all'identità dell'installazione, al percorso, alla versione e alla data. Nomi, versioni e date sono visibili nel database locale. La verifica protegge i record letti, ma non impedisce a chi controlla il disco di cancellare un file o di rimettere una versione precedente dell'intero database.

Il backup, fino a 64 MiB, inizia con `VCBACK01`, un salt di 16 byte e un nonce di 24 byte. Il salt viene estratto a ogni backup manuale e una volta per ogni serie automatica. Ogni file riceve un nuovo nonce casuale. Il profilo Argon2id v19 usa 64 MiB, tre iterazioni, una corsia e un output di 32 byte. L'intero contenuto è autenticato con XChaCha20-Poly1305. L'applicazione apre il file in memoria e non scrive un file temporaneo di testo semplice.
