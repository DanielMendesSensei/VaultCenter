---
title: Sicurezza
---

# Sicurezza di VaultCenter

VaultCenter non ha una certificazione di sicurezza indipendente. Testa il ripristino con dati fittizi prima di fidarti del vault. Per AWS opzionale, usa un'identità di sviluppo con privilegi minimi e separa account, ambienti e team.

## Limiti di fiducia {#limites-de-confianca}

- Usa il tuo utente di sistema, il blocco schermo, la crittografia del disco e una sessione temporanea di AWS. Evita l'account root. L'app si fida del sistema operativo, dei binari installati, dei profili AWS e dell'integrità della cartella dei progetti.
- L'interfaccia e il terminale usano lo stesso verificatore Argon2id con salt casuale e una password di almeno 12 caratteri. La finestra si blocca dopo cinque minuti di inattività e limita i tentativi errati. La CLI richiede un'autenticazione interattiva per scritture, approvazioni, confronti ed esportazioni. Metadati, richieste di accesso ed esecuzioni già autorizzate restano disponibili. Il blocco della finestra non revoca questi permessi.
- Nel [vault locale](local-vault.md), il sistema conserva la chiave di crittografia. Un'altra applicazione con gli stessi permessi dell'utente può avere accesso al portachiavi, ai file o alla sessione AWS. Per agenti non fidati, separa utenti e credenziali e limita l'accesso al file system. Il protocollo MCP e l'ambiente ridotto del processo non sono una sandbox.
- Il catalogo contiene metadati potenzialmente sensibili, compresi gli argomenti esatti delle attività. Non mettere mai token, password o valori di ambiente nei nomi, nei percorsi o negli argomenti. Proteggi anche le copie di sicurezza e i manifesti.
- Il server MCP può eseguire solo un'attività fissa approvata in precedenza. Se l'agente ha un accesso indipendente al terminale, al profilo AWS o ai file dell'utente, questi accessi restano disponibili fuori dall'MCP.
- Su Linux, l'[avviatore opzionale di programmi locali](local-apps.md) ha approvazioni proprie, di 24 ore per impostazione predefinita o fino alla revoca per scelta esplicita del proprietario. Non abilitano strumenti MCP. Un processo dello stesso account può invocare un profilo approvato. Gli adattatori che ricevono argomenti devono convalidarli prima di avviare l'applicazione. I file fissati vengono verificati per percorso e hash prima dell'esecuzione, senza garanzia di immutabilità tra la verifica e l'apertura da parte dell'interprete.
- Ogni autorizzazione identifica il vault, la revisione del progetto, l'ambiente, i collegamenti, la cartella, il programma, il suo SHA-256 e gli argomenti. Il nucleo scarta le conferme alterate, ripetute o più vecchie di cinque minuti. I permessi durano da 1 a 1440 minuti, con 60 come valore predefinito. Cambiare una chiave mantiene il collegamento e permette all'attività di leggere la nuova versione alla prossima esecuzione. Cambiare la cartella o i collegamenti invalida l'approvazione.
- La verifica dell'eseguibile non copre tutto ciò che esso carica. Esamina script, codice del progetto, librerie e dipendenze. Il programma e i suoi figli possono trasmettere i valori. Revocare un'attività blocca le nuove esecuzioni, senza ritirare i valori già consegnati. Su Linux, i binari ELF vengono avviati tramite il descrittore verificato. Gli script dipendono ancora dall'integrità del percorso.
- La demo è disponibile prima dello sblocco. Non usare in essa nomi o altri dati privati.

## Rotazione e sessioni temporanee {#rotacao-e-sessoes-temporarias}

La [rotazione](rotation.md) continua con la finestra bloccata quando c'è un'autorizzazione e l'accesso al portachiavi. Il vault autentica la policy, la versione e, per i segreti interni, l'insieme di collegamenti approvato. Un nome idoneo non dimostra che l'applicazione accetti una sostituzione. Pianifica il riavvio di tutti i consumatori. L'età locale è calcolata dall'ultima scrittura nel vault, che può essere successiva all'emissione originale.

L'integrazione opzionale con OpenAI conserva una credenziale amministrativa crittografata fuori dalle versioni dei progetti e dal backup portatile. Può concedere un accesso ampio all'organizzazione. Usa il privilegio minimo disponibile e preferisci identità temporanee quando possibile. Le versioni emesse per l'applicazione entrano nel backup. Le registrazioni di successo sono locali e indicano l'uscita di un comando per progetto e ambiente. Non dimostrano l'uso corretto di ogni permesso né la migrazione di processi indipendenti. Gli errori con esito remoto incerto richiedono una riconciliazione presso il fornitore.

