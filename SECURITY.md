# Segurança do VaultCenter

Esta é uma primeira versão pública. Ainda não passou por auditoria de segurança independente. Teste em um prefixo de desenvolvimento com uma identidade IAM de privilégio mínimo antes de usar dados sensíveis.

## Limites de confiança

- Use seu próprio usuário do sistema, bloqueio de tela, criptografia de disco e uma sessão temporária da AWS. Evite a conta raiz. O app confia no sistema operacional, nos binários instalados, nos perfis AWS e na integridade da pasta dos projetos.
- A interface usa uma senha local de pelo menos 12 caracteres. O arquivo local contém um verificador Argon2id com salt aleatório. A janela bloqueia após cinco minutos sem atividade e limita tentativas incorretas. O verificador não criptografa o catálogo, não substitui o IAM e não restringe a CLI ou o MCP.
- O catálogo contém metadados potencialmente sensíveis, inclusive os argumentos exatos das tarefas. Nunca coloque tokens, senhas ou valores de ambiente nos nomes, caminhos ou argumentos. Proteja também cópias de segurança e manifestos.
- O servidor MCP só pode executar uma tarefa fixa previamente aprovada. Se o agente possuir acesso independente ao terminal, ao perfil AWS ou aos arquivos do usuário, esses acessos continuam disponíveis fora do MCP.
- Uma aprovação identifica caminho, argumentos, projeto e ambiente. Ela não atesta o conteúdo futuro dos scripts, binários ou dependências. Revise mudanças no código e revogue aprovações quando necessário. Uma tarefa autorizada recebe segredos no ambiente e pode encaminhá-los aos filhos, arquivos ou rede.
- A demonstração fica disponível antes do desbloqueio. Não use nomes ou outros dados privados nela.

## Operações com valores reais

- O aplicativo vincula cada cofre a um perfil, conta esperada, região e prefixo. O STS e o SSM recebem a mesma credencial temporária resolvida pelo SDK em cada operação. As permissões IAM são a barreira efetiva. Consulte [AWS e IAM](docs/aws.md).
- A listagem usa metadados. A leitura de valores acontece nas operações que os exigem, incluindo comparação, execução, exportação, restauração, verificação de escrita e conferência de conflitos na importação. Os valores passam pela memória dos componentes envolvidos. Não há garantia de limpeza de cópias feitas por bibliotecas, sistema operacional ou WebView.
- Revelar e copiar pedem novamente a senha da janela. A revelação dura até 15 segundos e é ocultada ao perder o foco. O app tenta limpar uma cópia após 30 segundos ou ao bloquear e sair, se o conteúdo continuar igual. Outros gerenciadores podem guardar o histórico.
- A exportação cria um arquivo novo em texto simples na pasta do projeto, com permissões `0600` em Unix. Mantenha-o fora do Git e de sincronizadores. A importação não apaga o arquivo original. Confira o formato de aspas e escapes do leitor de destino. Nunca execute um arquivo de variáveis como script.
- A criação usa `Overwrite=false`. Para trocar uma chave, o app consulta a versão antes de escrever, preserva o identificador de KMS e verifica a versão gravada por releitura. O SSM não oferece uma operação atômica de comparação e troca. Evite edições simultâneas. Após falha, consulte o histórico antes de tentar novamente. Importações de várias chaves podem ser concluídas em parte.
- Restaurar cria outra versão do parâmetro. A validade da credencial depende de quem a emitiu. Se houver suspeita de exposição, revogue-a na origem, emita uma substituta e reinicie os consumidores. O aviso de 90 dias é apenas um lembrete.
- A atividade é local e pode ser alterada pelo usuário do sistema. Use os controles de auditoria da conta AWS para investigação independente.

## Comunicar problemas

Use o [canal privado de segurança do GitHub](https://github.com/DanielMendesSensei/VaultCenter/security/advisories/new) para descrever a versão, o impacto e uma reprodução com dados fictícios. Não publique chaves, identificadores de conta reais, arquivos de configuração, bancos locais, logs completos ou capturas de perfis pessoais em issues.
