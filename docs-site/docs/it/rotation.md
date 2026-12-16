---
title: Rotazione e avvisi
---

# Rotazione e avvisi nel vault locale

L'aggiornamento mantiene le chiavi esistenti. **Nessuna sostituzione automatica è attiva per impostazione predefinita.** VaultCenter mostra l'età delle chiavi locali e ti permette di scegliere una policy per ogni riferimento. Una connessione a Parameter Store, da sola, non concede l'autorizzazione a emettere o revocare credenziali.

## Seguire le scadenze {#acompanhar-vencimentos}

1. Apri **Vault locale → Chiavi → Rotazione e avvisi** sulla chiave desiderata. Controlla il percorso, la versione e le applicazioni collegate.
2. Attiva la pianificazione e usa il promemoria per le credenziali emesse da servizi esterni. Definisci un intervallo da 1 a 365 giorni e un anticipo inferiore all'intervallo. Puoi anche indicare la scadenza della versione corrente presso il fornitore.
3. Controlla la revisione, digita la password locale e approva la conferma nativa. La cronologia della policy mostra i 50 eventi più recenti con data, risultato e versioni. La cronologia dei valori resta separata.

Il prossimo avviso considera la prima scadenza tra l'età della versione locale e la data indicata. Il calcolo dell'età parte dal salvataggio locale, che può essere avvenuto dopo l'emissione. La scadenza indicata vale fino alla fine della giornata nel fuso orario locale e smette di valere quando la versione cambia. Non aspettare l'ultimo giorno per sostituire una credenziale che potrebbe scadere prima. La schermata segnala anche i riferimenti senza policy a partire da 83 giorni, con revisione a 90 giorni. È un avviso sull'età, senza cancellazione né modifica dei valori.

## Generare un segreto per uso interno {#gerar-um-segredo-de-uso-interno}

Usa **Genera un nuovo segreto interno** solo se tutti i lati dell'integrazione leggono lo stesso riferimento e riesci a riavviarli in modo coordinato. L'ultimo componente del percorso deve essere `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` o `landing_bff_service_token`. Il nome è solo un filtro iniziale. Verifica la finalità e il formato richiesto dal programma.

L'opzione genera 32 byte casuali rappresentati da 64 caratteri esadecimali. Il vault autentica la versione corrente, scrive la candidata, la rilegge e ne verifica il valore all'interno della stessa transazione. Un errore annulla la scrittura. La revisione include i progetti, gli ambienti e le variabili collegate. Le modifiche alla versione o ai collegamenti richiedono una nuova revisione. Per anticipare la sostituzione, usa **Ruota ora** in una policy di generazione già approvata.

**Riavvia i consumatori.** I processi esistenti conservano il vecchio ambiente. La verifica locale protegge la scrittura, ma non testa i servizi esterni. Evita di automatizzare un'integrazione che non tollera una transizione tra versioni. Per JWT, crittografia dei dati, webhook, database e password di terzi, usa i promemoria e la procedura dell'emittente.

## OpenAI con account di servizio {#openai-com-conta-de-servico}

