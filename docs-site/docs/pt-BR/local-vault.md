---
title: Cofre local
---

# Cofre local e recuperação

Para ligar programas de desenvolvimento no Linux, veja [autorizações locais de aplicativos](local-apps.md).

## Primeira abertura {#primeira-abertura}

Abra o VaultCenter na sua sessão gráfica. A senha local, de no mínimo 12 caracteres, controla o desbloqueio e as operações protegidas. O sistema operacional guarda uma chave de criptografia aleatória para cada instalação. O aplicativo não exige cadastro, servidor ou perfil AWS. O primeiro acesso ao cofre pode pedir que você desbloqueie o chaveiro da sessão.

| Sistema | Serviço do chaveiro | Validação |
| --- | --- | --- |
| Linux | Secret Service pela sessão D-Bus, como GNOME Keyring | Testado no Fedora |
| macOS | Keychain | Integração configurada, teste nativo pendente |
| Windows | Gerenciador de Credenciais | Integração configurada, teste nativo pendente |

Se o chaveiro estiver indisponível, confira o login na sessão gráfica, desbloqueie o chaveiro e tente novamente. O aplicativo recusa salvar valores sem proteção. Se a entrada original do chaveiro tiver sumido, preserve a pasta antiga e use um backup em outra instalação. Apagar o catálogo ou reinstalar o aplicativo não recupera a chave.

## Criar uma cópia {#criar-uma-copia}

1. Selecione **Cofre local** e abra **Configurações → Criar backup**.
2. Confirme a senha local. Escolha uma frase de recuperação longa, exclusiva, de no mínimo 16 caracteres, e confirme-a.
3. Escolha um arquivo novo com extensão `.vcbackup`. Guarde a cópia em outro dispositivo e a frase separadamente. Atualize a cópia após trocar chaves.
4. Para testar, recupere a cópia em um cofre vazio. Confira a quantidade de chaves e as versões pelo histórico.

O arquivo contém caminhos, valores, números de versão e datas de todas as versões locais. Ficam fora do backup os perfis AWS, os parâmetros do SSM, a chave do sistema, o verificador da senha, eventos, pastas, projetos, vínculos e comandos autorizados. Use o [manifesto de referências](cli.md#transportar-apenas-referencias) se também precisar transportar vínculos. Revise cada projeto antes de voltar a autorizar comandos.

## Recuperar em outro computador {#recuperar-em-outro-computador}

Configure a senha da nova instalação. Na tela do cofre local vazio, escolha **Recuperar backup**. Digite a senha desta instalação e a frase que protegeu a cópia. Selecione o arquivo e confirme. A restauração confere a autenticidade do arquivo, criptografa de novo todas as versões com a chave do destino e grava o conjunto em uma transação. Frase incorreta, arquivo danificado ou cofre com chaves interrompem a operação.

Se o computador original perdeu o acesso ao chaveiro, preserve os arquivos antigos. É possível abrir outra instalação sem sobrescrevê-los. No Linux, escolha um diretório novo e use sempre o mesmo caminho absoluto ao voltar a essa instalação.

```sh
install -d -m 700 "$HOME/.local/share/vaultcenter-recovery"
VAULTCENTER_HOME="$HOME/.local/share/vaultcenter-recovery" vaultcenter-desktop
```

A senha do VaultCenter, o arquivo do banco ou uma cópia sem a frase não bastam para recuperar os valores. Não publique o backup mesmo criptografado.

## Cópias automáticas no Linux {#copias-automaticas-no-linux}

O [serviço opcional para S3](s3-backup.md) gera cópias recuperáveis pela mesma frase da série. A ativação exige uma cópia recente, a senha local e uma autorização independente no terminal. O serviço precisa ser instalado e configurado separadamente.

## Atualizar da versão 0.1 {#atualizar-da-versao-0-1}

O app conserva os cadastros de contas, os projetos, as referências e a senha. O cofre local começa vazio. Se `local` já era o nome de uma conta AWS, o aplicativo escolhe o próximo nome livre, como `local-2`. Na CLI, omitir `-w` sempre escolhe o cofre do dispositivo. Os caminhos locais começam com `/local/`.

A primeira abertura do catálogo remove aprovações antigas de comandos reais e limita o histórico aos últimos 200 eventos por cofre. O banco sintético da demonstração pode ter suas permissões reduzidas de 0644 para 0600. Para um catálogo real restaurado no Linux, o app exige uma pasta particular do usuário, normalmente 0700, e arquivos privados, normalmente 0600. Confira o proprietário e a origem de um backup antes de corrigir permissões. Não são aceitos links para esses arquivos.

## Formato da versão 1 {#formato-da-versao-1}

Os valores no SQLite usam XChaCha20-Poly1305 com chave de 256 bits e nonce aleatório de 192 bits por gravação. A autenticação associa cada valor à identidade da instalação, ao caminho, à versão e à data. Nomes, versões e datas ficam visíveis no banco local. A verificação protege os registros lidos, sem impedir que alguém com controle do disco apague um arquivo ou recoloque uma versão anterior de todo o banco.

O backup de até 64 MiB começa com `VCBACK01`, salt de 16 bytes e nonce de 24 bytes. O salt é sorteado a cada backup manual e uma vez por série automática. Cada arquivo recebe um nonce aleatório novo. O perfil Argon2id v19 usa 64 MiB, três iterações, uma via e saída de 32 bytes. O conteúdo inteiro é autenticado por XChaCha20-Poly1305. A aplicação abre o arquivo em memória e não grava um arquivo temporário de texto simples.
