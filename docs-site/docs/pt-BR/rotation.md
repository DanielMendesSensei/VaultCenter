---
title: Rotação e alertas
---

# Rotação e alertas no cofre local

A atualização mantém as chaves existentes. **Nenhuma troca automática vem ativada.** O VaultCenter mostra a idade das chaves locais e permite escolher uma política para cada referência. Uma conexão ao Parameter Store, por si só, não concede autorização para emitir ou revogar credenciais.

## Acompanhar vencimentos {#acompanhar-vencimentos}

1. Abra **Cofre local → Chaves → Rotação e alertas** na chave desejada. Confira o caminho, a versão e os aplicativos vinculados.
2. Ative o agendamento e use o lembrete para credenciais emitidas por serviços externos. Defina um intervalo de 1 a 365 dias e uma antecedência menor que o intervalo. Você também pode informar o vencimento da versão atual no provedor.
3. Confira a revisão, digite a senha local e aprove a confirmação nativa. O histórico da política exibe os 50 eventos mais recentes com data, resultado e versões. O histórico de valores fica separado.

O próximo aviso considera o primeiro prazo a chegar entre a idade da versão local e a data informada. O cálculo de idade parte da gravação local, que pode ter ocorrido depois da emissão. O vencimento informado vale até o fim do dia no fuso local e deixa de valer quando a versão muda. Não espere o último dia para trocar uma credencial que possa expirar mais cedo. A tela também sinaliza referências sem política a partir de 83 dias, com revisão aos 90 dias. É um aviso de idade, sem exclusão ou alteração de valores.

## Gerar um segredo de uso interno {#gerar-um-segredo-de-uso-interno}

Use **Gerar novo segredo interno** apenas se todos os lados da integração leem a mesma referência e você consegue reiniciá-los de forma coordenada. O último componente do caminho precisa ser `internal_service_token`, `internal_token`, `internal_shared_secret`, `local_service_token` ou `landing_bff_service_token`. O nome é apenas um filtro inicial. Verifique a finalidade e o formato exigido pelo programa.

A opção gera 32 bytes aleatórios representados por 64 caracteres hexadecimais. O cofre autentica a versão atual, grava a candidata, lê e confere o valor dentro da mesma transação. Um erro cancela a gravação. A revisão inclui os projetos, ambientes e variáveis vinculados. Mudanças na versão ou nos vínculos exigem nova revisão. Para antecipar a troca, use **Rotacionar agora** em uma política de geração já aprovada.

**Reinicie os consumidores.** Processos existentes conservam o ambiente antigo. A conferência local protege a gravação, mas não testa serviços externos. Evite automatizar uma integração que não tolere uma transição entre versões. Para JWT, criptografia de dados, webhooks, bancos e senhas de terceiros, use lembretes e o procedimento do emissor.

## OpenAI com conta de serviço {#openai-com-conta-de-servico}

