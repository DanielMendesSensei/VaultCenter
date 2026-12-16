---
title: Programmi locali
---

# Programmi locali su Linux

Il binario opzionale `vaultcenter-app` avvia programmi collegati a progetti di sviluppo del vault locale. La revisione viene fatta dal proprietario del vault in un terminale. Questo permesso è indipendente dalle approvazioni dei comandi dell'MCP e non aggiunge strumenti al server MCP.

## Prima di usarlo {#antes-de-usar}

Usalo solo in una sessione personale e con un adattatore di cui hai esaminato il codice. Ogni adattatore è un programma Python locale. Riceve i valori delle variabili tramite l'ambiente. Il codice dell'applicazione e i processi figli possono avere accesso alle credenziali. Scegli solo i nomi necessari e rimuovi le variabili dall'ambiente dei sottoprocessi che non le usano. Qualsiasi processo dello stesso utente in grado di eseguire l'avviatore può richiedere un profilo autorizzato. Proteggi anche quell'account di sistema.

L'avviatore verifica il percorso, l'identità della cartella, i collegamenti, l'interprete, l'adattatore e i file elencati nel profilo. La verifica non copre automaticamente tutte le dipendenze né impedisce sostituzioni simultanee di file da parte di un altro processo dello stesso account. Usa cartelle private ed evita progetti che eseguono codice di terzi senza revisione. L'isolamento di rete deve essere implementato nel verificatore di ciascun progetto. L'opzione `check` chiude l'input standard e scarta gli output.

## Preparare un profilo {#preparar-um-perfil}

Compila con `cargo build --release --locked -p vaultcenter --bin vaultcenter-app`. Installa il binario in una cartella personale protetta. Crea una cartella privata in `~/.local/lib/vaultcenter/consumers/` per i tuoi adattatori. Ogni file deve avere permesso `0600` o `0700`. Il Python di sistema esegue il file con `-I -B`. Tra l'avviatore e l'adattatore non c'è alcun interprete di comandi.

Conserva il piano in un JSON privato, fuori dal repository. Usa percorsi assoluti reali. L'esempio presuppone che il progetto sia già registrato nell'ambiente `dev`.

```json
[
  {
    "id": "exemplo-check",
    "project": "exemplo",
    "dir": "/home/usuario/projeto",
    "source": ".env",
    "script": "/home/usuario/.local/lib/vaultcenter/consumers/conferir.py",
    "args": [],
    "files": ["/home/usuario/projeto/carregador.py"],
    "forward": false,
    "check": true,
    "names": ["EXAMPLE_TOKEN"]
  }
]
```

Il campo `names` assente o vuoto include tutti i collegamenti. Il campo `source` indica il file usato nel confronto iniziale. Con `forward` attivo, l'adattatore deve convalidare gli argomenti prima di usarli. Non accettare mai un programma arbitrario, un comando di shell, una directory di plugin o un file di configurazione scelto dal chiamante. Non includere credenziali negli argomenti.

## Verificare e autorizzare {#conferir-e-autorizar}

Nell'approvazione locale, digita `ATIVAR` e usa la password di VaultCenter. La digitazione resta nascosta. Puoi riprovare fino a tre volte per revisione oppure premere Invio con il campo vuoto per annullare.

```sh
plano="$HOME/.config/vaultcenter/applications.json"
vaultcenter-app review "$plano" --details
vaultcenter-app approve "$plano" --compare --checks-only
vaultcenter-app run exemplo-check
vaultcenter-app status
```

L'opzione `--compare` confronta i valori collegati nel vault e nel file originale prima di registrare le autorizzazioni. Una differenza annulla il gruppo. Un test utile deve aprire il caricatore dell'applicazione con una copia privata della configurazione senza le righe migrate. Controlla il risultato prima di togliere quelle righe dall'originale. Conserva una copia crittografata e ripeti il test dopo la sostituzione.

Per includere i profili d'uso normale, esamina lo stesso piano e approva senza `--checks-only`. La validità predefinita è di 24 ore. L'opzione esplicita `--until-revoked` mantiene i profili autorizzati fino alla revoca o alla modifica dei collegamenti. Dopo la pulizia dei file, ometti `--compare` al rinnovo. Una modifica a un file fissato impedisce l'esecuzione fino a una nuova revisione.

```sh
vaultcenter-app revoke exemplo-check
vaultcenter-app revoke --all
```

La revoca riguarda le nuove esecuzioni. I processi esistenti possono continuare con le credenziali precedenti fino a un riavvio. I profili non viaggiano nella copia portatile del vault. Conserva separatamente il piano e gli adattatori e controlla i permessi quando ripristini un'installazione.

## Aggiungere identificatori dopo la migrazione {#acrescentar-identificadores-depois-da-migracao}

Quando un identificatore pubblico ha lo stesso testo di una credenziale di test, mantieni riferimenti distinti. In questo modo, sostituire la credenziale non cambia l'identificatore. Prepara un piano con tutti i profili di un solo progetto, la stessa cartella e lo stesso file di origine. Usa `review` prima di `approve` con l'opzione `--add-id=EXAMPLE_CLIENT_ID`. L'opzione può essere ripetuta per nomi che terminano con `_CLIENT_ID` o `_ACCESS_KEY_ID`. Ogni variabile ottiene un proprio riferimento in `/local/<projeto>/dev/`.

La revisione mostra i nomi e le destinazioni. Il file deve restare invariato fino alla conferma. La nuova revisione del progetto invalida le autorizzazioni precedenti e registra solo i profili approvati. L'operazione non rimuove righe dal file di origine. Ripeti i test con la configurazione pulita prima di modificare il file. Aggiorna i manifesti e le copie dopo la modifica.
