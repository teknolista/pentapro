# Conduzir uma change com PentaPRO

A sessão principal do ambiente de codificação atua como agente de exploração e orquestração. O desenvolvedor descreve o resultado desejado uma vez; a fábrica faz descoberta focada, pergunta apenas decisões materiais antes de começar e então conduz uma sprint autônoma até entregar o resultado pronto para avaliação humana. O processo usa especificações em Markdown e as ferramentas normais do projeto, sem um utilitário de SDD ou schemas configuráveis.

O fluxo de sprint se aplica quando o desenvolvedor aciona `software-factory` ou solicita explicitamente uma sprint autônoma PentaPRO. Ajustes locais pequenos, atualizações claras já decididas, pedidos apenas de exploração ou especificação e trabalhos delimitados de um único agente mantêm o caminho proporcional. O `setup-pentapro` continua sendo preparação inicial separada e nunca é uma etapa interna da sprint.

## 1. Preparar o projeto

Instale a coleção e execute `setup-pentapro` no repositório de destino. Confira a preservação das instruções, logs, configurações e agentes personalizados. O setup prepara `pentapro/changes/archive/` e a orientação da fábrica; não inventa uma change ativa nem aceita uma especificação inicial.

Os seis especialistas possuem definições para Codex, Claude Code, Cursor, GitHub Copilot, OpenCode e Antigravity. O ambiente precisa descobrir os perfis e oferecer as ferramentas necessárias. Preserve modelo/esforço configurados e personalizações. Cursor usa nomes como `factory-shipper`; OpenCode usa o identificador do arquivo. Confira o mapeamento do host e não confunda um arquivo instalado com execução comprovada.

## 2. Descrever o trabalho

Exemplo de uma única solicitação:

> Use software-factory para desenvolver um catálogo de serviços com busca e favoritos. Explore os requisitos comigo e conduza a implementação e a verificação.

Para um projeto existente:

> Use software-factory para permitir exportação dos favoritos, preservando o comportamento e os dados existentes.

Pedidos de exploração ou especificação apenas respeitam esse limite. O agente não deve presumir implementação, gastos ou efeitos externos a partir de uma pergunta sobre uma ideia.

### Pedido amplo com várias changes

Se a descoberta identificar duas ou mais features, modificações ou correções separáveis — cada uma com resultado coerente, aceitação observável e contrato/revisão próprios —, o orquestrador anuncia antes de abrir a primeira change: identidades únicas de duas ou três palavras conferidas contra changes ativas e arquivadas, resultado/escopo de cada uma, ordem por dependência e justificativa, e que a fábrica criará e processará a sequência. Uma feature ou incremento coeso permanece uma única change, mesmo atravessando camadas ou muitas tarefas; não se divide por camada ou quantidade de tarefas nem se juntam resultados não relacionados. Pergunte ao desenvolvedor apenas quando a decomposição ou a ordem forem materialmente ambíguas.

A fábrica mantém uma única change ativa por vez e cria cada diretório somente quando a sua sprint começa. O plano anunciado (identidades, resultados, ordem, posição atual e itens restantes) fica no `process.md` da change ativa; a solicitação original, a posição no plano e os vínculos de predecessora/sucessora ficam no `change.md`, e a próxima ação no registro de execução existente. Não há backlog, schema novo, sexta dimensão nem armazenamento paralelo. Depois do fechamento e arquivamento de uma change, a próxima planejada começa imediatamente na mesma solicitação/sessão, sem novo pedido do desenvolvedor, e percorre todo o ciclo normal. A aceitação explícita do resultado continua sendo por change; só uma autorização explícita registrada que cubra toda a sequência até o fechamento/entrega dispensa decisões por change — um pedido amplo, o anúncio do plano, silêncio ou tempo decorrido não bastam. Perguntas consequentes e bloqueios normais continuam interrompendo apenas o trabalho dependente. Não se pula, reordena nem abandona silenciosamente uma change planejada, e um nome que colida depois recebe nova identidade registrada na change ativa/sucessora sem reescrever a arquivada. Um pedido de uma única change e os caminhos mais estreitos permanecem inalterados.

## 3. Especificar a change

O agente escolhe uma identidade única de duas ou três palavras minúsculas separadas por hífens e abre `pentapro/changes/<nome>/`. Confere changes ativas e arquivadas para evitar colisões. A change contém seis arquivos:

| Arquivo | Responsabilidade |
| --- | --- |
| change.md | Identidade, problema, escopo, baseline, impactos, estado, aprovação e índice |
| product.md | Requisitos e cenários observáveis, IDs estáveis e comportamento antes/depois |
| project.md | Arquitetura, contratos, decisões, alternativas e riscos |
| production.md | Instalação, operação, compatibilidade, migração e recuperação |
| proof.md | Critérios, verificações planejadas/executadas, evidências e versão testada |
| process.md | Autoridade, tarefas, responsáveis, dependências e retomada |

Uma dimensão não afetada informa isso e aponta para a baseline. Não se inventam requisitos para preencher o modelo. No primeiro projeto, a especificação ainda não existe como baseline aceita: ela é elaborada na change. Nos projetos existentes, os cinco pilares principais continuam representando a baseline consolidada enquanto a mudança é implementada.

## 4. Implementar e revisar

