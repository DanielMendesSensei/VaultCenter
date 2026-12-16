# Primeiros passos

Este guia leva do primeiro desbloqueio até um programa recebendo a chave certa. São uns dez minutos. Se preferir ver o app funcionando antes, comece pela [demonstração com dados de exemplo](#experimentar-com-dados-de-exemplo).

## Criar a senha local {#criar-a-senha-local}

Abra o VaultCenter na sua sessão gráfica e crie uma senha de pelo menos 12 caracteres. Ela desbloqueia a janela e protege as operações sensíveis, no app e no terminal. Quem já usava a versão 0.1 entra com a mesma senha.

O idioma segue o do sistema na primeira abertura. Para trocar, use o seletor na própria tela de entrada ou, depois, em **Configurações**.

## Guardar a primeira chave {#guardar-a-primeira-chave}

1. No **Cofre local**, abra **Chaves** e clique em **Nova chave**. Com o cofre vazio, o botão se chama **Criar chave**.
2. Em **Caminho no cofre**, escolha um nome que diga para que a chave serve, por exemplo `/local/shared/model`. Cole o valor em **Valor da chave**.
3. Salve. A chave aparece na lista com a versão `v1`.

Para conferir o valor depois, **Revelar chave** mostra o conteúdo por 15 segundos, e **Copiar chave** tenta apagar a cópia da área de transferência depois de 30 segundos. As duas ações pedem a senha local.

Para trazer um arquivo inteiro, use **Importar arquivo .env**. O app mostra os nomes, aponta duplicatas e deixa você escolher o destino de cada variável. O arquivo original continua no lugar, e a importação recusa substituir um valor diferente já guardado.

!!! warning "O chaveiro precisa estar disponível"
    No Linux, o cofre usa o Secret Service da sessão, como o GNOME Keyring. Se o app avisar que o chaveiro está indisponível, desbloqueie o chaveiro e tente de novo. Veja [Solução de problemas](troubleshooting.md#chaveiro-indisponivel).

## Ligar a chave a um projeto {#ligar-a-chave-a-um-projeto}

1. Em **Projetos**, cadastre a pasta do projeto e o ambiente, normalmente `dev`.
2. Clique em **Vincular** e associe o nome que o programa espera, como `MODEL_KEY`, ao caminho `/local/shared/model`.
3. Repita em outro projeto, se quiser. Cada projeto pode usar um nome diferente para a mesma chave.

| Projeto | Variável recebida | Origem |
| --- | --- | --- |
| Editor | `MODEL_KEY` | `/local/shared/model` |
| Indexador | `API_KEY` | `/local/shared/model` |

## Autorizar e executar {#autorizar-e-executar}

O VaultCenter só entrega valores a um comando que você revisou. Confira o executável, a pasta e os argumentos antes de autorizar. A autorização vale por tempo limitado e cai sozinha quando você muda a pasta ou os vínculos do projeto.

Pelo terminal, o fluxo fica assim:

```sh
vaultcenter -p editor approve --ttl-minutes 30 -- /opt/tools/editor check
vaultcenter -p editor run -- /opt/tools/editor check
```

O programa recebe as variáveis no ambiente. Quando a chave ganhar uma versão nova, ele recebe a versão nova na próxima execução. O comando `vaultcenter -p editor doctor` aponta quem ainda está com a versão antiga. Os detalhes estão em [VaultCenter no terminal](cli.md#autorizar-e-executar).

## Criar o primeiro backup {#criar-o-primeiro-backup}

Abra **Configurações → Criar backup**, confirme a senha e escolha uma frase de recuperação de pelo menos 16 caracteres. Guarde o arquivo `.vcbackup` em outro dispositivo e a frase em outro lugar.

!!! danger "A senha sozinha não recupera nada"
    Os valores dependem da chave guardada no chaveiro do sistema. Se o chaveiro original se perder e não houver um backup recuperável, a senha do VaultCenter não traz os valores de volta. O [guia do cofre local](local-vault.md#criar-uma-copia) explica como testar a recuperação.

## Experimentar com dados de exemplo {#experimentar-com-dados-de-exemplo}

Na primeira tela, escolha **Experimentar com dados de exemplo**. A demonstração usa valores sintéticos, não chama a AWS, não abre arquivos de segredos e não inicia programas.

1. Selecione **OpenAI**. Os dois projetos usam a mesma chave com nomes diferentes.
2. Clique em **Simular troca**. A versão da chave avança e os dois projetos ficam marcados como desatualizados.
3. Clique em **Reiniciar** em apenas um projeto. Compare as versões e abra **Histórico** para simular uma restauração.

A demonstração guarda o estado entre sessões. O mesmo cenário existe no terminal:

```sh
vaultcenter demo
vaultcenter -w demo -p transcritor -e dev doctor
vaultcenter -w demo -p transcritor -e dev run -- simular
```

## Próximos passos {#proximos-passos}

- Entenda o vocabulário do app em [Conceitos](concepts.md).
- Conecte uma conta da AWS para dividir chaves com a equipe em [AWS Parameter Store](aws.md).
- Deixe um agente de IA pedir chaves sem ver os valores em [Agentes e MCP](agents.md).
- Configure lembretes de vencimento em [Rotação e alertas](rotation.md).
