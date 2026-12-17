---
title: Agenti e MCP
---

# VaultCenter per gli agenti tramite MCP

Il server parla [MCP su stdio](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports). Nella configurazione del client fissi l'area di lavoro, il progetto, l'ambiente e, se serve, una sola attività. L'IA può chiedere modifiche ai collegamenti. L'approvazione avviene nell'applicazione. Non inviare mai una credenziale nella chat.

La [rotazione](rotation.md) e le [sessioni STS](temporary-sessions.md) richiedono un'approvazione locale fuori dall'MCP. L'agente non può configurare pianificazioni, emettere una sessione AWS né ricevere la chiave amministrativa. Un'attività già autorizzata usa la versione in vigore alla prossima esecuzione. Esamina il programma e le sue dipendenze prima di consentire questo accesso.

## Usare più progetti locali con una sola configurazione {#usar-varios-projetos-locais-com-uma-configuracao}

Se il client avvia il processo MCP nella cartella del progetto, registra un server con `vaultcenter mcp --project-map /caminho/absoluto/projetos.json`. Questa modalità usa solo il vault locale, nell'ambiente `dev`, senza esecuzione di comandi. Il server rifiuta `-w`, `-p`, un altro ambiente e le attività dopo `--`.

Conserva la mappa in una cartella privata fuori dai repository. Su Unix il file deve appartenere al tuo utente, avere il permesso `0600` ed essere un file regolare senza collegamenti. Usa percorsi assoluti canonici, come quelli di `pwd -P`, e un identificatore univoco per cartella. Includi solo le radici che vuoi autorizzare. Il limite del file è 1 MiB.

```json
[
  {"dir": "/home/user/code/editor", "project": "editor"},
  {"dir": "/home/user/code/editor/api", "project": "editor-api"},
  {"dir": "/home/user/code/site", "project": "site", "exact": true}
]
```

Nei client con la sezione `mcpServers`, la configurazione si presenta così.

```json
{
  "mcpServers": {
    "vaultcenter": {
      "command": "/opt/tools/vaultcenter",
      "args": ["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json"]
    }
  }
}
```

All'avvio il processo sceglie la radice più specifica. Nell'esempio, `editor/api/src` usa `editor-api`, `editor/docs` usa `editor` e `editor-old` resta fuori dalla mappa. Senza corrispondenza, l'MCP si connette con l'elenco degli strumenti vuoto, senza aprire il catalogo. Nessun file dentro il repository sceglie l'ambito. L'agente non può modificarlo con argomenti. Una registrazione con la stessa identità in un'altra cartella interrompe la connessione.

Per impostazione predefinita, ogni voce include le sue sottocartelle. Usa `"exact": true` nelle cartelle che raggruppano progetti indipendenti. Nell'esempio, `site` è autorizzata e `site/cliente` resta senza strumenti, anche se nella mappa c'è una radice più ampia. Una voce esplicita più profonda continua a valere. Se una cartella viene rimossa, gli altri percorsi restano disponibili. Rimuovi la voce vecchia per evitare che il percorso torni a essere usato.

Prima della prima registrazione sono disponibili i quattro tipi di richiesta della coda, la consultazione della ricevuta e la revisione locale. Controlla nell'app la creazione del progetto, la cartella e il primo collegamento. Quando approvi, l'app salva insieme il progetto e i collegamenti. Rifiutare o lasciar scadere lascia la cartella non registrata. Dopo l'approvazione, la sessione originale consulta ancora la ricevuta. Riconnettiti per lavorare con i nuovi collegamenti.

L'ambito segue la cartella del processo all'avvio. Quando cambi progetto o modifichi la mappa, chiudi il processo e riconnettiti. Se il client parte sempre da una cartella fissa o riutilizza lo stesso processo tra progetti, usa il selettore locale oppure configura un server esplicito per progetto.

### Scegliere il progetto a ogni richiesta su Linux {#escolher-o-projeto-a-cada-pedido-no-linux}

In un client senza una cartella di lavoro affidabile, come Claude Desktop, usa i seguenti argomenti al posto dei precedenti.

```json
["mcp", "--project-map", "/home/user/.config/vaultcenter/projetos.json", "--choose-project"]
```

Il selettore ignora la cartella corrente. Per ogni richiesta di generazione, registrazione di una chiave, importazione o collegamento, VaultCenter apre un elenco locale di progetti tramite `/usr/bin/zenity`. Controlla il progetto e la cartella. Scegliere la destinazione si limita a mettere la richiesta in coda. L'approvazione resta nell'applicazione. Annullare, lasciare la finestra aperta per 45 secondi o provare senza interfaccia grafica interrompe la richiesta.