La [sessione AWS temporanea](temporary-sessions.md) eredita i permessi dell'identità in IAM. Il prefisso di Parameter Store non limita la sessione consegnata al programma. Il processo e i suoi discendenti possono copiare le credenziali fino alla scadenza. Usa un ruolo specifico per l'attività ed esamina l'eseguibile, il codice caricato e gli argomenti.

## Backup automatico opzionale {#backup-automatico-opcional}

Attivando la [serie di backup su S3](s3-backup.md), autorizzi un processo locale a leggere e crittografare il contenuto dell'intero vault, comprese le versioni precedenti, finché il portachiavi è disponibile. L'autorizzazione è indipendente dall'MCP e resta attiva fino alla revoca. Un programma con accesso al portachiavi e ai file dell'utente può ottenere la chiave derivata della serie.

L'invio usa una credenziale IAM dedicata, conservata nel Secret Service. Concedi solo la scrittura sull'oggetto di destinazione e mantieni il bucket privato e versionato. Ogni invio verifica l'account e il principal in STS, il proprietario del bucket, il checksum del file e la versione restituita da S3. Chi ottiene la credenziale di invio potrà scrivere nuove versioni e generare costi. Controlla periodicamente i backup e disattiva la credenziale in IAM quando ritiri l'installazione.

## Richieste dell’IA {#pedidos-da-ia}

L'[MCP](agents.md) accetta richieste di generazione, registrazione, importazione e collegamento per il progetto e l'ambiente configurati. Nessuno strumento accetta un valore segreto o un file come input. Il client può suggerire un riferimento dentro il vault. Tratta le richieste come proposte di origine non verificata. Controlla ogni destinazione nella finestra nativa, anche quando riconosci il nome della variabile.

- La coda conserva metadati in SQLite, tra cui identificatore, cartella, revisione, scadenza, operazione e riferimento suggerito. La consultazione tramite MCP richiede l'identificatore e lo stesso vault, progetto e ambiente. La ricevuta di approvazione include solo i collegamenti selezionati. Le voci non sono più disponibili dopo 24 ore e vengono ripulite al successivo accesso alla coda. L'attività ha una conservazione separata.
- L'anteprima individuale di importazione e l'approvazione richiedono sblocco, password e conferma nativa. Il nucleo verifica l'identità della cartella e la revisione prima della scrittura. Rifiutare o annullare la conferma non crea chiavi. Annullando, la richiesta resta in attesa fino a rifiuto, approvazione o scadenza.
- Un'importazione richiede un file dentro il progetto. L'applicazione verifica in memoria se il file è cambiato dopo l'anteprima. Autorizzando l'anteprima individuale locale, consenti il confronto con un massimo di 60 chiavi. L'anteprima su AWS confronta solo i valori del file. Nell'importazione, l'app verifica i conflitti nei percorsi selezionati e controlla i nuovi valori dopo la scrittura.
- La scheda MCP Apps riceve l'identificatore della richiesta, lo stato, la scadenza e, dopo l'approvazione, il conteggio. Il server convalida la sessione e la destinazione prima di segnalare la finestra. Il segnale locale contiene solo un UUID, scade in un minuto e non sblocca mai l'applicazione. La finestra ricontrolla la coda. Tratta qualsiasi richiesta inattesa come non attendibile.
- Nel gruppo, la finestra sbloccata può leggere i file dei progetti inclusi nella revisione per mostrare nomi e destinazioni. Il nucleo calcola i suggerimenti localmente, senza confrontare i valori con il vault. La conferma richiede la password e la finestra di dialogo di sistema per l'intera selezione. Accetta fino a 20 progetti locali distinti nell'ambiente `dev`. Controlla tutte le righe, comprese quelle di altre richieste in attesa. La classificazione per nome può sbagliare e non sostituisce la revisione umana.
- Gli identificatori delle anteprime di gruppo sono temporanei e monouso. La selezione può contenere solo destinazioni offerte nell'anteprima. Il nucleo ricontrolla richieste, file e versioni prima di scrivere. Un errore durante la scrittura può lasciare approvati i progetti precedenti. Le operazioni restanti si fermano. Controlla il risultato per progetto e le chiavi già create prima di riprovare.
- La richiesta non sostituisce chiavi né reindirizza collegamenti. Per evitare accessi indiretti, VaultCenter impedisce di creare con questo flusso un percorso assente già referenziato da progetti del catalogo. Non conosce i consumatori esterni al catalogo. Un collegamento autorizzato potrà fornire la chiave al progetto alla prossima esecuzione autorizzata.
- La richiesta scade dopo 15 minuti se è in attesa. Un'operazione già iniziata può terminare dopo la scadenza. Dopo un'interruzione, l'applicazione non ripete le scritture da sola. Controlla il vault e i collegamenti prima di fare un'altra richiesta.

