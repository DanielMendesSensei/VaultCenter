---
title: Terminale
---

# VaultCenter nel terminale

Il binario `vaultcenter` usa lo stesso catalogo, la stessa password e gli stessi collegamenti del desktop. Senza `-w`, la destinazione è il vault locale. Per le operazioni protette, la password viene letta dal terminale senza eco. Il primo uso protetto permette di configurare la password. I metadati e l'esecuzione di attività con autorizzazione in corso restano disponibili con la finestra bloccata.

Il pacchetto completo include due programmi opzionali. Usa [`vaultcenter-rotate`](rotation.md) per elaborare le policy già approvate e gestire un account di servizio OpenAI. Usa [`vaultcenter-session`](temporary-sessions.md) per autorizzare un'attività con credenziali temporanee AWS. Nei pacchetti RPM e DEB, questi programmi stanno in `/usr/lib/vaultcenter/bin`.

## Vault locale {#cofre-local}

Esegui nella cartella del progetto. La copia include tutte le versioni delle chiavi locali. Scegli un file nuovo fuori dal progetto.

```sh
vaultcenter save /local/shared/model
vaultcenter -p editor init
vaultcenter -p editor bind MODEL_KEY=/local/shared/model
vaultcenter -p editor doctor
vaultcenter backup "$HOME/VaultCenter.vcbackup"
```

In un'installazione con il vault vuoto, usa `vaultcenter recover "$HOME/VaultCenter.vcbackup"`. Consulta la [guida al ripristino](local-vault.md) prima di cambiare computer.

## Prova senza account AWS {#teste-sem-conta-aws}

Nella radice del repository, installa la CLI con Rust stabile.

