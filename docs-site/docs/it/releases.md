# Versioni

VaultCenter segue il versionamento semantico. I pacchetti di ogni versione pubblicata si trovano nella [pagina delle versioni di GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), con il file `SHA256SUMS`. La 0.7.3 e la 0.7.2 sono uscite il 17/12/2026 e la 0.7.1 il 16/12/2026; le altre versioni qui sotto sono uscite il 15/12/2026.

## 0.7.3 {#0-7-3}

Revisione dei messaggi dell'app.

- I messaggi dell'interfaccia sono stati rivisti in 20 lingue. C'erano parole con un altro significato, frasi che dicevano il contrario dell'originale e passaggi scritti nella lingua standard vicina invece che nella varietà corrispondente.
- Le pagine di questa documentazione seguono le nuove etichette in 16 lingue.

Le traduzioni non sono ancora state riviste da madrelingua.

## 0.7.2 {#0-7-2}

Lingue dell'app e dell'MCP App.

- La scheda dell'MCP App ora compare nelle 50 lingue dell'app. Segue la lingua del client IA e scrive da destra a sinistra nelle lingue che lo richiedono.
- Le etichette dell'interfaccia sono state corrette in 46 lingue. C'erano parole con un altro significato, nate dalla traduzione automatica, e lo stesso concetto con due o tre nomi.
- L'esempio del campo Progetto, il comando `aws login`, il file `desktop.phc` e il numero di versione non vengono più tradotti.

Le traduzioni non sono ancora state riviste da madrelingua. La scheda arriva dentro `vaultcenter`. Dopo l'aggiornamento, riavvia il client IA perché il processo MCP carichi la nuova versione.

## 0.7.1 {#0-7-1}

Correzione dell'MCP App.

- La scheda di revisione torna a funzionare in Claude e in Codex. Nelle versioni 0.6.0 e 0.7.0, il client bloccava lo script della scheda perché il suo hash nella policy di sicurezza (CSP) era obsoleto.
- La scheda ora si chiama MCP App e segue il design system dell'app.
- Un nuovo test confronta l'hash dello script con la CSP e con la versione pubblicata, perché il difetto non si ripresenti.

La scheda arriva dentro `vaultcenter`. Dopo l'aggiornamento, riavvia il client IA perché il processo MCP carichi la nuova versione.

## 0.7.0 {#0-7-0}

Rotazione e credenziali temporanee.

- Avvisi di scadenza e cronologia per chiave in **Vault locale → Chiavi → Rotazione e avvisi**.
- Generazione periodica di segreti interni compatibili, con policy approvata per chiave.
- Rotazione opzionale delle nuove chiavi degli account di servizio OpenAI.
- `vaultcenter-session`: sessioni AWS STS da 15 a 60 minuti per un programma approvato nel terminale.
- Matrice delle [funzionalità per fornitore](providers.md).

Le autorizzazioni di rotazione e di sessione richiedono una conferma locale, fuori dall'MCP. Le chiavi importate restano solo con promemoria.

## 0.6.0 {#0-6-0}

Backup automatico su S3.

- Servizio opzionale per Linux che invia una nuova copia crittografata a ogni modifica del vault.
- L'installer del servizio ora è incluso in RPM, DEB e nel pacchetto completo.
- Correzione: i percorsi lunghi non sforano più le righe di chiavi e progetti.

## 0.5.0 {#0-5-0}

Revisione dalla chat e di gruppo.

- Scheda MCP App che apre la revisione nell'app e segue stato e scadenza della richiesta, senza mostrare valori.
- Revisione di gruppo fino a 20 progetti di sviluppo con una sola password e conferma.
- `vaultcenter-app`: autorizzazione di programmi locali su Linux, separata dall'MCP.

## 0.4.0 {#0-4-0}

Lingue e progetti per cartella.

- Interfaccia in 50 lingue, con cambio senza rete.
- **Impostazioni → Informazioni su VaultCenter**, con versione, licenza e codice sorgente.
- Mappa privata dei progetti per usare lo stesso client MCP in più cartelle, con registrazione approvata nell'app.

## 0.3.0 {#0-3-0}

Richieste dell’IA.

- Coda **Richieste dell’IA**: l'agente chiede di generare, salvare, importare o collegare, e tu approvi con password e conferma di sistema.
- Le richieste scadono dopo 15 minuti. Cambiare i collegamenti revoca le autorizzazioni di quell'ambiente.

## 0.2.0 {#0-2-0}

Vault locale per impostazione predefinita. Versione interna, senza pacchetto pubblicato.

- Vault locale crittografato con la chiave nel portachiavi di sistema. AWS è diventato opzionale.
- Backup portatile protetto da una frase di recupero.
- Le vecchie autorizzazioni di programmi reali scadono durante la migrazione.

## 0.1.0 {#0-1-0}

Prima versione: desktop in Rust e Tauri, CLI e server MCP per organizzare i segreti dei progetti in AWS Parameter Store.