Suas perguntas de descoberta buscam apenas lacunas materiais de resultado, usuários/consumidores afetados, escopo/não escopo, restrições/dependências/riscos, autoridade e o que pode ser decidido autonomamente, critérios observáveis e verificação; escolhas técnicas rotineiras ficam delegadas à execução e decisões não triviais são registradas. Depois que a descoberta estiver suficiente e a implementação autorizada, a sprint não deve pausar para aprovação por tarefa, fatia ou agente: o orquestrador registra decisões não triviais, replaneja internamente dentro do objetivo aprovado e só interrompe por instrução explícita do desenvolvedor, gate obrigatório do projeto ou impedimento crítico nomeado.

O agente principal aciona a revisão da especificação antes da implementação dependente. Em seguida planeja incrementos, delega escopos delimitados e usa as skills especializadas pertinentes. Cada tarefa tem uma forma observável de verificar sua conclusão; testes e documentação acompanham o incremento responsável.

A verificação liga critérios a evidências reais. A revisão independente examina o snapshot integrado e seus possíveis defeitos com lente adversarial para checks falsos-verdes, testes enfraquecidos/removidos, casos de fronteira/falha e comportamento base×alterado quando houver suspeita de regressão; evidência que invalide a aceitação é bloqueante. Correções voltam ao implementador e invalidam as evidências afetadas. O fluxo não exige uma sequência de prompts do desenvolvedor, mas perguntas sobre decisões de produto, permissões ou conflitos relevantes continuam necessárias. Tentativas sem progresso são investigadas e limitadas, não repetidas indefinidamente.

## 5. Validar o resultado uma vez

Quando as verificações exigidas passarem, o agente apresenta um pacote de entrega pronto para avaliação humana: solicitação original e escopo, comportamento alterado, decisões, caminhos afetados, status dos critérios, comandos/resultados exatos e snapshot, achados e correções de revisão, verificações não executadas, limitações e passos de validação. Por padrão, a aprovação explícita desse resultado autoriza consolidação, arquivamento, commit e push normal da change. O agente informa esse escopo antes de pedir a aprovação.

Se desejar, o desenvolvedor pode pedir etapas separadas ou execução local sem publicação. Essas restrições prevalecem. Aprovar a definição do processo ou a proposta inicial não equivale a aceitar uma implementação ainda não entregue. Silêncio, tempo decorrido e parecer de um modelo não são aprovação humana.

Feedback durante a implementação ou verificação, antes da entrega estar pronta para avaliação, retorna às decisões, tarefas e verificações afetadas; o agente só reapresenta o resultado quando houver evidência atualizada suficiente. Depois que o resultado é entregue para avaliação humana, um pedido de correção inicia uma nova sprint/change vinculada à anterior, sem reabrir silenciosamente a change avaliada. Se a anterior já foi aceita e arquivada, ela permanece intacta e a sucessora referencia o arquivo; se ainda estava aguardando aceite, a change anterior é preservada e resolvida como cancelada com motivo `superseded` (ou mantida apenas como cancelamento pendente e congelada para escrita até resolver efeitos/recuperação), sem promoção da entrega não aceita à baseline.

## 6. Consolidar, arquivar e publicar

Após a aprovação, o agente reconcilia o resultado com os cinco pilares principais, preservando requisitos e cenários não alterados. Confere o conteúdo salvo e as evidências afetadas. Move então a pasta para `pentapro/changes/archive/YYYY-MM-DD_<nome>/`, usando a data local do desenvolvedor, e corrige links de entrada e saída. Uma colisão nunca é sobrescrita.

O shipper revisa o snapshot final, cria o commit e faz o push normal dentro da autorização. A referência remota é consultada para confirmar o commit. Arquivamento, publicação, implantação e release são fatos distintos; a aprovação padrão não autoriza merge, deploy, force push ou reescrita de histórico.

Uma change cancelada preserva o motivo, efeitos parciais, decisões de recuperação e trabalho pendente. Não promove intenção abandonada a comportamento entregue nem autoriza rollback automático. Se houver efeitos não reconciliados, o cancelamento fica pendente na change ativa. O arquivo final distingue a disposição `completed` ou `cancelled` de sua localização arquivada.

## 7. Retomar e aprender

Em interrupções, confira os arquivos reais, a branch, a versão testada e os efeitos externos antes de repetir uma operação. Um push ou movimento de diretório pode ter ocorrido mesmo se o registro local falhou. Changes sobre os mesmos requisitos precisam de integração serializada.

O orquestrador mantém um registro durável para execuções substanciais e recolhe candidatos a lições dos agentes. Somente ele escreve o registro de lições, em inglês. Quando o binário `pro5` instalado oferece as famílias correspondentes, os comandos `pro5 run`, `pro5 events`, `pro5 receipt` e `pro5 delivery receipt` são a rota determinística padrão e verificam consistência local; não coordenam o SDD nem comprovam a verdade das evidências. Se o Pro5 ou a família necessária estiver indisponível ou for incompatível, preserve os arquivos, registre o motivo e informe os checks automáticos ausentes, usando apenas um equivalente aprovado sem dispensar gates. Consulte o [guia de registros](../agents/runs/README.md), o [protocolo PDSA](../agents/continuous-improvement.md) e o [contrato de fechamento](../../skills/software-factory/references/closure.md).

Os [cenários de projeto novo e projeto existente](pentapro-cenarios-sdd.md) mostram a aplicação deste ciclo sem depender de outra ferramenta de SDD.
