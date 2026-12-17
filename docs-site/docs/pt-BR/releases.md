# Versões

O VaultCenter segue versionamento semântico. Os pacotes de cada versão publicada estão na [página de versões do GitHub](https://github.com/DanielMendesSensei/VaultCenter/releases), com o arquivo `SHA256SUMS`. A 0.7.3 e a 0.7.2 saíram em 17/12/2026 e a 0.7.1 em 16/12/2026; as demais versões abaixo saíram em 15/12/2026.

## 0.7.3 {#0-7-3}

Revisão das mensagens do app.

- As mensagens da interface foram revisadas em 20 idiomas. Havia palavras de outro sentido, frases que diziam o contrário do original e trechos escritos na língua padrão vizinha em vez da variedade.
- As páginas desta documentação acompanham os rótulos novos em 16 idiomas.

As traduções ainda não passaram por falantes nativos.

## 0.7.2 {#0-7-2}

Idiomas do app e do MCP App.

- O cartão do MCP App passa a aparecer nos 50 idiomas do app. Ele segue o idioma do cliente de IA e escreve da direita para a esquerda nos idiomas que pedem isso.
- Os rótulos da interface foram corrigidos em 46 idiomas. Havia palavras de outro sentido, vindas de tradução automática, e o mesmo conceito com dois ou três nomes.
- O exemplo do campo Projeto, o comando `aws login`, o arquivo `desktop.phc` e o número da versão deixam de sair traduzidos.

As traduções ainda não passaram por falantes nativos. O cartão vem dentro do `vaultcenter`. Depois de atualizar, reinicie o cliente de IA para o processo MCP carregar a versão nova.

## 0.7.1 {#0-7-1}

Correção do MCP App.

- O cartão de revisão volta a funcionar no Claude e no Codex. Nas versões 0.6.0 e 0.7.0, o cliente bloqueava o script do cartão porque o hash dele na política de segurança (CSP) estava desatualizado.
- O cartão passa a se chamar MCP App e segue o design system do app.
- Um teste novo compara o hash do script com a CSP e com a versão publicada, para o defeito não voltar.

O cartão vem dentro do `vaultcenter`. Depois de atualizar, reinicie o cliente de IA para o processo MCP carregar a versão nova.

## 0.7.0 {#0-7-0}

Rotação e credenciais temporárias.

- Alertas de vencimento e histórico por chave em **Cofre local → Chaves → Rotação e alertas**.
- Geração periódica de segredos internos compatíveis, com política aprovada por chave.
- Rotação opcional de chaves novas de contas de serviço da OpenAI.
- `vaultcenter-session`: sessões AWS STS de 15 a 60 minutos para um programa aprovado no terminal.
- Matriz de [capacidades por provedor](providers.md).

As autorizações de rotação e de sessão exigem confirmação local, fora do MCP. Chaves importadas continuam só com lembretes.

## 0.6.0 {#0-6-0}

Backup automático no S3.

- Serviço opcional para Linux que envia uma cópia criptografada nova a cada mudança no cofre.
- O instalador do serviço passou a vir no RPM, no DEB e no pacote completo.
- Correção: caminhos longos deixaram de estourar as linhas de chaves e projetos.

## 0.5.0 {#0-5-0}

Revisão pelo chat e em lote.

- Cartão MCP App que abre a revisão no app e acompanha estado e prazo do pedido, sem mostrar valores.
- Revisão em lote de até 20 projetos de desenvolvimento com uma única senha e confirmação.
- `vaultcenter-app`: autorização de programas locais no Linux, separada do MCP.

## 0.4.0 {#0-4-0}

Idiomas e projetos por pasta.

- Interface em 50 idiomas, com troca sem rede.
- **Configurações → Sobre o VaultCenter**, com versão, licença e código-fonte.
- Mapa privado de projetos para usar o mesmo cliente MCP em várias pastas, com cadastro aprovado no app.

## 0.3.0 {#0-3-0}

Pedidos da IA.

- Fila **Pedidos da IA**: o agente pede para gerar, salvar, importar ou vincular, e você aprova com senha e confirmação do sistema.
- Pedidos expiram em 15 minutos. Mudar vínculos revoga as autorizações daquele ambiente.

## 0.2.0 {#0-2-0}

Cofre local por padrão. Versão interna, sem pacote publicado.

- Cofre local criptografado com chave no chaveiro do sistema. A AWS passou a ser opcional.
- Backup portátil protegido por frase de recuperação.
- Autorizações antigas de programas reais expiram na migração.

## 0.1.0 {#0-1-0}

Primeira versão: desktop em Rust e Tauri, CLI e servidor MCP para organizar segredos de projetos no AWS Parameter Store.
