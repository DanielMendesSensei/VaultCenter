---
title: AWS Parameter Store
---

# AWS Parameter Store

Il vault locale basta a chi lavora da solo. Per condividere le chiavi con un team, collega un prefisso di AWS Systems Manager Parameter Store. VaultCenter lavora con parametri gerarchici di tipo `SecureString` e non trasferisce mai valori tra il vault locale e AWS.

## Collegare dall'app {#conectar-pelo-app}

1. Configura un profilo di AWS CLI v2 con [accesso limitato al prefisso del progetto](#exemplo-de-politica-de-leitura). Apri il selettore dei vault e scegli di collegare un account. Seleziona il profilo e la regione.
2. Controlla l'account identificato da STS. Dai un nome al vault e indica una cartella, per esempio `/equipe/dev`. Usa vault diversi per l'account personale e per quello dell'organizzazione.
3. In **Chiavi**, scegli un parametro esistente o crea un `SecureString`. In **Progetti**, registra la cartella e l'ambiente. Usa **Collega** per associare il percorso al nome atteso dal programma.
4. Per migrare da un file, apri **Importa file .env**. Controlla i nomi, i duplicati e le destinazioni. Il file originale viene conservato, e l'importazione rifiuta di sostituire un valore diverso.
5. Autorizza un comando attendibile ed eseguilo. Il processo riceve le variabili nell'ambiente e, alla prossima esecuzione, le versioni aggiornate.

Un solo parametro può servire più di un progetto nello stesso vault.

| Progetto | Variabile ricevuta | Origine in SSM |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/equipe/dev/shared/model` |
| Indicizzatore | `API_KEY` | `/equipe/dev/shared/model` |

Il confronto dei duplicati è opzionale e avviene in memoria. La normale consultazione delle chiavi recupera solo i metadati. La cronologia permette di ripristinare una versione precedente come nuova versione. La sostituzione in SSM non emette né revoca la chiave presso il fornitore esterno. Gli stessi passaggi dal terminale sono in [VaultCenter nel terminale](cli.md#conectar-uma-conta).

## Trovare i parametri nella console {#encontrar-os-parametros-no-console}

Parameter Store fa parte di AWS Systems Manager (SSM). Nella [console di Systems Manager](https://console.aws.amazon.com/systems-manager/parameters/), scegli lo stesso account e la stessa regione del vault e apri **Parameter Store**.

## Profili {#perfis}

Usa un'identità di sviluppo con permessi limitati. Per IAM Identity Center, configura il profilo con `aws configure sso` e rinnova la sessione con `aws sso login --profile equipe-dev`. I profili con accesso tramite console usano `aws login --profile equipe-dev` quando sono compatibili con l'installazione di AWS CLI v2.

Il desktop usa la AWS CLI nel `PATH` per enumerare i profili e aprire l'accesso. L'SDK Rust risolve il profilo selezionato e verifica l'account tramite STS. I profili che dipendono da `credential_process` non sono supportati. Usa regioni commerciali della partizione `aws`. Gli endpoint di STS e SSM sono definiti dall'applicazione. Non usare endpoint personalizzati né regioni della Cina.

## Esempio di policy di lettura {#exemplo-de-politica-de-leitura}

L'esempio usa un account fittizio. Adatta regione, account e prefisso prima di assegnare i permessi. Inizia in un ambiente di test. Controlla i permessi già concessi da altre policy.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "ListMetadataInRegion",
      "Effect": "Allow",
      "Action": "ssm:DescribeParameters",
      "Resource": "*",
      "Condition": { "StringEquals": { "aws:RequestedRegion": "us-east-1" } }
    },
    {
      "Sid": "ReadOnlyProjectParameters",
      "Effect": "Allow",
      "Action": ["ssm:GetParameter"],
      "Resource": "arn:aws:ssm:us-east-1:123456789012:parameter/equipe/dev/*"
    }
  ]
}
```

L'azione [DescribeParameters](https://docs.aws.amazon.com/service-authorization/latest/reference/list_ssm.html) richiede `Resource: "*"`. Anche se la schermata filtra i risultati, questo permesso consente di consultare i metadati di altri parametri della regione fuori dall'applicazione. Non mettere segreti nei nomi o nelle descrizioni. Se i nomi stessi richiedono isolamento, separa gli account.

- Per consultare e ripristinare le versioni, aggiungi `ssm:GetParameterHistory` al secondo blocco. Questo permesso può esporre anche la versione corrente. Trattalo come accesso in lettura ai segreti.
- Per creare, importare, aggiornare o ripristinare, aggiungi `ssm:PutParameter` al secondo blocco. La verifica della scrittura richiede la lettura. Nessun flusso richiede il permesso di eliminazione.
- Il confronto e l'esecuzione usano `GetParameter` singolarmente. Non serve abilitare `GetParametersByPath`, né un accesso ampio a tutti i percorsi.
- Per i parametri protetti con una chiave KMS gestita dal cliente, controlla anche la policy di quella chiave. Limita i permessi alla chiave corretta. La lettura richiede `kms:Decrypt`, la scrittura Standard usa `kms:Encrypt` e quella avanzata usa `kms:GenerateDataKey`. Consulta la [documentazione sulla crittografia di Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/secure-string-parameter-kms-encryption.html).
- I nuovi parametri usano il livello Standard. Per esigere una chiave propria nelle scritture, indica l'ARN completo della chiave KMS quando colleghi l'area di lavoro, oppure usa `connect --kms-key-id ARN`. La chiave deve appartenere alla regione e all'account selezionati. Se l'ARN manca, la creazione usa per impostazione predefinita `alias/aws/ssm`. Gli aggiornamenti conservano la chiave e il livello esistenti e vengono rifiutati se l'identificatore diverge dall'ARN richiesto. L'opzione non migra i parametri esistenti né limita le letture tramite KMS. Applica la restrizione di lettura con IAM e con la policy della chiave. Il limite di scrittura dell'applicazione è 4096 byte.

L'applicazione non crea utenti, non modifica le policy IAM, non concede accesso tra account e non predispone chiavi KMS. Consulta le [linee guida di accesso a Parameter Store](https://docs.aws.amazon.com/systems-manager/latest/userguide/parameter-store-setting-up.html) prima di abilitare la scrittura.
