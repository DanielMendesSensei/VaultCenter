---
title: Segurança
---

# Segurança do VaultCenter

O VaultCenter não tem certificação de segurança independente. Teste a recuperação com dados fictícios antes de confiar no cofre. Para a AWS opcional, use uma identidade de desenvolvimento de privilégio mínimo e separe contas, ambientes e equipes.

## Limites de confiança {#limites-de-confianca}

- Use seu próprio usuário do sistema, bloqueio de tela, criptografia de disco e uma sessão temporária da AWS. Evite a conta raiz. O app confia no sistema operacional, nos binários instalados, nos perfis AWS e na integridade da pasta dos projetos.
- A interface e o terminal usam o mesmo verificador Argon2id com salt aleatório e senha de pelo menos 12 caracteres. A janela bloqueia após cinco minutos sem atividade e limita tentativas incorretas. A CLI exige autenticação interativa para gravações, aprovações, comparações e exportações. Metadados, pedidos de acesso e execuções já autorizadas continuam disponíveis. O bloqueio da janela não revoga essas permissões.
- No [cofre local](local-vault.md), o sistema guarda a chave de criptografia. Outra aplicação com as mesmas permissões do usuário pode ter acesso ao chaveiro, aos arquivos ou à sessão AWS. Para agentes sem confiança, separe usuários e credenciais e restrinja o acesso ao sistema de arquivos. O protocolo MCP e o ambiente reduzido do processo não são uma sandbox.
- O catálogo contém metadados potencialmente sensíveis, inclusive os argumentos exatos das tarefas. Nunca coloque tokens, senhas ou valores de ambiente nos nomes, caminhos ou argumentos. Proteja também cópias de segurança e manifestos.
- O servidor MCP só pode executar uma tarefa fixa previamente aprovada. Se o agente possuir acesso independente ao terminal, ao perfil AWS ou aos arquivos do usuário, esses acessos continuam disponíveis fora do MCP.
- No Linux, o [iniciador opcional de programas locais](local-apps.md) possui aprovações próprias, de 24 horas por padrão ou até a revogação por escolha explícita do dono. Elas não habilitam ferramentas MCP. Um processo da mesma conta pode invocar um perfil aprovado. Adaptadores que recebem argumentos precisam validá-los antes de iniciar o aplicativo. Os arquivos fixados são verificados por caminho e hash antes da execução, sem garantia de imutabilidade entre a conferência e a abertura pelo interpretador.
- Cada autorização identifica o cofre, a revisão do projeto, o ambiente, os vínculos, a pasta, o programa, seu SHA-256 e os argumentos. O núcleo descarta confirmações alteradas, repetidas ou com mais de cinco minutos. As permissões duram de 1 a 1440 minutos, com 60 como padrão. Mudar uma chave mantém o vínculo e permite que a tarefa leia a nova versão na próxima execução. Mudar a pasta ou os vínculos invalida a aprovação.
- A verificação do executável não cobre tudo o que ele carrega. Revise scripts, código do projeto, bibliotecas e dependências. O programa e seus filhos podem transmitir os valores. Revogar uma tarefa bloqueia novas execuções, sem retirar valores já entregues. No Linux, binários ELF são iniciados pelo descritor conferido. Scripts ainda dependem da integridade do caminho.
- A demonstração fica disponível antes do desbloqueio. Não use nomes ou outros dados privados nela.

## Rotação e sessões temporárias {#rotacao-e-sessoes-temporarias}

A [rotação](rotation.md) continua com a janela bloqueada quando há autorização e acesso ao chaveiro. O cofre autentica a política, a versão e, para segredos internos, o conjunto de vínculos aprovado. Um nome elegível não comprova que o aplicativo aceita uma troca. Planeje reiniciar todos os consumidores. A idade local é calculada desde a última gravação no cofre, que pode ser posterior à emissão original.

A integração opcional com a OpenAI guarda uma credencial administrativa criptografada fora das versões dos projetos e do backup portátil. Ela pode conceder acesso amplo à organização. Use o menor privilégio disponível e prefira identidades temporárias quando possível. As versões emitidas para o aplicativo entram no backup. Os registros de sucesso são locais e indicam a saída de um comando por projeto e ambiente. Não comprovam o uso correto de cada permissão ou a migração de processos independentes. Falhas com resultado remoto incerto exigem reconciliação no provedor.

