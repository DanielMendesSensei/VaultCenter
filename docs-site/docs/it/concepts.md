# Concetti

VaultCenter separa tre cose che in un `.env` finiscono spesso mescolate: il valore segreto, il nome che ogni programma si aspetta e il permesso di usare il valore. Questa pagina spiega i termini che compaiono nell'app, nella CLI e nell'MCP.

## Vault {#cofre}

Un vault (nella CLI, un'area di lavoro, scelta con `-w`) è il posto in cui stanno le chiavi. Ce ne sono tre tipi:

| Vault | Dove stanno i valori | Quando usarlo |
| --- | --- | --- |
| **Vault locale** | Nel file `local.sqlite3` di questo computer, crittografati con una chiave conservata nel portachiavi di sistema | Predefinito. Funziona offline. I percorsi iniziano con `/local/`. |
| **Account AWS** | In AWS Systems Manager Parameter Store, come `SecureString` | Per condividere le chiavi con un team. Ogni vault AWS è legato a un profilo, un account, una regione e un prefisso. |
| **Demo** | Da nessuna parte: i valori sono sintetici | Per conoscere l'app senza credenziali. |

Nella CLI, omettere `-w` sceglie sempre il vault locale. La cartella corrente non sceglie mai da sola un account AWS.

## Chiave e versione {#chave-e-versao}

Una chiave è un valore segreto conservato in un percorso, come `/local/shared/model` o `/equipe/dev/shared/model`. Ogni salvataggio crea una nuova versione (`v1`, `v2`...). La cronologia conserva le versioni precedenti, e un ripristino copia una versione vecchia come nuova versione, senza cancellare nulla.

Cambiare il valore in VaultCenter non emette né revoca la credenziale nel servizio di origine. Quella parte dipende dal fornitore; vedi [Fornitori](providers.md).

## Progetto, ambiente e collegamento {#projeto-ambiente-e-vinculo}

- Il **progetto** è una cartella registrata con un nome, come `editor`.
- L'**ambiente** separa le configurazioni dello stesso progetto, come `dev` e `prod`. Il predefinito è `dev`.
- Il **collegamento** associa il nome di una variabile al percorso di una chiave, per esempio `MODEL_KEY=/local/shared/model`.

Più progetti possono puntare alla stessa chiave con nomi diversi. Quando la chiave cambia, tutti ricevono la nuova versione alla prossima esecuzione, e la diagnostica mostra chi ha ancora girato con la precedente.

## Autorizzazione {#autorizacao}

Un'autorizzazione consente a un comando preciso (eseguibile, argomenti e cartella) di ricevere i valori di un progetto e di un ambiente. Ha una scadenza e decade quando cambiano la cartella, i collegamenti o l'eseguibile. Il nucleo controlla lo SHA-256 dell'eseguibile prima di ogni esecuzione.

Esistono tre percorsi di autorizzazione, indipendenti tra loro:

| Percorso | Chi lo usa | Dove si approva |
| --- | --- | --- |
| Attività della CLI | `vaultcenter run` | Password e conferma nel terminale, da 1 a 1440 minuti |
| Attività fissa dell'MCP | Un agente IA, con `vaultcenter_run` | Approvazione della stessa attività dalla CLI |
| Programmi locali | `vaultcenter-app` su Linux | Revisione nel terminale, 24 ore per impostazione predefinita |

## Richieste dell’IA {#pedidos-da-ia}

Un agente collegato tramite MCP può chiedere di generare, salvare, importare o collegare chiavi. La richiesta entra nella coda **Richieste dell’IA** dell'app e scade dopo 15 minuti. Tu approvi con la password locale e la conferma di sistema. L'agente riceve solo il risultato: nomi e percorsi approvati, mai valori. Vedi [Agenti e MCP](agents.md).

## Backup portatile e manifesto {#backup-portatil-e-manifesto}

- Il **backup portatile** (`.vcbackup`) contiene tutte le versioni delle chiavi locali, protetto da una frase di recupero. Non include progetti, collegamenti né autorizzazioni.
- Il **manifesto** (`vault.toml`) contiene solo i riferimenti di un progetto: nomi di variabili e percorsi, senza valori. Serve a ricreare i collegamenti su un'altra macchina.

## Dove stanno i dati {#onde-ficam-os-dados}

- **Vault locale:** ogni versione sta in `local.sqlite3`, con il valore crittografato con XChaCha20-Poly1305. La chiave casuale a 256 bit sta nel portachiavi di sistema.
- **AWS:** i parametri stanno in Parameter Store come `SecureString`. VaultCenter verifica l'account tramite STS prima di accedere a SSM. I nuovi parametri usano il livello Standard e la chiave KMS configurata per la scrittura, oppure quella predefinita di SSM.
- **Su questo computer:** SQLite conserva profili per nome, account, regione, percorsi, collegamenti, versioni osservate, autorizzazioni ed eventi. La cronologia conserva fino a 200 eventi per vault. Su Linux la cartella predefinita è `~/.local/share/vaultcenter`.
- **La password locale** protegge la finestra e le operazioni privilegiate nel terminale. Le autorizzazioni in corso continuano a funzionare con la finestra bloccata.

Un programma autorizzato può leggere e trasmettere le variabili che riceve. L'esportazione esplicita crea un file di testo semplice. I limiti completi sono nel [modello di sicurezza](security.md).