Il client riceve l'identificatore, lo stato e la scadenza. La scheda mostra anche il conteggio dopo l'approvazione. La mappa e i collegamenti restano fuori dalla risposta. La consultazione accetta solo i 50 identificatori più recenti emessi dalla stessa connessione. Riconnettersi chiude questa consultazione. In questa modalità non ci sono diagnostica generale, richieste di accesso singole né esecuzione di attività.

## MCP App e revisione di gruppo {#widget-e-revisao-em-lote}

Dalla versione 0.5.0, VaultCenter include un'[MCP App](https://modelcontextprotocol.io/extensions/apps/overview) nel server locale: una scheda di revisione che compare dentro la conversazione. Nelle versioni precedenti si chiamava widget. La risorsa `ui://vaultcenter/review.html` usa il protocollo MCP Apps e accetta il ponte per widget di OpenAI, quindi la stessa scheda funziona sia con Claude sia con Codex. Funziona senza server HTTP, tunnel o account cloud. La visualizzazione dipende dal client e dalla versione: in un terminale la richiesta compare come testo. La configurazione locale tramite `stdio` deve stare sul computer che ha il vault. Non collega una chat remota al computer.

La scheda usa i colori, il carattere e le icone dell'applicazione e segue il tema chiaro o scuro del client. Mostra lo stato della richiesta, la scadenza e il conteggio approvato, mai nomi di variabili, percorsi o valori.

