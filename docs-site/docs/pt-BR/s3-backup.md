---
title: Backup no S3
---

# Backups portáteis no S3 pelo Linux

O serviço acompanha o cofre local enquanto o usuário está conectado. Depois de uma gravação no SQLite, espera dois segundos, compara o estado com o último envio confirmado e cria uma cópia quando há mudanças. A verificação também roda após o login e aproximadamente a cada cinco minutos. Alterações rápidas podem gerar uma única cópia com várias versões das chaves.

O arquivo continua no formato `VCBACK01`. Use a mesma frase de recuperação da cópia que você escolheu ao ativar a série. Para restaurar, baixe a versão desejada e abra **Recuperar backup** em um cofre vazio. A cópia contém referências, valores e histórico de versões. Os manifestos de projeto e as permissões de execução ficam separados. O serviço não copia o banco SQLite, dados de autenticação ou entradas do chaveiro para a AWS.

## Primeira instalação {#primeira-instalacao}

Esta configuração é opcional. O instalador não cria contas, buckets ou usuários IAM. Ele usa o cofre local padrão em uma sessão gráfica de Linux com systemd de usuário e Secret Service desbloqueado. Se a máquina já tem o serviço, confira seu estado na seção [Operação](#operacao-no-computador-configurado). Não repita a instalação sobre a configuração existente.

1. No VaultCenter, crie uma cópia portátil atual e confira a recuperação em um cofre vazio. Guarde a frase separadamente. Até terminar a configuração, evite editar as chaves.
2. Na conta AWS de destino, prepare um bucket S3 privado de uso geral, com ACLs desativadas, todos os bloqueios de acesso público, SSE-S3 e [versionamento ativo](https://docs.aws.amazon.com/AmazonS3/latest/userguide/manage-versioning-examples.html). Aguarde 15 minutos depois de ativar o versionamento pela primeira vez. Use um nome sem pontos. O objeto `portable/VaultCenter.vcbackup` deve estar livre. Use um bucket diferente para cada cofre.
3. Crie um usuário IAM exclusivo para envio, sem caminho personalizado, login de console, grupos ou outras permissões. Substitua `meu-bucket-de-backup` abaixo pelo nome escolhido e atribua a política ao usuário. Crie uma chave de acesso exclusiva e esteja preparado para digitá-la no terminal. Não use uma credencial administrativa.

```json
{
  "Version": "2012-10-17",
  "Statement": [{
    "Effect": "Allow",
    "Action": "s3:PutObject",
    "Resource": "arn:aws:s3:::meu-bucket-de-backup/portable/VaultCenter.vcbackup",
    "Condition": {
      "Bool": { "aws:SecureTransport": "true" },
      "StringEquals": { "s3:x-amz-server-side-encryption": "AES256" }
    }
  }]
}
```

4. Verifique se tem Python 3.11 ou superior, `/usr/bin/secret-tool`, `/usr/bin/systemctl` e a AWS CLI v2 em `~/.local/bin/aws`. Se já usa o AWS CLI v2 em outro caminho, crie um link para esse executável no local esperado. Use a mesma conta Linux que possui o cofre, sem `sudo`.
5. Com o RPM ou DEB instalado, entre em `/usr/lib/vaultcenter`. Com o pacote completo `.tar.gz`, entre na pasta extraída que contém `bin/` e `scripts/`. Rode o comando abaixo no Bash. Os quatro primeiros campos identificam o destino. Nenhum deles é o ID da chave de acesso.

```bash
read -r -p 'Nome do bucket S3: ' bucket
read -r -p 'Número da conta AWS (12 dígitos): ' account
read -r -p 'Região do bucket: ' region
read -r -p 'Nome do usuário IAM exclusivo: ' uploader
read -r -p 'Caminho absoluto do backup portátil: ' backup
python3 -I -B scripts/install-portable-s3.py \
  --bucket "$bucket" --account "$account" --region "$region" \
  --user "$uploader" --backup "$backup"
```

Confira o destino, digite `ATIVAR` e forneça a senha local e a frase da cópia nos campos ocultos. Em seguida, digite o ID e a chave secreta de acesso IAM nos dois campos ocultos do instalador. Nunca coloque esses valores na linha de comando. O primeiro envio usa a própria cópia conferida. O monitor só é ativado após o S3 confirmar a gravação.

Se o instalador indicar que é possível retomar, repita o comando com os mesmos parâmetros e `--resume` na mesma distribuição. Se o objeto já existir sem recibo local, confira a versão e o arquivo na AWS antes de qualquer nova tentativa. O primeiro envio nunca substitui um objeto existente.

## Autorização e limites {#autorizacao-e-limites}

- A autorização é local e independente do MCP. O comando `vaultcenter-backup enable` pede confirmação no terminal, a senha local e a frase de um backup já testado. Ele autentica o arquivo e compara seu conteúdo com o cofre antes de autorizar.
- A série usa um novo salt Argon2id. O VaultCenter guarda apenas o salt e a chave derivada da série, criptografados pela chave do sistema e vinculados à identidade do cofre e ao destino S3. Cada arquivo usa um nonce aleatório de 192 bits e XChaCha20-Poly1305. A senha e a frase de recuperação ficam fora da configuração.
- A chave derivada permite abrir as cópias automáticas daquela série. Proteja a sessão local e o chaveiro. O processo que gera os arquivos precisa acessar os valores em memória. A integração com o S3 recebe o arquivo criptografado.
- A autorização dura até ser revogada. Fazer um novo backup manual ou mudar a senha local não muda a frase da série automática. Para substituir a frase, revogue o acesso e autorize uma nova série com uma cópia recente do mesmo cofre. As versões antigas continuam exigindo a frase que as originou.
- O remetente usa uma credencial dedicada no Secret Service e um descritor anônimo selado para o AWS CLI. Não usa o perfil administrativo da máquina. A autorização IAM necessária é `s3:PutObject` no objeto `portable/VaultCenter.vcbackup`, com HTTPS e SSE-S3 AES256. Não conceda leitura, listagem ou exclusão ao remetente. A recuperação exige um login separado com permissão de leitura.
- Use um bucket privado, com as ACLs desativadas, versionamento ativo e bloqueio de acesso público. O sistema verifica a conta e o usuário via STS, o proprietário esperado do bucket, a resposta de checksum SHA-256 e o identificador de versão. O arquivo e o recibo locais são atualizados só depois da confirmação do S3. Uma resposta perdida pode causar uma nova versão no reenvio.
- O versionamento preserva gerações anteriores. Uma pessoa com poder administrativo ainda pode removê-las. O serviço não usa Object Lock e não define expiração nem exclusão automática.

## Operação no computador configurado {#operacao-no-computador-configurado}

O comando auxiliar `vaultcenter-backup` é compilado separadamente no Linux. A instalação do serviço é opcional e local. O aplicativo padrão não ativa uma conta AWS nem cria recursos na nuvem.

| Componente | Local |
| --- | --- |
| Comando de autorização | `~/.local/bin/vaultcenter-backup` |
| Gerador e remetente | `~/.local/libexec/vaultcenter-backup` e `~/.local/libexec/vaultcenter-s3.py` |
| Configuração privada | `~/.config/vaultcenter-s3/config.json` |
| Última cópia confirmada | `~/Backups/VaultCenter/Automatico/VaultCenter.vcbackup` |
| Recibo do S3 | `~/.local/state/vaultcenter-s3/latest.json` |
| Unidades do usuário | `~/.config/systemd/user/vaultcenter-s3.{path,timer,service}` |

O recibo registra data UTC, contagens, identificador da versão S3, destino e digest do arquivo criptografado. O marcador `~/.local/state/vaultcenter-s3/pending` indica falha na última tentativa. Com a sessão aberta, o serviço apresenta uma notificação de falha no máximo uma vez por hora. Uma cópia sem alterações não gera tráfego para a AWS.

Para conferir o monitor e as tentativas recentes, use

```sh
systemctl --user is-active vaultcenter-s3.path vaultcenter-s3.timer
journalctl --user -u vaultcenter-s3.service -n 10 --no-pager
```

Para pausar os envios, use

```sh
systemctl --user disable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user stop vaultcenter-s3.service
```

Para retomar enquanto a autorização ainda está válida, use

```sh
systemctl --user enable --now vaultcenter-s3.path vaultcenter-s3.timer
systemctl --user start vaultcenter-s3.service
```

Para cancelar a série, pause os envios e execute `vaultcenter-backup revoke` no terminal local. O comando remove a autorização criptografada. Os backups anteriores permanecem. Na retirada definitiva da máquina, desative também a credencial dedicada no IAM e remova a entrada do Secret Service. Revogar o acesso local não invalida credenciais de rede.

## Teste isolado {#teste-isolado}

O teste usa uma pasta temporária em memória, outro chaveiro e uma simulação da API do S3 sem conexão de rede. Requer Linux, Bubblewrap, Secret Service do GNOME, D-Bus, Python 3 e pexpect.

```sh
cargo build --locked --release -p vaultcenter --bin vaultcenter-backup --bin vaultcenter
bash scripts/test-portable-s3.sh target/release/vaultcenter target/release/vaultcenter-backup
```