## Operazioni con valori reali {#operacoes-com-valores-reais}

- Il vault locale non effettua chiamate ad AWS. Ogni area di lavoro AWS è legata a profilo, account atteso, regione e prefisso. STS e SSM ricevono la stessa credenziale risolta dall'SDK a ogni operazione. I permessi IAM sono la barriera effettiva. Vedi [AWS e IAM](aws.md).
- L'elenco usa metadati. La lettura dei valori avviene nelle operazioni che li richiedono, tra cui confronto, esecuzione, esportazione, ripristino, verifica della scrittura e controllo dei conflitti nell'importazione. I valori passano per la memoria dei componenti coinvolti. Non c'è garanzia di pulizia delle copie fatte da librerie, sistema operativo o WebView.
- Mostrare e copiare richiedono di nuovo la password della finestra. La visualizzazione dura fino a 15 secondi e viene nascosta quando perde il focus. L'app prova a svuotare una copia dopo 30 secondi o al blocco e all'uscita, se il contenuto resta invariato. Altri gestori possono conservare la cronologia.
- L'esportazione crea un nuovo file in testo semplice nella cartella del progetto, con permessi `0600` su Unix. Tienilo fuori da Git e dai sincronizzatori. L'importazione non cancella il file originale. Controlla il formato di virgolette e di escape del lettore di destinazione. Non eseguire mai un file di variabili come script.
- L'importazione locale scrive il gruppo di valori in una transazione. La registrazione dei collegamenti è un passaggio separato. Se questo passaggio fallisce, controlla le chiavi già salvate e rifai l'anteprima.
- In SSM, la creazione usa `Overwrite=false`. Per sostituire una chiave, l'app consulta la versione prima di scrivere, conserva l'identificatore KMS e verifica la versione scritta rileggendola. SSM non offre un'operazione atomica di confronto e sostituzione. Evita modifiche simultanee. Dopo un errore, consulta la cronologia prima di riprovare. Le importazioni di più chiavi possono completarsi solo in parte.
- Ripristinare crea un'altra versione del parametro. La validità della credenziale dipende da chi l'ha emessa. Se sospetti un'esposizione, revocala all'origine, emetti una sostituta e riavvia i consumatori. L'avviso dei 90 giorni è solo un promemoria.
- L'attività conserva gli ultimi 200 eventi per vault e può essere modificata dall'utente di sistema. Usa i controlli di audit dell'account AWS per un'indagine indipendente.

## Distribuzione {#distribuicao}

Nella verifica locale della versione 0.7.0 del 15/12/2026, `cargo audit` ha registrato tre avvisi di manutenzione in `Cargo.lock` per `zbus_names`, `zvariant` e `zvariant_derive`. L'albero delle dipendenze del build Linux x86-64 usa `dbus-secret-service` ed esclude queste tre librerie. Ricontrolla quando cambi piattaforma o abiliti il backend asincrono del portachiavi.

I pacchetti ufficiali sono compilati e testati in locale. La pubblicazione di un tag o di una pull request non avvia build. Il file `SHA256SUMS` accompagna la distribuzione per Linux. Scaricalo insieme ai pacchetti ed esegui `sha256sum --check --ignore-missing SHA256SUMS` nella cartella dei download. Confronta il nome e il risultato di ogni file scaricato.

Per chi mantiene un fork con GitHub Actions disponibile, il flusso opzionale `checks.yml` accetta solo l'avvio manuale. Fissa le azioni per commit, consulta npm e RustSec e testa un portachiavi usa e getta. Un'esecuzione manuale sul tag della versione può anche produrre un'attestazione. La pubblicazione locale non riceve questa attestazione. Controlla l'origine descritta nelle note della versione.

Per un pacchetto distribuito con attestazione, verifica il file e il tag atteso con GitHub CLI. Sostituisci i campi con quelli della versione che hai scaricato.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Confronta il commit attestato con la revisione che intendi installare. Un checksum isolato conferma l'integrità della copia, senza identificare chi l'ha prodotta.

## Segnalare problemi {#comunicar-problemas}

Usa il [canale privato di sicurezza di GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) per descrivere la versione, l'impatto e una riproduzione con dati fittizi. Non pubblicare nelle issue chiavi, identificatori reali di account, file di configurazione, database locali, log completi né schermate di profili personali.