![Scheda dell'MCP App con una richiesta fittizia in attesa e il pulsante Esamina su questo computer](../assets/images/review-widget.png)

1. Richiedi un'importazione per progetto oppure il collegamento di un riferimento esistente. La richiesta scade dopo 15 minuti. Indica all'IA VaultCenter e chiedile di non aprire il file né mostrarne il contenuto.
2. Nella scheda, fai clic su **Esamina su questo computer**. Se il client mostra solo testo, chiedi di chiamare `vaultcenter_review` con l'identificatore della richiesta oppure apri **Vault locale → Richieste dell’IA → Esamina gruppo**. Sblocca il vault nella finestra nativa. Controlla il progetto evidenziato e le altre richieste incluse.
3. La revisione raccoglie fino a 20 progetti locali distinti in `dev`. Per ogni importazione, l'applicazione prova il `.env` della radice e, in sua assenza, un solo file che termina con `.env`. In caso di dubbio, scegli il file nell'applicazione. Usa **Seleziona suggerimenti** e controlla i nomi. Un collegamento con riferimento esplicito richiede che tu spunti la casella del progetto o della variabile. Per scegliere un riferimento diverso o cercare nel vault chiavi uguali, usa la revisione singola.
4. Fai clic su **Esamina**, controlla i progetti che resteranno fuori, i file e le destinazioni. Spunta la conferma, digita la password locale e seleziona **Approva gruppo**. Controlla la finestra di dialogo di sistema. L'operazione si ferma al primo errore di scrittura e conserva ciò che è già stato approvato. Le richieste fuori dalla selezione restano in coda finché non vengono evase o scadono.
5. Aggiorna la scheda per consultare quella richiesta. Lo strumento `vaultcenter_review_status` restituisce solo l'identificatore, lo stato, la scadenza e il conteggio approvato. La consultazione generale `vaultcenter_request_status` di un progetto fisso può restituire anche i nomi e i riferimenti approvati. Nessuno di questi strumenti fornisce valori né autorizza comandi.

![Revisione nell'applicazione con uno di tre progetti fittizi selezionato](../assets/images/review-batch.png)

### Installare nei client locali {#instalar-nos-clientes-locais}

- **Codex e Claude Code** possono usare la mappa per cartella descritta sopra. Riavvia il processo MCP dopo aver aggiornato i binari. Per l'apertura automatica, installa `vaultcenter` e `vaultcenter-desktop` della stessa versione nella stessa cartella attendibile.
- **Claude Desktop** mostra la scheda con la configurazione `mcpServers` e il selettore Linux visto sopra. Su Linux il file è `~/.config/Claude/claude_desktop_config.json`. Può contenere segreti di altri server, quindi modificalo tu e non incollarne il contenuto in una conversazione. Se il client riavvia la connessione, segui le richieste precedenti direttamente in VaultCenter.
- **ChatGPT Desktop e Codex** con supporto ai [plugin locali](https://developers.openai.com/plugins/deploy/desktop-only) usano il pacchetto `vaultcenter-widget` della pagina delle versioni, che porta l'MCP App come plugin. Chiede il progetto tramite Zenity a ogni richiesta. Crea prima la mappa in `~/.config/vaultcenter/projects.json` con permesso `0600` e verifica il pacchetto con `SHA256SUMS`.

```sh
tar -xzf vaultcenter-widget-0.7.1-linux-x86_64.tar.gz -C "$HOME/.local/share"
codex plugin marketplace add "$HOME/.local/share/vaultcenter-plugins-0.7.1"
codex plugin add vaultcenter@vaultcenter-local
codex plugin list --marketplace vaultcenter-local
```

Riapri il client e controlla che il plugin sia abilitato. Se esiste già un server per cartella, scegline uno solo per inviare ogni richiesta. Il pacchetto contiene i binari e le configurazioni pubbliche del plugin. Tieni la mappa privata fuori da esso. Installa il nuovo pacchetto a ogni versione. Per generare il pacchetto dal codice, compila i due eseguibili seguendo la [guida alla compilazione](install.md#compilar) ed esegui `bash scripts/package-widget.sh` con una cartella nuova, fuori dal repository.

## Collegare un progetto locale {#conectar-um-projeto-local}

Registra il progetto e l'ambiente nell'applicazione oppure esegui `vaultcenter -p editor -e dev init` nella cartella del progetto. Configura il client MCP con il percorso assoluto del binario installato. L'esempio usa il vault locale predefinito, senza accesso a un'attività.

```json
{
  "mcpServers": {
    "vaultcenter-editor": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-p", "editor", "-e", "dev", "mcp"]
    }
  }
}
```

Usa lo stesso utente e la stessa cartella dati dell'applicazione. Per un'area di lavoro AWS già registrata, aggiungi `"-w", "equipe"` prima di `"-p"`. Crea una configurazione per progetto e ambiente.

## Approvare una richiesta {#aprovar-um-pedido}

Per esempio, chiedi all'IA di generare `JWT_SECRET` tramite VaultCenter e di attendere la tua approvazione. Per una credenziale emessa da un altro servizio, chiedile di richiedere la registrazione della variabile per nome.

1. L'IA riceve un identificatore, lo stato della richiesta e una scadenza in secondi Unix. La richiesta può arrivare con l'applicazione chiusa.
2. Apri l'area di lavoro corrispondente nell'applicazione, entra in **Richieste dell’IA** e controlla l'azione, il progetto, la cartella, l'ambiente e i collegamenti. Per rifiutare, usa **Rifiuta**.
3. Per salvare una credenziale esterna, digita il valore nel campo protetto dell'app. Per importare, scegli un file dentro il progetto e seleziona le variabili nell'anteprima. Per collegare, scegli una chiave esistente oppure controlla il riferimento suggerito.
4. Controlla la destinazione e conferma l'approvazione con la tua password e la finestra di dialogo di sistema. L'IA può consultare la ricevuta tramite l'identificatore. Solo la consultazione di una richiesta approvata in una sessione di progetto fisso include i nomi e i percorsi dei collegamenti autorizzati.

| Strumento | Input di esempio | Effetto dopo l'approvazione |
| --- | --- | --- |
| `vaultcenter_generate` | `{"name":"JWT_SECRET"}` | Genera 32 byte casuali in VaultCenter, li salva come 64 caratteri esadecimali e collega la variabile. |
| `vaultcenter_save` | `{"name":"MODEL_KEY"}` | Salva e collega il valore che hai inserito nell'app. |
| `vaultcenter_import` | `{}` | Importa e collega la selezione fatta nell'app. L'agente non indica il percorso del file né riceve l'anteprima. |
| `vaultcenter_bind` | `{"name":"API_KEY"}` | Collega una chiave della stessa area di lavoro. L'IA può suggerire un riferimento noto, per esempio `{"name":"API_KEY","reference":"/local/shared/api"}`. |
| `vaultcenter_request_status` | `{"id":"44444444-3333-4222-a111-000000000000"}` | Consulta la richiesta nella stessa area di lavoro, progetto e ambiente. Non approva né rinnova la richiesta. |

Per generare, salvare o collegare una chiave, scegli un nome di variabile ancora libero nell'ambiente. L'importazione conserva i collegamenti esistenti e permette di riutilizzare riferimenti con lo stesso valore. Nel vault locale, l'anteprima confronta fino a 60 chiavi per suggerire i duplicati. Nell'area di lavoro AWS, l'anteprima non scorre il vault in cerca di valori uguali.

Nella schermata qui sotto, la prima variabile riutilizza una chiave esistente, la seconda crea una chiave e la terza resta fuori dall'importazione. Il client MCP riceve solo i due collegamenti scelti, dopo l'approvazione.

![Anteprima dell'importazione nell'applicazione con un progetto fittizio e valori nascosti](../assets/images/pedidos-da-ia.png)

La richiesta può essere in attesa (`pending`), in esecuzione (`processing`), approvata (`approved`), rifiutata (`rejected`), scaduta (`expired`), non aggiornata (`stale`) o fallita (`failed`). Le richieste in attesa scadono dopo 15 minuti. Il limite è di 50 richieste aperte per area di lavoro. La ricevuta resta disponibile fino a 24 ore dopo la creazione. In caso di errore, controlla il vault prima di ripetere l'operazione.

Modificare i collegamenti revoca le autorizzazioni dei comandi in quell'ambiente. Riavvia il server MCP per lavorare con la nuova revisione. La sessione precedente può ancora consultare la ricevuta tramite l'identificatore. Le richieste non permettono di leggere valori, approvare, elencare chiavi, scegliere file né scrivere valori ricevuti dal protocollo.

## Provare con dati fittizi {#testar-com-dados-ficticios}

Installa la [CLI](cli.md), esegui `vaultcenter demo` una volta e registra un server locale nel client MCP. L'esempio qui sotto usa il formato dei client con la sezione `mcpServers`. Usa il percorso assoluto dell'installazione attendibile del binario.

```json
{
  "mcpServers": {
    "vaultcenter-demo": {
      "command": "/opt/tools/vaultcenter",
      "args": ["-w", "demo", "-p", "transcritor", "-e", "dev", "mcp", "--", "simular"]
    }
  }
}
```

Chiedi all'agente di chiamare `vaultcenter_status`. La demo parte con una variabile. Esegui `vaultcenter -w demo save /demo/shared/openai --expected-version 1` in un profilo demo nuovo per simulare una sostituzione. La diagnostica successiva individua il riferimento non aggiornato. `vaultcenter_run` aggiorna la versione sintetica. I cinque strumenti della coda di approvazione compaiono solo nelle aree di lavoro locali o AWS.

## Altri strumenti {#outras-ferramentas}

| Strumento | Input | Effetto |
| --- | --- | --- |
| `vaultcenter_status` | `{}` | Restituisce `ok`, la quantità e i nomi delle variabili mancanti o non aggiornate. |
| `vaultcenter_request_access` | `{"name":"MODEL_KEY"}` | Registra una richiesta nominale nell'attività locale. Non concede accesso né invia messaggi. |
| `vaultcenter_run` | `{}` | Compare solo quando nella configurazione esiste un'attività fissa. Restituisce successo o errore, senza l'output del processo. |

Usa identificatori come `MODEL_KEY` nelle richieste. Il vecchio strumento `vaultcenter_request_access` crea solo un registro nell'attività. Per chiedere una modifica con approvazione nell'applicazione, usa gli strumenti della coda.

## Associare un'attività {#vincular-uma-tarefa}

Scegli un programma di durata limitata, senza input interattivo. Controlla il repository, l'eseguibile, gli script e le dipendenze. Il comando riceve i valori nell'ambiente, così come ogni processo figlio che li eredita. Potrà comunque accedere a file e rete secondo i permessi del sistema operativo.

```sh
vaultcenter -w equipe -p editor -e dev approve -- /opt/tools/editor check
```

Poi usa gli stessi argomenti nella configurazione del server.

```json
["-w", "equipe", "-p", "editor", "-e", "dev", "mcp", "--", "/opt/tools/editor", "check"]
```

A ogni esecuzione, il nucleo verifica la revisione del progetto, l'identità della cartella, l'eseguibile e il suo SHA-256, gli argomenti, le variabili e la scadenza. L'approvazione vale 60 minuti per impostazione predefinita. Definisci un intervallo da 1 a 1440 con `approve --ttl-minutes 15 -- ...`. Il blocco della finestra non annulla un'autorizzazione in corso. Il server fissa la revisione all'avvio. Se i collegamenti cambiano, riavvia l'MCP e rivedi i permessi.

Il processo parte con l'ambiente pulito, solo le variabili autorizzate e, su Unix, un `PATH` fisso. La modalità agente rifiuta le variabili di controllo, scarta i tre flussi del processo e limita l'esecuzione a cinque minuti. L'agente riceve solo il risultato. L'operazione viene registrata nel catalogo locale.

Per impedire nuove esecuzioni, esegui `vaultcenter -w equipe -p editor -e dev revoke -- /opt/tools/editor check`. Revocare non termina un processo che ha già ricevuto le variabili. Anche cambiare i collegamenti invalida le approvazioni precedenti.

## Confine di fiducia {#fronteira-de-confianca}

- Configura il server in una posizione controllata dal proprietario, fuori dai repository di terzi. Usa un processo per ambiente e un'identità AWS con accesso minimo.
- Se l'agente ha anche accesso illimitato al terminale, al profilo AWS o ai file dell'utente, potrà agire al di fuori dei limiti del protocollo. Isola l'agente dall'utente che custodisce le credenziali ogni volta che questo è il rischio.
- Usa `vaultcenter_run` solo con attività attendibili. Il server gestisce una richiesta alla volta e attende la fine dell'attività o il limite di cinque minuti.
- La comunicazione usa un messaggio JSON-RPC per riga, con un limite di 64 KiB per messaggio ricevuto. Il client inizia con `initialize` e `notifications/initialized`. Il server non apre alcuna porta di rete.