A [sessão AWS temporária](temporary-sessions.md) herda permissões da identidade no IAM. O prefixo do Parameter Store não restringe a sessão entregue ao programa. O processo e seus descendentes podem copiar credenciais até o vencimento. Use uma função específica para a tarefa e revise o executável, o código carregado e os argumentos.

## Backup automático opcional {#backup-automatico-opcional}

Ao ativar a [série de backups no S3](s3-backup.md), você autoriza um processo local a ler e criptografar o conteúdo de todo o cofre, inclusive versões anteriores, enquanto o chaveiro estiver disponível. A autorização é independente do MCP e fica ativa até a revogação. Um programa com acesso ao chaveiro e aos arquivos do usuário pode obter a chave derivada da série.

O envio usa uma credencial IAM dedicada, guardada no Secret Service. Conceda apenas a gravação no objeto de destino e mantenha o bucket privado e versionado. Cada envio confere a conta e o principal no STS, o proprietário do bucket, o checksum do arquivo e a versão devolvida pelo S3. Quem obtiver a credencial de envio poderá gravar novas versões e gerar custos. Verifique os backups periodicamente e desative a credencial no IAM ao aposentar a instalação.

## Pedidos da IA {#pedidos-da-ia}

O [MCP](agents.md) aceita pedidos de geração, cadastro, importação e vínculo para o projeto e o ambiente configurados. Nenhuma ferramenta aceita um valor secreto ou um arquivo como entrada. O cliente pode sugerir uma referência dentro do cofre. Trate os pedidos como propostas de origem não verificada. Confira cada destino na janela nativa, mesmo quando reconhecer o nome da variável.

- A fila guarda metadados em SQLite, incluindo identificador, pasta, revisão, prazo, operação e referência sugerida. A consulta pelo MCP exige o identificador e o mesmo cofre, projeto e ambiente. O recibo de aprovação inclui somente os vínculos selecionados. As entradas deixam de estar disponíveis após 24 horas e são limpas no próximo acesso à fila. A atividade tem retenção separada.
- A prévia individual de importação e a aprovação exigem desbloqueio, senha e confirmação nativa. O núcleo confere a identidade da pasta e a revisão antes da gravação. Recusar ou cancelar a confirmação não cria chaves. Ao cancelar, o pedido continua pendente até a recusa, aprovação ou expiração.
- Uma importação exige um arquivo dentro do projeto. O aplicativo confere em memória se o arquivo mudou desde a prévia. Ao autorizar a prévia individual local, você permite a comparação com até 60 chaves. A prévia na AWS só compara valores do arquivo. Na importação, o app confere conflitos nos caminhos selecionados e verifica os novos valores após a gravação.
- O cartão MCP Apps recebe o identificador do pedido, o estado, o vencimento e, depois da aprovação, a contagem. O servidor valida a sessão e o destino antes de sinalizar a janela. O sinal local contém apenas um UUID, expira em um minuto e nunca desbloqueia o aplicativo. A janela confere a fila de novo. Trate qualquer solicitação inesperada como não confiável.
- No lote, a janela desbloqueada pode ler arquivos de projetos incluídos na revisão para mostrar nomes e destinos. O núcleo calcula as sugestões localmente, sem comparar os valores com o cofre. A confirmação exige a senha e o diálogo do sistema para a seleção inteira. Aceita até 20 projetos locais distintos no ambiente `dev`. Revise todas as linhas, inclusive as de outros pedidos pendentes. A classificação por nome pode errar e não substitui a revisão humana.
- Os identificadores das prévias de lote são temporários e de uso único. A seleção só pode conter destinos oferecidos na prévia. O núcleo verifica novamente os pedidos, arquivos e versões antes de escrever. Uma falha durante a gravação pode deixar projetos anteriores aprovados. As operações restantes param. Confira o resultado por projeto e as chaves já criadas antes de tentar novamente.
- O pedido não substitui chaves nem redireciona vínculos. Para evitar acesso indireto, o VaultCenter impede criar por esse fluxo um caminho ausente já referenciado por projetos do catálogo. Ele não conhece consumidores externos ao catálogo. Um vínculo autorizado poderá fornecer a chave ao projeto na próxima execução autorizada.
- O pedido expira em 15 minutos se estiver pendente. Uma operação que já começou pode terminar depois do prazo. Após uma interrupção, o aplicativo não repete gravações por conta própria. Confira o cofre e os vínculos antes de fazer outro pedido.