Questa integrazione è opzionale e richiede un account di servizio dedicato in un progetto OpenAI. Preferisci la [federazione delle identità](https://developers.openai.com/api/docs/guides/workload-identity-federation) quando il tuo ambiente può fare a meno di una credenziale amministrativa permanente. VaultCenter 0.7.0 usa l'[Admin API](https://developers.openai.com/api/docs/guides/api-keys) per creare un nuovo riferimento. Non adotta chiavi personali o già esistenti. Verifica i permessi dell'organizzazione e i limiti di validità prima di attivare.

L'esempio usa identificatori fittizi e concede solo la lettura dei modelli. Per un'applicazione reale, rivedi gli ambiti necessari e ripeti `--scope` per ogni permesso aggiuntivo. Il ruolo dell'account e la chiave devono consentire `api.model.read`. Non mettere mai la credenziale amministrativa negli argomenti, nei file di progetto o nella chat.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Controlla il piano nel terminale locale. L'approvazione con `ATIVAR` e la password del vault autorizza immediatamente la prima emissione e le sostituzioni successive. Inserisci la chiave amministrativa solo nel campo nascosto. Resta crittografata in questa installazione e fuori dai collegamenti, dall'MCP e dal backup portatile.
2. Il client richiede la conferma della validità, verifica il progetto, il titolare e lo stato e testa l'autenticazione elencando i modelli. Questa consultazione non esegue inferenza. Il fornitore può omettere gli ambiti nella risposta. Controlla anche i permessi nel pannello prima di modificare una policy di accesso.
3. Collega `/local/managed/openai/exemplo` nell'app. Testa un comando autorizzato in ogni progetto e ambiente che eserciti davvero l'integrazione. Nell'avviatore locale, usa una verifica che riceva tutti i collegamenti. Il primo ciclo attende almeno un collegamento e registrazioni di successo con la versione corrente.
4. Alla scadenza, VaultCenter emette, convalida e scrive un'altra versione. La precedente resta in sospeso. Riavvia gli altri processi prima di concludere le verifiche. **Un comando con uscita zero per progetto e ambiente non dimostra che tutti i processi siano migrati.** Una nuova verifica dell'autenticazione e dei collegamenti precede la revoca esclusiva della chiave precedente generata da VaultCenter.
5. La scadenza presso il fornitore continua a valere se il computer resta spento, la rete cade, il portachiavi è bloccato o un consumatore resta in sospeso. Scegli una validità superiore all'intervallo, con margine sufficiente per i test. Non ci sarà un'altra emissione finché la sostituzione precedente è in sospeso.

### Interrompere o riconciliare un errore {#interromper-ou-reconciliar-uma-falha}

Se il fornitore non conferma un'emissione o un'eliminazione, l'automazione interrompe i nuovi tentativi di quell'operazione. Controlla nel pannello l'account di servizio e il nome `VaultCenter-<alias>-v<N>`. Una risposta incompleta può significare che una chiave è stata creata. Identifica quale versione è in uso prima di ritirare le credenziali. Non ripetere mai un'emissione alla cieca.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

La disattivazione richiede conferma e password. Rimuove l'autorizzazione amministrativa locale e conserva le chiavi già emesse. Per ripartire dopo la disattivazione, rivedi il fornitore, usa un altro alias e migra i collegamenti. Dopo aver ripristinato un backup in un'altra installazione, la cronologia crittografata resta disponibile senza importare le policy né le autorizzazioni della macchina precedente.

## Quando gira il pianificatore {#quando-o-agendador-roda}

Con il desktop aperto, il pianificatore consulta le policy all'avvio e poi ogni 15 minuti. La finestra può essere bloccata. Il portachiavi della sessione deve essere disponibile. Chiudere l'applicazione interrompe questo pianificatore. Su Linux, il timer utente opzionale controlla ogni ora, anche con il desktop chiuso. Nessun timer viene installato o attivato dall'aggiornamento.

Il comando `vaultcenter-rotate tick --notify` elabora le azioni autorizzate già scadute. **Può effettuare sostituzioni reali.** L'output contiene solo conteggi. Le notifiche opzionali usano `/usr/bin/notify-send`. Entrambe le modalità di esecuzione usano lo stesso blocco per evitare cicli simultanei.

Per installare il timer opzionale con i file del pacchetto RPM o DEB, controlla il contenuto delle unità prima di abilitarle. Nel pacchetto portatile, sostituisci la prima riga con la cartella estratta. Se in `~/.local/bin` esiste già un eseguibile con lo stesso nome, verifica l'origine prima di sostituirlo.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Per fermare il timer, esegui `systemctl --user disable --now vaultcenter-rotate.timer`. Disattiva anche la policy di ogni chiave per interrompere l'esecuzione da parte del desktop. Il timer distribuito presuppone la cartella dati predefinita su Linux.

Vedi anche [sessioni AWS temporanee](temporary-sessions.md), [funzionalità per fornitore](providers.md) e [limiti di sicurezza](security.md).