```sh
cargo install --locked --path cli
vaultcenter demo
vaultcenter -w demo projects
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

Il profilo `demo` conserva solo versioni e dati fittizi. Il comando `simular` aggiorna la versione consumata senza avviare un processo. La demo ignora l'input di `save` e rifiuta la lettura e l'esportazione di file di segreti.

Ogni comando accetta `--help`. Usa `--json` per una riga di JSON per risultato. L'ambiente predefinito è `dev`. Seleziona esplicitamente gli account AWS e la demo con `-w` e il progetto con `-p`. La directory corrente non determina mai un account da sola.

## Collegare un account {#conectar-uma-conta}

Gli esempi seguenti usano nomi fittizi. Configura un profilo in AWS CLI v2 con i permessi minimi per il tuo prefisso. Usa `--sso` con IAM Identity Center. Rimuovi questa opzione se il profilo usa `aws login`. Imposta `ACCOUNT_ID` con le 12 cifre dell'account atteso e confrontale con il risultato di `identify` prima di collegare.

```sh
vaultcenter profiles
vaultcenter login --profile equipe-dev --region us-east-1 --sso
vaultcenter identify --profile equipe-dev --region us-east-1
vaultcenter -w equipe connect --profile equipe-dev --account "$ACCOUNT_ID" --region us-east-1 --prefix /equipe/dev/
vaultcenter workspaces
vaultcenter -w equipe list
```

VaultCenter convalida l'identità tramite STS e limita i riferimenti al prefisso scelto. Anche il profilo AWS e la policy IAM devono rispettare questa separazione. Usa aree di lavoro diverse per account personali, aziende e ambienti che richiedono livelli di accesso diversi.

## Creare e condividere una chiave {#criar-e-compartilhar-uma-chave}

Il comando `save` chiede il valore senza eco. Non mettere il segreto negli argomenti. Con `--stdin`, fornisci il valore direttamente tramite un canale privato di un altro processo. Il lettore rimuove un'eventuale interruzione di riga finale e accetta fino a 4096 byte. Una normale creazione fallisce se il percorso esiste già.

```sh
vaultcenter -w equipe save /equipe/dev/shared/model
```

Dentro la cartella di ciascun progetto, usa `init` una volta per ambiente. Qui sotto, il primo blocco si applica alla cartella dell'editor e il secondo a quella dell'indicizzatore.

```sh
vaultcenter -w equipe -p editor init
vaultcenter -w equipe -p editor bind MODEL_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p editor doctor
```

```sh
vaultcenter -w equipe -p indexador init
vaultcenter -w equipe -p indexador bind API_KEY=/equipe/dev/shared/model
vaultcenter -w equipe -p indexador doctor
```

Le applicazioni possono usare nomi diversi per uno stesso parametro. `bind` unisce i riferimenti. Per cambiare il percorso di un collegamento esistente, controlla l'origine e usa `bind --replace NOME=/caminho`. Per rimuovere solo il collegamento locale, usa `unbind NOME`. Una modifica alla cartella o ai collegamenti invalida le autorizzazioni di esecuzione di quell'ambiente.

Per indagare sui duplicati già salvati in percorsi distinti, usa `vaultcenter -w equipe compare --confirm`. La conferma autorizza la lettura decrittografata di un massimo di 60 parametri collegati in quell'account. Il confronto avviene in memoria e restituisce solo i gruppi di percorsi uguali. Nessun riferimento viene sostituito automaticamente.

## Importare ed esportare {#importar-e-exportar}

Nella radice del progetto, usa `scan` per elencare i nomi dei file locali e `import` senza `--apply` per leggere l'anteprima. Controlla i nomi, gli indizi di dati sensibili e i duplicati. La classificazione per nome è un aiuto per la revisione.

```sh
vaultcenter scan
vaultcenter -w equipe -p editor import .env.local
vaultcenter -w equipe -p editor import .env.local --map DB_PASSWORD=/equipe/dev/editor/db --apply
```

- Il lettore accetta file regolari UTF-8 fino a 1 MiB, con un massimo di 512 variabili, nei formati `.env`, `.env.sufixo` e `nome.env`. L'importazione richiede un file dentro il progetto. Non c'è esecuzione di shell né espansione di variabili.
- Ripeti `--map` per selezionare più variabili. Con `--apply`, la CLI rilegge il file, verifica la coerenza di quella lettura durante la scrittura e usa i valori presenti in quell'esecuzione. Un'anteprima precedente non riserva la versione del file.
- Un valore uguale nella destinazione può essere riutilizzato. Un valore diverso impedisce l'importazione. Un errore di rete nel mezzo di più creazioni può lasciare una parte dei parametri in SSM. Controlla `list` e `audit` prima di ripetere. Il file originale resta intatto.
- Esporta solo se il programma richiede dati su disco. `vaultcenter -w equipe -p editor export .env.local --confirm` crea un nuovo file di testo semplice nella cartella del progetto, con modalità `0600` su Unix. I file esistenti non vengono sostituiti. Controlla i permessi della directory e le regole di esclusione di Git.

## Autorizzare ed eseguire {#autorizar-e-executar}

Esamina l'eseguibile, la directory, gli script e le dipendenze. Usa un percorso assoluto quando possibile. Approvare un gestore di pacchetti dà accesso anche al codice che esso avvia. Gli argomenti fanno parte della registrazione locale e non devono mai contenere segreti.

```sh
vaultcenter -w equipe -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -w equipe -p editor run -- /opt/tools/editor check
vaultcenter -w equipe -p editor revoke -- /opt/tools/editor check
```

L'approvazione richiede la password e una conferma nel terminale. Vale 60 minuti per impostazione predefinita, da 1 a 1440 minuti. La chiamata deve ripetere esattamente il comando e gli argomenti dopo `--`. Il nucleo controlla la revisione, la cartella, i collegamenti e lo SHA-256 dell'eseguibile. Gli script caricati da un interprete e le dipendenze restano sotto la tua responsabilità.

Quando i tre flussi sono collegati a un terminale interattivo, il programma riceve quel terminale. Se uno dei flussi è reindirizzato, vale la modalità ristretta degli [agenti](agents.md), senza input né output e con un limite di cinque minuti. Il comando `run` restituisce il codice di uscita del programma quando è compreso tra 0 e 255.

## Sostituire la chiave e trovare i consumatori {#trocar-a-chave-e-encontrar-os-consumidores}

```sh
vaultcenter -w equipe history /equipe/dev/shared/model
vaultcenter -w equipe save /equipe/dev/shared/model --expected-version 1
vaultcenter -w equipe projects
vaultcenter -w equipe -p editor doctor
vaultcenter -w equipe restore /equipe/dev/shared/model --version 1 --expected-version 2 --confirm
vaultcenter -w equipe audit
```

Usa i numeri reali della cronologia. Un ripristino crea un'altra versione in SSM. Il servizio non offre una sostituzione condizionale atomica tra la verifica e la scrittura. In caso di divergenza o errore, consulta la cronologia prima di ripetere. Aggiornare il parametro non crea né revoca la credenziale presso il fornitore esterno.

La diagnostica confronta i parametri disponibili con l'ultima esecuzione registrata da VaultCenter. Una chiave nuova arriva al programma solo al prossimo avvio. `doctor` esce con 0 quando tutto è aggiornato, con 2 se ci sono nomi mancanti o versioni vecchie e con 1 se la consultazione fallisce.

## Trasportare solo i riferimenti {#transportar-apenas-referencias}

Per creare un nuovo `vault.toml` nella cartella corrente, esegui `vaultcenter -w equipe -p editor manifest write`. Il manifesto include gli ambienti registrati del progetto. Per un progetto con un solo ambiente, il file può essere così.

```toml
[project]
name = "editor"
workspace = "equipe"

