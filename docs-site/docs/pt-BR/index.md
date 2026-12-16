---
title: Início
hide:
  - toc
---

<div class="vc-hero" markdown>
<div markdown>
<span class="vc-brand">![](../assets/images/logo.png){ .vc-logo } VaultCenter</span>

# Uma chave para vários projetos, sem `.env` espalhado pelo disco

O VaultCenter guarda os segredos de desenvolvimento no seu computador, criptografados pelo chaveiro do sistema, e entrega cada valor só ao programa que você autorizou. Quando precisar dividir com uma equipe, conecte o AWS Parameter Store.

<div class="vc-actions" markdown>
[:lucide-download: Instalar](install.md){ .md-button .md-button--primary }
[:lucide-bot: Instalar com a sua IA](ai-setup.md){ .md-button }
[:lucide-circle-play: Primeiros passos](quickstart.md){ .md-button }
</div>
</div>

<figure markdown>
![Tela de chaves do VaultCenter: a chave OpenAI está na versão 2 e alimenta dois projetos, um atualizado e outro ainda na versão 1.](../assets/images/vaultcenter.png)
</figure>
</div>

<span class="vc-status">Versão 0.7.1 · Linux x86-64 · licença MIT</span>

## O que dá para fazer {#o-que-da-para-fazer}

<div class="grid cards" markdown>

-   :lucide-key-round:{ .lg } **Cofre local**

    ---

    Crie chaves, importe um `.env` e guarde cada versão com XChaCha20-Poly1305. Funciona offline e não pede conta em lugar nenhum.

    [Cofre local e recuperação](local-vault.md)

-   :lucide-folder:{ .lg } **Projetos e vínculos**

    ---

    Ligue a mesma chave a vários projetos, cada um com o nome de variável que o programa espera, e veja quem ainda usa a versão antiga.

    [Conceitos](concepts.md)

-   :lucide-bot:{ .lg } **Pedidos da IA**

    ---

    O agente pede para gerar, salvar, importar ou vincular uma chave pelo MCP. Você aprova no app, com senha e confirmação do sistema. O valor nunca passa pelo chat.

    [Agentes e MCP](agents.md)

-   :lucide-refresh-cw:{ .lg } **Rotação e alertas**

    ---

    Receba lembretes de vencimento, gere segredos internos novos de tempos em tempos e renove chaves de contas de serviço da OpenAI.

    [Rotação e alertas](rotation.md)

-   :lucide-cloud:{ .lg } **AWS opcional**

    ---

    Conecte um prefixo do Parameter Store por perfil, conta e região, ou entregue a um programa uma sessão AWS que expira em minutos.

    [AWS Parameter Store](aws.md)

-   :lucide-hard-drive:{ .lg } **Backup criptografado**

    ---

    Gere uma cópia protegida por frase de recuperação e, no Linux, mande uma nova cópia para o seu bucket S3 a cada mudança.

    [Backup automático no S3](s3-backup.md)

-   :lucide-terminal:{ .lg } **Terminal**

    ---

    A CLI `vaultcenter` usa o mesmo cofre do app: importa, vincula, confere versões e executa tarefas autorizadas.

    [VaultCenter no terminal](cli.md)

-   :lucide-languages:{ .lg } **50 idiomas**

    ---

    A interface segue o idioma do sistema e funciona sem rede. Esta documentação acompanha os mesmos idiomas.

    [Idiomas](languages.md)

</div>

## Como funciona {#como-funciona}

1. **Você guarda a chave uma vez.** O valor fica criptografado no cofre local. A chave de criptografia fica no chaveiro do sistema, fora do banco.
2. **Cada projeto aponta para ela.** O editor recebe `MODEL_KEY` e o indexador recebe `API_KEY`, ambos lidos de `/local/shared/model`.
3. **Só o programa autorizado recebe o valor.** Você confere o executável, a pasta e os argumentos, autoriza e executa. Na próxima execução o programa já recebe a versão nova da chave.

!!! tip "Sem credenciais para experimentar"
    Na primeira tela do app, escolha **Experimentar com dados de exemplo**. A demonstração usa valores fictícios, não chama a AWS e não inicia programas. O passo a passo está em [Primeiros passos](quickstart.md#experimentar-com-dados-de-exemplo).

## Antes de usar com dados reais {#antes-de-usar-com-dados-reais}

O desktop foi testado no Fedora 44 x86-64. Windows e macOS ainda não foram validados. Um programa autorizado pode ler e transmitir as variáveis que recebe, então autorize só o que você revisou. Leia o [modelo de segurança](security.md) antes de colocar segredos de produção no cofre.
