# Risoluzione dei problemi

Problemi comuni, cosa significano e cosa fare. Se il tuo caso non è qui, apri una [issue su GitHub](https://github.com/DanielMendesSensei/VaultCenter/issues) con dati fittizi. Per i problemi di sicurezza, usa il [canale privato](security.md#comunicar-problemas).

## Portachiavi non disponibile {#chaveiro-indisponivel}

Il vault locale conserva la chiave di crittografia nel portachiavi di sistema. Su Linux questo richiede una sessione grafica con Secret Service, come GNOME Keyring.

1. Controlla di aver effettuato l'accesso dalla sessione grafica, e non solo tramite SSH.
2. Sblocca il portachiavi e riprova.
3. Se la voce del portachiavi è sparita, non cancellare il catalogo né reinstallare l'app: non recupera la chiave. Conserva la vecchia cartella e ripristina un backup in un'installazione separata, come mostra la [guida al vault locale](local-vault.md#recuperar-em-outro-computador).

## L'app non si apre: versione di glibc {#o-app-nao-abre-versao-da-glibc}

I build pubblicati richiedono glibc 2.39 o più recente. Le distribuzioni più vecchie mostrano un errore con `GLIBC_2.39 not found`. Aggiorna la distribuzione oppure [compila dal codice](install.md#compilar).

## `vaultcenter: command not found` {#vaultcenter-command-not-found}

I pacchetti RPM e DEB mettono la CLI in `/usr/lib/vaultcenter/bin`, fuori dal `PATH`. Crea un collegamento in `~/.local/bin`, come mostra l'[installazione](install.md#instalar).

## L'agente non vede gli strumenti di VaultCenter {#o-agente-nao-ve-as-ferramentas}

Con la mappa privata dei progetti, il server MCP offre strumenti solo quando il processo parte dentro una cartella registrata. Fuori dalla mappa resta senza strumenti, di proposito.

- Controlla che il client abbia aperto la sessione nella cartella del progetto.
- Controlla che la cartella sia in `~/.config/vaultcenter/projects.json`.
- Dopo aver cambiato i collegamenti, riavvia la sessione MCP. La vecchia sessione continua con la revisione precedente.

I dettagli sono in [Agenti e MCP](agents.md#usar-varios-projetos-locais-com-uma-configuracao).

## La richiesta dell'IA è sparita {#o-pedido-da-ia-sumiu}

Le richieste in attesa scadono dopo 15 minuti. Chiedi di nuovo all'agente e apri **Richieste dell’IA** nel vault corrispondente. Se la scheda di revisione non compare nella chat, usa **Vault locale → Richieste dell’IA → Esamina gruppo**.

## La scheda compare senza pulsanti {#o-cartao-aparece-sem-botoes}

Nelle versioni 0.6.0 e 0.7.0, la scheda dell'MCP App resta ferma su "Review in VaultCenter", senza **Esamina su questo computer**. Il client blocca lo script della scheda perché il suo hash nella policy di sicurezza (CSP) della scheda era obsoleto in quelle versioni. La versione 0.7.1 corregge il difetto: aggiorna VaultCenter e riavvia il client IA. Fino all'aggiornamento, la richiesta resta valida: apri **Vault locale → Richieste dell’IA** nell'app e approva da lì.

## Il selettore di progetto non compare {#o-seletor-de-projeto-nao-aparece}

La modalità `--choose-project`, usata nei client senza una cartella fissa come Claude Desktop, apre il selettore tramite Zenity. Installa Zenity e controlla che il client giri nella tua sessione grafica.

## `doctor` termina con codice 2 {#doctor-termina-com-codigo-2}

La diagnostica usa tre codici di uscita:

| Codice | Significato |
| --- | --- |
| `0` | Tutto aggiornato. |
| `2` | Manca qualche nome oppure qualche programma è stato eseguito con una versione vecchia. Riavvia il programma o controlla i collegamenti. |
| `1` | La consultazione è fallita, per esempio per una sessione AWS scaduta. |

## L'esecuzione è stata rifiutata {#a-execucao-foi-recusada}

Un'autorizzazione decade quando cambia la cartella, un collegamento o l'eseguibile. Il nucleo confronta lo SHA-256 dell'eseguibile a ogni esecuzione, quindi anche un aggiornamento del programma richiede una nuova approvazione. Esamina il comando e autorizza di nuovo.

Fuori da un terminale interattivo, l'esecuzione avviene in modalità ristretta: senza input e senza output, con un limite di cinque minuti.

## La sessione AWS è scaduta {#a-sessao-aws-expirou}

Rinnova l'accesso del profilo con `aws sso login --profile <perfil>` oppure `aws login --profile <perfil>` e riprova. I profili che dipendono da `credential_process` non sono supportati, e nemmeno le regioni della Cina. Vedi [AWS Parameter Store](aws.md#perfis).

## L'importazione ha rifiutato un valore {#a-importacao-recusou-um-valor}

L'importazione non sostituisce un valore diverso già conservato nella destinazione. Scegli un altro percorso oppure controlla quale dei due è giusto prima di scrivere una nuova versione. Se un errore di rete interrompe più creazioni su AWS, controlla `list` e `audit` prima di ripetere.

## Una traduzione sembra sbagliata {#uma-traducao-parece-errada}

Le traduzioni dell'app e di questa documentazione sono state fatte con l'IA e non sono ancora passate da madrelingua. Nelle finestre di dialogo dell'app, il pulsante **English** mostra il testo di riferimento. Prima di approvare qualcosa, controlla la cartella, l'ambiente, l'azione e la destinazione. Le correzioni sono benvenute; vedi [Lingue](languages.md#como-contribuir).
