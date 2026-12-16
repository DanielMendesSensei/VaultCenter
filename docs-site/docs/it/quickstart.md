# Primi passi

Questa guida ti porta dal primo sblocco fino a un programma che riceve la chiave giusta. Servono circa dieci minuti. Se preferisci vedere prima l'app in funzione, parti dalla [demo con dati di esempio](#experimentar-com-dados-de-exemplo).

## Creare la password locale {#criar-a-senha-local}

Apri VaultCenter nella tua sessione grafica e crea una password di almeno 12 caratteri. Sblocca la finestra e protegge le operazioni sensibili, nell'app e nel terminale. Chi usava già la versione 0.1 entra con la stessa password.

Alla prima apertura la lingua segue quella del sistema. Per cambiarla, usa il selettore nella schermata di accesso oppure, più tardi, in **Impostazioni**.

## Conservare la prima chiave {#guardar-a-primeira-chave}

1. Nel **Vault locale**, apri **Chiavi** e fai clic su **Nuova chiave**. Con il vault vuoto, il pulsante si chiama **Crea chiave**.
2. In **Percorso nel vault**, scegli un nome che dica a cosa serve la chiave, per esempio `/local/shared/model`. Incolla il valore in **Valore della chiave**.
3. Salva. La chiave compare nell'elenco con la versione `v1`.

Per controllare il valore in seguito, **Mostra chiave** ne visualizza il contenuto per 15 secondi, e **Copia chiave** prova a cancellare la copia dagli appunti dopo 30 secondi. Entrambe le azioni richiedono la password locale.

Per portare dentro un intero file, usa **Importa file .env**. L'app mostra i nomi, segnala i duplicati e ti lascia scegliere la destinazione di ogni variabile. Il file originale resta dov'è, e l'importazione rifiuta di sostituire un valore diverso già conservato.

!!! warning "Il portachiavi deve essere disponibile"
    Su Linux il vault usa il Secret Service della sessione, come GNOME Keyring. Se l'app avvisa che il portachiavi non è disponibile, sblocca il portachiavi e riprova. Vedi [Risoluzione dei problemi](troubleshooting.md#chaveiro-indisponivel).

## Collegare la chiave a un progetto {#ligar-a-chave-a-um-projeto}

1. In **Progetti**, registra la cartella del progetto e l'ambiente, di solito `dev`.
2. Fai clic su **Collega** e associa il nome che il programma si aspetta, come `MODEL_KEY`, al percorso `/local/shared/model`.
3. Ripeti in un altro progetto, se vuoi. Ogni progetto può usare un nome diverso per la stessa chiave.

| Progetto | Variabile ricevuta | Origine |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indicizzatore | `API_KEY` | `/local/shared/model` |

## Autorizzare ed eseguire {#autorizar-e-executar}

VaultCenter consegna i valori solo a un comando che hai esaminato. Controlla l'eseguibile, la cartella e gli argomenti prima di autorizzare. L'autorizzazione ha una durata limitata e decade da sola quando cambi la cartella o i collegamenti del progetto.

Dal terminale, il flusso è questo:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

Il programma riceve le variabili nell'ambiente. Quando la chiave ottiene una nuova versione, il programma riceve la nuova versione alla prossima esecuzione. Il comando `vaultcenter -p editor doctor` indica chi è ancora alla versione vecchia. I dettagli sono in [VaultCenter nel terminale](cli.md#autorizar-e-executar).

## Creare il primo backup {#criar-o-primeiro-backup}

Apri **Impostazioni → Crea backup**, conferma la password e scegli una frase di recupero di almeno 16 caratteri. Conserva il file `.vcbackup` su un altro dispositivo e la frase in un altro posto.

!!! danger "La sola password non recupera nulla"
    I valori dipendono dalla chiave conservata nel portachiavi di sistema. Se il portachiavi originale va perso e non c'è un backup recuperabile, la password di VaultCenter non riporta indietro i valori. La [guida al vault locale](local-vault.md#criar-uma-copia) spiega come testare il ripristino.

## Provare con dati di esempio {#experimentar-com-dados-de-exemplo}

Nella prima schermata scegli **Prova con dati di esempio**. La demo usa valori sintetici, non chiama AWS, non apre file di segreti e non avvia programmi.

1. Seleziona **OpenAI**. I due progetti usano la stessa chiave con nomi diversi.
2. Fai clic su **Simula la rotazione**. La versione della chiave avanza e i due progetti risultano contrassegnati come non aggiornati.
3. Fai clic su **Riavvia** in un solo progetto. Confronta le versioni e apri **Cronologia** per simulare un ripristino.

La demo conserva lo stato tra una sessione e l'altra. Lo stesso scenario esiste nel terminale:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Prossimi passi {#proximos-passos}

- Scopri il vocabolario dell'app in [Concetti](concepts.md).
- Collega un account AWS per condividere le chiavi con il team in [AWS Parameter Store](aws.md).
- Lascia che un agente IA chieda le chiavi senza vederne i valori in [Agenti e MCP](agents.md).
- Configura i promemoria di scadenza in [Rotazione e avvisi](rotation.md).