## Operações com valores reais {#operacoes-com-valores-reais}

- O cofre local não faz chamadas à AWS. Cada espaço AWS fica vinculado a perfil, conta esperada, região e prefixo. O STS e o SSM recebem a mesma credencial resolvida pelo SDK em cada operação. As permissões IAM são a barreira efetiva. Consulte [AWS e IAM](aws.md).
- A listagem usa metadados. A leitura de valores acontece nas operações que os exigem, incluindo comparação, execução, exportação, restauração, verificação de escrita e conferência de conflitos na importação. Os valores passam pela memória dos componentes envolvidos. Não há garantia de limpeza de cópias feitas por bibliotecas, sistema operacional ou WebView.
- Revelar e copiar pedem novamente a senha da janela. A revelação dura até 15 segundos e é ocultada ao perder o foco. O app tenta limpar uma cópia após 30 segundos ou ao bloquear e sair, se o conteúdo continuar igual. Outros gerenciadores podem guardar o histórico.
- A exportação cria um arquivo novo em texto simples na pasta do projeto, com permissões `0600` em Unix. Mantenha-o fora do Git e de sincronizadores. A importação não apaga o arquivo original. Confira o formato de aspas e escapes do leitor de destino. Nunca execute um arquivo de variáveis como script.
- A importação local grava o lote de valores em uma transação. O cadastro dos vínculos é uma etapa separada. Se essa etapa falhar, confira as chaves já gravadas e refaça a prévia.
- No SSM, a criação usa `Overwrite=false`. Para trocar uma chave, o app consulta a versão antes de escrever, preserva o identificador de KMS e verifica a versão gravada por releitura. O SSM não oferece uma operação atômica de comparação e troca. Evite edições simultâneas. Após falha, consulte o histórico antes de tentar novamente. Importações de várias chaves podem ser concluídas em parte.
- Restaurar cria outra versão do parâmetro. A validade da credencial depende de quem a emitiu. Se houver suspeita de exposição, revogue-a na origem, emita uma substituta e reinicie os consumidores. O aviso de 90 dias é apenas um lembrete.
- A atividade guarda os últimos 200 eventos por cofre e pode ser alterada pelo usuário do sistema. Use os controles de auditoria da conta AWS para investigação independente.

## Distribuição {#distribuicao}

Na verificação local da versão 0.7.0 em 15/12/2026, o `cargo audit` registrou três alertas de manutenção no `Cargo.lock` para `zbus_names`, `zvariant` e `zvariant_derive`. A árvore de dependências do build Linux x86-64 usa `dbus-secret-service` e exclui essas três bibliotecas. Confira novamente ao mudar de plataforma ou habilitar o backend assíncrono do chaveiro.

Os pacotes oficiais são compilados e testados localmente. A publicação de uma tag ou de um pull request não dispara builds. O arquivo `SHA256SUMS` acompanha a distribuição para Linux. Baixe-o junto dos pacotes e execute `sha256sum --check --ignore-missing SHA256SUMS` na pasta dos downloads. Compare o nome e o resultado de cada arquivo baixado.

Para quem mantém um fork com GitHub Actions disponível, o fluxo opcional `checks.yml` só aceita disparo manual. Ele fixa as ações por commit, consulta npm e RustSec e testa um chaveiro descartável. Uma execução manual na tag da versão também pode produzir uma atestação. A publicação local não recebe essa atestação. Confira a origem descrita nas notas da versão.

Para um pacote distribuído com atestação, confira o arquivo e a tag esperada pelo GitHub CLI. Substitua os campos pelos da versão que baixou.

```sh
gh attestation verify ARQUIVO --repo DanielMendesSensei/VaultCenter --source-ref refs/tags/vVERSAO --signer-workflow DanielMendesSensei/VaultCenter/.github/workflows/checks.yml
```

Compare o commit atestado com a revisão que pretende instalar. Um checksum isolado confirma a integridade da cópia, sem identificar quem a produziu.

## Comunicar problemas {#comunicar-problemas}

Use o [canal privado de segurança do GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) para descrever a versão, o impacto e uma reprodução com dados fictícios. Não publique chaves, identificadores de conta reais, arquivos de configuração, bancos locais, logs completos ou capturas de perfis pessoais em issues.