[dev]
MODEL_KEY = "/equipe/dev/shared/model"
```

Controlla la sensibilità dei nomi e dei percorsi prima di condividere il file. Non include valori, percorsi locali di esecuzione né autorizzazioni. Su un'altra macchina, registra l'area di lavoro, entra nella cartella del progetto ed esegui la verifica.

```sh
vaultcenter -w equipe -p editor -e dev manifest apply
vaultcenter -w equipe -p editor -e dev manifest apply --confirm
```

La seconda riga sostituisce i collegamenti locali **di quell'ambiente** con quelli presenti nel file in quel momento. Nessun comando legge il manifesto automaticamente. Riesamina l'attività prima di autorizzare l'esecuzione.

## Riferimento dei comandi {#referencia-de-comandos}

Opzioni valide per tutti i comandi:

| Opzione | Effetto |
| --- | --- |
| `-w`, `--workspace` | Sceglie il vault. Senza di essa vale il vault locale. Per AWS e la demo la scelta è sempre esplicita. |
| `-p`, `--project` | Progetto registrato in VaultCenter. |
| `-e`, `--env` | Ambiente del progetto. Il predefinito è `dev`. |
| `--json` | Una riga di JSON per risultato, per gli script. |

| Comando | Cosa fa |
| --- | --- |
| `demo` | Prepara la demo isolata, senza accedere ad AWS. |
| `profiles` | Elenca i profili locali di AWS CLI. |
| `login --profile P --region R [--sso]` | Apre l'autenticazione del profilo nel browser. |
| `identify --profile P --region R` | Verifica tramite STS l'account del profilo. |
| `workspaces` | Elenca i vault registrati. |
| `connect --profile P --account N --region R --prefix /x/ [--kms-key-id ARN]` | Collega il vault di `-w` a un account, una regione e un prefisso, dopo aver convalidato la sessione. |
| `list` | Elenca solo i metadati delle chiavi. |
| `compare --confirm` | Confronta in memoria fino a 60 chiavi collegate e mostra solo i percorsi duplicati. |
| `save CAMINHO [--expected-version N] [--stdin]` | Crea una chiave o salva una nuova versione. Legge il valore senza eco. |
| `history CAMINHO` | Elenca le versioni, senza i valori. |
| `restore CAMINHO --version N --expected-version M --confirm` | Copia una versione vecchia come nuova versione. |
| `projects` | Elenca i progetti e i collegamenti. |
| `init` | Registra la cartella corrente per `-w`, `-p` e `-e`. |
| `bind NOME=/caminho... [--replace]` | Aggiunge collegamenti. Le modifiche revocano le autorizzazioni dell'ambiente. |
| `unbind NOME...` | Rimuove il collegamento locale senza cancellare la chiave. |
| `manifest write` / `manifest apply [--confirm]` | Scrive o applica il `vault.toml` della cartella corrente. |
| `scan` | Elenca i file `.env` della cartella corrente, senza aprirli. |
| `import [ARQUIVO] [--map NOME=/caminho...] [--apply]` | Mostra l'anteprima dell'importazione. Scrive solo con `--map` e `--apply`. |
| `doctor` | Segnala nomi mancanti e versioni vecchie. Esce con 2 se ci sono pendenze. |
| `export ARQUIVO --confirm` | Scrive i valori in testo semplice in un nuovo file, con permessi ristretti. |
| `backup ARQUIVO` | Crea una copia crittografata di tutte le versioni del vault locale. |
| `recover ARQUIVO` | Ripristina una copia in un vault locale vuoto. |
| `approve [--ttl-minutes N] -- COMANDO...` | Autorizza un comando preciso, da 1 a 1440 minuti (60 per impostazione predefinita). |
| `revoke -- COMANDO...` | Revoca l'autorizzazione di un comando preciso. |
| `run -- COMANDO...` | Esegue un'attività autorizzata. |
| `audit` | Mostra gli eventi locali, senza valori. |
| `request NOME` | Registra una richiesta nell'attività locale, senza concedere accesso. |
| `mcp [--project-map ARQUIVO] [--choose-project] [-- COMANDO...]` | Avvia il server MCP su stdio. Vedi [Agenti e MCP](agents.md). |

Ogni comando accetta `--help` con la descrizione completa delle opzioni.
