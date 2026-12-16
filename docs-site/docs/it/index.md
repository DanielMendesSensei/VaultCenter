---
title: Home
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Una sola chiave per più progetti, senza `.env` sparsi per il disco

VaultCenter conserva i segreti di sviluppo sul tuo computer, crittografati dal portachiavi di sistema, e consegna ogni valore solo al programma che hai autorizzato. Quando devi condividerli con un team, collega AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Installa](install.md){ .md-button .md-button--primary }
[:lucide-bot: Installa con la tua IA](ai-setup.md){ .md-button }
[:lucide-circle-play: Primi passi](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Schermata delle chiavi di VaultCenter: la chiave OpenAI è alla versione 2 e alimenta due progetti, uno aggiornato e uno ancora alla versione 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Versione 0.7.1 · Linux x86-64 · licenza MIT</span>

## Cosa puoi fare {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Vault locale**

    ---

    Crea chiavi, importa un `.env` e conserva ogni versione con XChaCha20-Poly1305. Funziona offline e non richiede un account da nessuna parte.

    [Vault locale e ripristino](local-vault.md)

-   :lucide-folder:{ .lg } **Progetti e collegamenti**

    ---

    Collega la stessa chiave a più progetti, ciascuno con il nome di variabile che il programma si aspetta, e scopri chi usa ancora la versione vecchia.

    [Concetti](concepts.md)

-   :lucide-bot:{ .lg } **Richieste dell’IA**

    ---

    L'agente chiede di generare, salvare, importare o collegare una chiave tramite MCP. Tu approvi nell'app, con la password e la conferma di sistema. Il valore non passa mai dalla chat.

    [Agenti e MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotazione e avvisi**

    ---

    Ricevi promemoria di scadenza, genera periodicamente nuovi segreti interni e rinnova le chiavi degli account di servizio OpenAI.

    [Rotazione e avvisi](rotation.md)

-   :lucide-cloud:{ .lg } **AWS opzionale**

    ---

    Collega un prefisso di Parameter Store per profilo, account e regione, oppure consegna a un programma una sessione AWS che scade in pochi minuti.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Backup crittografato**

    ---

    Crea una copia protetta da una frase di recupero e, su Linux, invia una nuova copia al tuo bucket S3 a ogni modifica.

    [Backup automatico su S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminale**

    ---

    La CLI `vaultcenter` usa lo stesso vault dell'app: importa, collega, controlla le versioni ed esegue le attività autorizzate.

    [VaultCenter nel terminale](cli.md)

-   :lucide-languages:{ .lg } **50 lingue**

    ---

    L'interfaccia segue la lingua del sistema e funziona senza rete. Questa documentazione segue le stesse lingue.

    [Lingue](languages.md)

</div>

## Come funziona {#como-funciona}

1. **Conservi la chiave una sola volta.** Il valore resta crittografato nel vault locale. La chiave di crittografia sta nel portachiavi di sistema, fuori dal database.
2. **Ogni progetto punta a quella chiave.** L'editor riceve `MODEL_KEY` e l'indicizzatore riceve `API_KEY`, entrambe lette da `/local/shared/model`.
3. **Solo il programma autorizzato riceve il valore.** Controlli l'eseguibile, la cartella e gli argomenti, autorizzi ed esegui. Alla prossima esecuzione il programma riceve già la nuova versione della chiave.

!!! tip "Nessuna credenziale per provare"
    Nella prima schermata dell'app scegli **Prova con dati di esempio**. La demo usa valori fittizi, non chiama AWS e non avvia programmi. La procedura passo per passo è in [Primi passi](quickstart.md#experimentar-com-dados-de-exemplo).

## Prima di usarlo con dati reali {#antes-de-usar-com-dados-reais}

Il desktop è stato testato su Fedora 44 x86-64. Windows e macOS non sono ancora stati validati. Un programma autorizzato può leggere e trasmettere le variabili che riceve, quindi autorizza solo ciò che hai esaminato. Leggi il [modello di sicurezza](security.md) prima di mettere nel vault segreti di produzione.
