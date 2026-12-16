---
title: Sessioni AWS temporanee
---

# Sessioni AWS temporanee per un'attività locale

`vaultcenter-session` consegna credenziali temporanee a un programma scelto dal proprietario del vault. Usa il profilo, l'account e la regione di un'[area di lavoro AWS già collegata](aws.md). Funziona dal terminale, senza strumenti di esecuzione nell'MCP e senza creare una chiave nel vault, in SSM o in un file `.env`.

## Quando usarlo {#quando-usar}

Usalo per un'attività breve il cui risultato possa essere verificato dal codice di uscita o dall'effetto atteso sul servizio. Il programma gira nella cartella corrente, senza input standard, output standard né errore standard. VaultCenter riporta il codice di uscita. Non usarlo con servizi che devono funzionare in modo continuo o aprire un terminale interattivo.

Compila con `cargo build --release --locked -p vaultcenter --bin vaultcenter-session`. Gli esempi usano nomi fittizi. Sostituisci l'area di lavoro, il ruolo e il percorso con il programma installato.

### Assumere un ruolo per 15 minuti {#assumir-uma-funcao-por-15-minutos}

```sh
vaultcenter-session -w equipe \
  --role-arn arn:aws:iam::111122223333:role/dev/Leitor \
  --minutes 15 -- /opt/exemplo/bin/verificar
```

Il ruolo deve esistere nell'account dell'area di lavoro e consentire al principal del profilo di assumerlo. Scegli un ruolo con i permessi minimi dell'attività. [STS AssumeRole](https://docs.aws.amazon.com/STS/latest/APIReference/API_AssumeRole.html) emette una nuova sessione dopo l'approvazione. Con questo comando il valore predefinito è 15 minuti e il limite è 60. Una credenziale permanente del profilo può firmare la richiesta a STS, ma non viene mai consegnata al programma. Non c'è creazione di ruoli né modifica di policy IAM.

### Riutilizzare il tempo residuo di una sessione di profilo {#reutilizar-o-tempo-restante-de-uma-sessao-de-perfil}

```sh
vaultcenter-session -w equipe -- /opt/exemplo/bin/verificar
```

Senza `--role-arn`, il profilo deve fornire una credenziale temporanea con token, scadenza nota e tra 30 secondi e 60 minuti di validità residua. Se la sessione SSO dura di più, usa un ruolo di durata inferiore. Il comando non apre il browser, non rinnova l'accesso in modo interattivo e non accetta una credenziale permanente come alternativa.

## Cosa controllare prima di approvare {#o-que-conferir-antes-de-aprovar}

1. Controlla l'account, il profilo, la regione, il ruolo o la modalità di sessione, la cartella, l'eseguibile, lo SHA-256 e gli argomenti. Non mettere segreti negli argomenti. Compaiono nella revisione e possono restare salvati nella cronologia del terminale.
2. Digita `EXECUTAR` e la password locale di VaultCenter. La revisione scade in cinque minuti e vale una volta sola. Il programma viene ricontrollato prima dell'avvio. Una nuova esecuzione richiede un'altra autorizzazione.
3. Controlla il codice di uscita. L'evento `awsSession` registra l'area di lavoro, la regione, l'ora e il risultato dopo il tentativo, senza gli argomenti né i valori delle credenziali.

Il client consulta [GetCallerIdentity](https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html) per confermare l'account di origine. Quando c'è un ruolo, verifica anche l'identità della nuova sessione con le credenziali emesse. Un account diverso, un ruolo divergente, l'assenza del token, una chiave permanente, una scadenza sconosciuta o una durata fuori dall'intervallo interrompono l'operazione.

Il programma riceve `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `AWS_REGION` e `AWS_DEFAULT_REGION` in un ambiente pulito. La consultazione dei metadati EC2 e le sostituzioni degli endpoint tramite configurazione sono disattivate. Il profilo di origine e le altre chiavi del vault non vengono iniettati. L'avviatore limita l'attesa al tempo residuo della sessione e prova a terminare l'attività al raggiungimento di quel limite. La scadenza effettiva è applicata da AWS.

**Il programma e i suoi discendenti possono usare o copiare le credenziali.** Esegui solo codice attendibile. La revisione dell'eseguibile non verifica le dipendenze, gli script passati come argomenti né gli accessi fatti dal programma stesso. Il prefisso SSM dell'area di lavoro limita le operazioni di VaultCenter, non i permessi della sessione in IAM. Terminare l'attività non revoca la sessione su AWS. La credenziale può restare valida fino alla scadenza.

## Amazon Bedrock {#amazon-bedrock}

Un programma che usa un SDK di AWS con autenticazione SigV4 può usare la sessione descritta sopra, purché il ruolo consenta l'operazione e il modello. Un client che richiede `AWS_BEARER_TOKEN_BEDROCK` ha bisogno di un altro formato. AWS offre un [generatore ufficiale di token brevi per Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/api-keys-generate.html) per Python, JavaScript e Java. Un consumatore compatibile può chiamare il generatore in memoria a partire dalla sessione temporanea. Il token eredita i permessi del principal e scade al massimo con la sessione di origine. VaultCenter non converte la chiave permanente di Bedrock e non scrive il token generato.