Esta integração é opcional e exige uma conta de serviço dedicada em um projeto da OpenAI. Prefira [federação de identidade](https://developers.openai.com/api/docs/guides/workload-identity-federation) quando seu ambiente puder dispensar uma credencial administrativa permanente. O VaultCenter 0.7.0 usa a [Admin API](https://developers.openai.com/api/docs/guides/api-keys) para criar uma referência nova. Não adota chaves pessoais ou já existentes. Verifique as permissões da organização e os limites de validade antes de ativar.

O exemplo usa identificadores fictícios e concede apenas a leitura de modelos. Para uma aplicação real, revise os escopos necessários e repita `--scope` para cada permissão adicional. O papel da conta e a chave precisam permitir `api.model.read`. Nunca coloque a credencial administrativa em argumentos, arquivos de projeto ou no chat.

```sh
vaultcenter-rotate enable-openai --alias exemplo \
  --project proj_exemplo --service-account svc_acct_exemplo \
  --scope api.model.read --interval-days 30 --lifetime-days 45 --warning-days 7
```

1. Confira o plano no terminal local. A aprovação com `ATIVAR` e a senha do cofre autoriza a primeira emissão imediatamente e as próximas trocas. Insira a chave administrativa apenas no campo oculto. Ela fica criptografada nesta instalação e fora dos vínculos, do MCP e do backup portátil.
2. O cliente exige confirmação da validade, verifica o projeto, o titular e o estado e testa a autenticação listando modelos. Essa consulta não executa inferência. O provedor pode omitir os escopos na resposta. Revise também as permissões no painel antes de alterar uma política de acesso.
3. Vincule `/local/managed/openai/exemplo` no app. Teste um comando autorizado em cada projeto e ambiente que realmente exercite a integração. No iniciador local, use uma verificação que receba todos os vínculos. O primeiro ciclo aguarda pelo menos um vínculo e registros de sucesso com a versão atual.
4. No prazo, o VaultCenter emite, valida e grava outra versão. A anterior fica pendente. Reinicie os demais processos antes de concluir as verificações. **Um comando com saída zero por projeto e ambiente não comprova que todos os processos migraram.** Uma nova conferência de autenticação e dos vínculos precede a revogação exclusiva da chave anterior gerada pelo VaultCenter.
5. O vencimento no provedor continua valendo se o computador ficar desligado, a rede falhar, o chaveiro estiver bloqueado ou um consumidor ficar pendente. Escolha validade superior ao intervalo, com folga suficiente para testes. Não haverá outra emissão enquanto a troca anterior estiver pendente.

### Interromper ou reconciliar uma falha {#interromper-ou-reconciliar-uma-falha}

Se o provedor não confirmar uma emissão ou exclusão, a automação interrompe as novas tentativas dessa operação. Confira no painel a conta de serviço e o nome `VaultCenter-<alias>-v<N>`. Uma resposta incompleta pode significar que uma chave foi criada. Identifique qual versão está em uso antes de retirar credenciais. Nunca repita uma emissão às cegas.

```sh
vaultcenter-rotate disable-openai --alias exemplo
```

A desativação exige confirmação e senha. Ela remove a autorização administrativa local e preserva as chaves já emitidas. Para reiniciar depois da desativação, revise o provedor, use outro alias e migre os vínculos. Após recuperar um backup em outra instalação, o histórico criptografado permanece disponível sem importar as políticas ou autorizações da máquina anterior.

## Quando o agendador roda {#quando-o-agendador-roda}

Com o desktop aberto, o agendador consulta as políticas ao iniciar e depois a cada 15 minutos. A janela pode estar bloqueada. O chaveiro da sessão precisa estar disponível. Fechar o aplicativo interrompe esse agendador. No Linux, o timer opcional do usuário verifica a cada hora, inclusive com o desktop fechado. Nenhum timer é instalado ou ligado pela atualização.

O comando `vaultcenter-rotate tick --notify` processa as ações autorizadas que já venceram. **Ele pode efetuar trocas reais.** A saída contém somente contagens. As notificações opcionais usam `/usr/bin/notify-send`. As duas formas de execução usam a mesma trava para evitar ciclos simultâneos.

Para instalar o timer opcional com os arquivos do pacote RPM ou DEB, confira o conteúdo das unidades antes de habilitá-las. No pacote portátil, substitua a primeira linha pela pasta extraída. Se já houver um executável com o mesmo nome em `~/.local/bin`, verifique a origem antes de substituí-lo.

```sh
base=/usr/lib/vaultcenter
mkdir -p "$HOME/.local/bin" "$HOME/.config/systemd/user"
install -m 700 "$base/bin/vaultcenter-rotate" "$HOME/.local/bin/"
install -m 600 "$base"/scripts/systemd/vaultcenter-rotate.{service,timer} "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now vaultcenter-rotate.timer
systemctl --user list-timers vaultcenter-rotate.timer
```

Para parar o timer, execute `systemctl --user disable --now vaultcenter-rotate.timer`. Desative também a política de cada chave para interromper a execução pelo desktop. O timer distribuído pressupõe a pasta de dados padrão no Linux.

Veja também [sessões AWS temporárias](temporary-sessions.md), [capacidades por provedor](providers.md) e [limites de segurança](security.md).
