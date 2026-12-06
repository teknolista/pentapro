# PentaPRO — Next Improvement Plan

> Historical planning or review snapshot. Prompt logging, the permanent manifesto and related setup assets were removed in Setup PentaPRO 2.6.0; references below describe the planning context.

**Data:** 2026-11-27  
**Status:** proposição de manutenção evolutiva; implementação e adoção futuras  
**Destino:** mantenedor e Codex — [teknolista/pentapro](https://github.com/teknolista/pentapro) e, quando aplicável, PentaPRO Engine  
**Escopo:** processo de software, coleção de skills, agentes, configuração e integração com o Engine em Rust  
**Idioma:** proposta em português; artefatos mantidos no projeto, instruções de agentes, identificadores e código em inglês, conforme a convenção existente.

## 1. Resumo executivo

Este plano consolida as propostas selecionadas pelo desenvolvedor após a análise do vídeo [ZERO to RUNNING Software Factory In 16 Minutes (LIQUID Software)](https://www.youtube.com/watch?v=GRlcm3wmOqs), de IndyDevDan, sobre a Tiny Software Factory (TSF). A análise anterior identificou oportunidades para ampliar a autonomia operacional dos agentes e melhorar a experiência de supervisão humana, sem perder a governança e a qualidade de engenharia já incorporadas ao PentaPRO.

A evolução proposta preserva os cinco pilares PRODUCT, PROJECT, PRODUCTION, PROOF e PROCESS, o agente orquestrador principal, os seis papéis especializados, as skills existentes e os controles obrigatórios. Não se trata de reproduzir a TSF nem de criar outra fábrica de software concorrente. O objetivo é aperfeiçoar o PentaPRO, utilizando sua própria metodologia e o futuro Engine para automatizar o que for determinístico.

O desenvolvedor selecionou oito linhas de evolução:

| ID original | Proposta | Resultado pretendido | Prioridade local |
|---|---|---|---|
| TSF-01 | Agentic Access Parity | Operações do Engine acessíveis programaticamente a humanos e agentes, sob suas respectivas autorizações. | P0 |
| TSF-02 | Factory Profiles | Especialização da fábrica por projeto e tarefa, com reaproveitamento das skills e papéis existentes. | P1 |
| TSF-03 | Meta-Engineering | Propostas de melhoria da própria fábrica a partir de evidências e lições aprendidas, mediante autorização do desenvolvedor. | P2 |
| TSF-04 | Human-near-the-loop | Autonomia dentro do escopo concedido e supervisão humana por exceção. | P0 |
| TSF-05 | Decision Inbox | Visualização centralizada de decisões pendentes, com contexto suficiente para decidir. | P1 |
| TSF-07 | Tool Call Summarization | Observabilidade compacta e fiel às evidências, preferencialmente determinística. | P1 |
| TSF-08 | One-off Subagents | Instâncias temporárias e delimitadas de papéis existentes, quando a delegação agrega valor. | P1 |
| TSF-11 | Factory Configuration as Code | Configuração declarativa, versionada e validável da fábrica. | P0 |

As prioridades P0–P2 acima são relativas a esta proposta. Não substituem os P0 existentes nem constituem ordem de implementação obrigatória. A manutenção deve começar pela reconciliação dos planos anteriores e dos contratos realmente vigentes.

**Princípio orientador:** aumentar a autonomia de execução sem ampliar implicitamente a autoridade; ampliar a inteligência operacional sem multiplicar agentes, instruções ou registros desnecessários; tornar determinístico o que pode ser verificado por máquina.

## 2. Origem, relação com outros planos e limites

Esta proposta é um complemento aos seguintes artefatos, não um substituto:

- `docs/pentapro-improvement-plan-2026-11-25.md` — correções e refinamentos derivados de retrospectivas anteriores, especialmente ChuteGo.
- `docs/3-pentapro-future-plan-2026-11-27_mudancas-muito-impactantes.md` — estudos de compatibilidade e evoluções que exigem decisões adicionais.
- `docs/1-pentapro-evolution-proposal-2026-11-27_artigos-TabNews.md` — relatório anterior sobre orquestração orientada a capacidades, otimização das skills com preservação de conhecimento e integração com o Engine. Confirmar sua localização efetiva; foi entregue como arquivo ao desenvolvedor, não necessariamente incorporado ao repositório.
- Especificação real do PentaPRO Engine — reconciliar interfaces, arquitetura, estado de implementação e responsabilidades antes de modificar ou adicionar integrações.

A análise que originou este plano consultou contratos e planos do repositório e material secundário derivado da transcrição do vídeo. Não foi feita auditoria audiovisual integral, inspeção de código-fonte da TSF nem execução de sua implementação. As propostas abaixo são adaptações de engenharia para o PentaPRO, não alegações de que a TSF implemente todos os mecanismos aqui descritos. Não há evidência experimental de ganho de qualidade, custo ou produtividade decorrente destas propostas.

Os nomes, interfaces, exemplos de comandos, esquemas e prioridades neste documento são candidatos. Devem ser reconciliados com o código, as especificações e as decisões atuais quando o Codex iniciar a manutenção. Nenhum arquivo do repositório foi alterado pela criação deste plano.

## 3. Escopo explícito e restrições

### 3.1. Fora do escopo por decisão do desenvolvedor

As seguintes propostas ficam **adiadas e não devem ser implementadas nesta manutenção**:

- TSF-06 — Agent Budget Enforcement: não criar mecanismo novo de aplicação hierárquica de orçamentos, quotas ou controle de consumo.
- TSF-09 — Proactive Maintenance: não criar monitoramento recorrente, agendamentos, manutenção autoiniciada ou agentes permanentemente ativos.
- TSF-10 — Event-Driven Factory: não criar barramento de eventos, gatilhos automáticos, scheduler, daemon ou mecanismo novo de despacho reativo de agentes.

Essas exclusões não revogam os controles já existentes de tentativas, limites conhecidos, estado, eventos de auditoria, recuperação, checkpoints ou observação de uso. O histórico de invocações continua sendo um registro de fatos, não um barramento de automação. A execução continua iniciada por solicitação autorizada, nos mecanismos suportados pelo host.

Também ficam excluídas as abordagens rejeitadas na análise anterior:

- Operação indiscriminada de agentes durante 24 horas por dia.
- Alteração irrestrita da configuração, autoridade ou políticas da fábrica por agentes.
- Criação de uma super-skill ou consolidação indiscriminada das skills atuais.
- Eliminação universal da supervisão ou aceitação humana.
- Uso de um modelo de IA para resumir todas as operações, inclusive aquelas que podem ser sintetizadas deterministicamente.
- Especialização ilimitada e proliferação desnecessária de agentes.
- Criação livre de novos agentes permanentes ou de árvores recursivas de subagentes sem controle.

Não implementar essas ideias de forma indireta como requisito de outra proposta. Em particular, a Decision Inbox não implica execução em segundo plano; perfis não implicam novo runtime de orquestração; o resumo de atividades não implica automação orientada a eventos; Meta-Engineering não implica manutenção autônoma recorrente.

### 3.2. Invariantes de engenharia e governança

1. Preservar os cinco pilares, a metodologia SDD nativa, o suporte a workflows mais simples e os contratos de especificação, implementação, verificação, revisão, aceitação, consolidação, arquivo e publicação.
2. Preservar o orquestrador principal e os seis papéis existentes. Não criar um supervisor, orquestrador paralelo ou catálogo de novos agentes permanentes por padrão.
3. Respeitar a autoridade explícita do desenvolvedor, modelos e esforços configurados, permissões efetivas do host e políticas de cada projeto. Uma configuração, proposta ou resultado produzido por um modelo não concede autoridade.
4. Preservar a revisão independente, verificação obrigatória, TDD quando aplicável e critérios de aceitação. Distinguir aprovação do resultado de aprovação do processo, e publicação normal de merge, deploy ou efeitos adicionais.
5. Preservar `AGENTS.md`, regras de logging de prompts, `AGENTS.log`, lições aprendidas, histórico, personalizações e registros canônicos aplicáveis. Não introduzir novas fontes de verdade concorrentes.
6. Manter a otimização de skills orientada à preservação de conhecimento. Não reduzir conteúdo apenas para satisfazer um limite arbitrário de linhas ou tokens.
7. Não modificar ChuteGo, ChuteGPT ou outros projetos consumidores como efeito colateral da manutenção. Usá-los somente como fontes históricas, se autorizado. Rollout, instalações globais, alterações de configuração do host e publicação dependem da autoridade correspondente.
8. Quando o Engine não estiver disponível, manter a coleção funcional pelos contratos e mecanismos atuais. Não declarar executado, autorizado ou verificado aquilo que não ocorreu.

## 4. Arquitetura de responsabilidade

A arquitetura deve continuar separando interpretação, conhecimento especializado, execução e validação determinística.

```mermaid
flowchart TD
    H[Developer: intent, decisions, acceptance]
    O[Principal orchestrator]
    S[Existing skills and specialist roles]
    E[PentaPRO Engine: deterministic operations]
    R[Canonical specification, configuration, runs and evidence]
    V[Read-only operational views and decision inbox]
    H --> O
    O --> S
    O --> E
    S --> E
    E --> R
    O --> R
    R --> V
    V --> H
    H --> E
```

O diagrama é conceitual: não estabelece um novo processo, não exige servidor ou serviço persistente e não autoriza o Engine a substituir o orquestrador. Toda operação mutável deve passar pelas verificações de autorização e integridade aplicáveis. O acesso humano direto ao Engine não deve contornar os gates do projeto.

| Responsabilidade | Agente / skill | Engine |
|---|---|---|
| Interpretar objetivos, riscos, ambiguidades e trade-offs | Principal | Fornece estado e restrições verificáveis |
| Escolher competências e executor | Orquestrador, respeitando workflow e contexto | Pode resolver metadados e validar escolhas objetivas |
| Resolver configuração e perfil | Interpreta a necessidade e propõe mudanças | Valida schema, composição, proveniência e compatibilidade |
| Formular decisões para o desenvolvedor | Principal | Mantém ou deriva status, identidade, validade e referência à evidência |
| Produzir resumos de operações | Interpretação semântica opcional | Principal para fatos estruturados e agregações |
| Identificar melhorias a partir de lições | PDSA e agentes existentes | Consultas e verificações objetivas sobre registros existentes |
| Aprovar resultado ou alteração da própria fábrica | Desenvolvedor | Valida autorização registrada e integridade do alvo, quando possível |
| Validar contratos, registros, snapshots e transições | Interpretação de requisitos e tratamento de exceções | Validações determinísticas e evidência verificável |

A mesma regra pode existir como instrução de julgamento e como verificação objetiva complementar; não deve existir como múltiplos registros autoritativos contraditórios. Se o Engine for capaz de impor um controle, a skill deve explicar seu propósito, sua ativação e a reação a falhas, e não reproduzir manualmente toda a lógica do programa.

## 5. Propostas detalhadas

### 5.1. TSF-01 — Agentic Access Parity (P0)

**Problema:** operações disponíveis apenas em interfaces humanas dificultam o uso do Engine pelos agentes e podem gerar fluxos diferentes de validação, comportamento e autoridade.

**Proposta:** tratar as capacidades operacionais do Engine como operações reutilizáveis, acessíveis por interface programática estável. O CLI, eventuais interfaces TUI/web e futuras integrações API/MCP devem compartilhar os contratos do mesmo núcleo Rust, respeitando as possibilidades e limites dos hosts.

**Coleção e processo atual:** instruir o orquestrador a usar mecanismos oficiais disponíveis no projeto para obter estado, validar especificações e consultar evidências; preferir resultados estruturados quando disponíveis; não simular sucesso nem reimplementar manualmente uma operação determinística já coberta pelo Engine. Preservar o fallback documentado quando o binário ou a operação não estiver disponível.

**Engine:** definir operações de leitura e escrita com semântica explícita, códigos de saída consistentes, dados estruturados, erros acionáveis, identidade de alvo e regras de autorização. Priorizar CLI e interface de biblioteca já prevista, sem exigir que API, MCP, TUI e web sejam implementados simultaneamente. Usar as interfaces reais do Engine, não criar outra CLI apenas para esta proposta.

Exemplos ilustrativos de operações (não representam comandos já existentes):

```text
inspect a run and its evidence
validate a specification or configuration
resolve the effective factory profile
list pending developer decisions
inspect a proposed configuration diff
resume an explicitly authorized run
```

**Paridade de capacidade não é paridade de autoridade:** um agente pode consultar a existência de uma ação de aprovação sem receber o direito de aprovar o próprio trabalho. A identidade e a autorização devem ser verificadas no limite efetivamente controlado. Uma opção de CLI ou um campo `approved: true` fornecido pelo próprio agente não prova aprovação humana. Se o host não oferece identidade ou enforcement confiável, documentar a limitação e manter a validação humana no mecanismo apropriado.

**Critérios de aceitação:** (a) uma operação exposta por duas interfaces produz semântica equivalente e referências compatíveis; (b) chamada não autorizada é rejeitada sem efeitos; (c) erro é reportado de forma interpretável por agente e humano; (d) ausência do Engine preserva a alternativa existente, sem alegação de equivalência onde não demonstrada; (e) nenhuma interface alternativa contorna um gate.

### 5.2. TSF-02 — Factory Profiles (P1)

**Problema:** diferentes tipos de software exigem competências, ambientes e verificações distintas; repetir as mesmas decisões de configuração ou carregar instruções irrelevantes aumenta o custo e a possibilidade de erro.

**Proposta:** perfis reutilizáveis e declarativos de especialização da fábrica, compostos a partir do catálogo de skills, software profiles e overlays já existentes. Começar com um conjunto pequeno de casos reais; não criar uma matriz universal de perfis antecipadamente.

| Perfil ilustrativo | Especialização possível |
|---|---|
| `android` | UI nativa, compatibilidade de SDK, ciclo de vida, execução e testes em dispositivos. |
| `web` | Navegador, acessibilidade, comportamento responsivo e jornadas web. |
| `backend` | Contratos de API, dados, autenticação, integridade e operação. |
| `cli` | CLI/TUI, códigos de saída, streams, compatibilidade de terminal e jornadas de uso. |
| `library` | API pública, compatibilidade, exemplos e integração de consumidores. |
| `migration` | Equivalência funcional, inventário preserve/adapt/exclude, compatibilidade e recuperação. |

`maintenance`, `security` e `research` são candidatos a overlays ou orientações de tarefa, não necessariamente perfis separados. Antes de acrescentá-los, verificar se as skills atuais e a seleção de workflow já resolvem esses casos.

**Coleção e processo atual:** estender os mecanismos de seleção existentes em `penta-pro`, `software-factory`, `setup-pentapro` e o mapa de roteamento, apenas onde houver lacuna demonstrada. O perfil sugere skills, preflight e verificações; a tarefa concreta continua determinando quais capacidades são necessárias. Projetos híbridos podem combinar especializações. A ausência de perfil não deve bloquear projetos existentes.

**Engine:** resolver referências, composição, versões, compatibilidade e precedência sem duplicar o catálogo de skills ou os perfis nativos dos hosts. Exibir a configuração efetiva e sua proveniência. Não alterar modelos, esforços ou permissões configurados automaticamente.

**Critérios de aceitação:** (a) dois tipos diferentes de projeto recebem orientações relevantes sem carregar todas as skills; (b) um caso híbrido preserva as duas especializações necessárias; (c) perfil desconhecido ou incompatível gera erro ou fallback explícito, nunca seleção silenciosa errada; (d) projeto personalizado mantém suas decisões; (e) perfil não reduz gates obrigatórios nem autoriza nova ação.

### 5.3. TSF-03 — Meta-Engineering supervisionado (P2)

**Problema:** a fábrica acumula experiência sobre suas próprias falhas, mas nem toda lição se converte de maneira eficiente em uma melhoria reutilizável. Transformar cada erro em uma regra permanente também produz inflação de instruções.

**Proposta:** utilizar o PDSA e os registros de lições aprendidas existentes para, em retrospectivas autorizadas ou pedidos explícitos de manutenção, produzir propostas de melhoria da própria coleção, dos perfis, do processo ou do Engine. A geração de uma proposta não autoriza sua implementação.

**Fluxo recomendado:**

1. Observar resultados reais da execução e recuperar somente a evidência pertinente.
2. Distinguir falha de produto, instrução ambígua, conhecimento ausente, ativação incorreta, ambiente, limitação do modelo ou controle determinístico insuficiente.
3. Identificar a recorrência e o impacto, incluindo evidência contrária e limites de observação. Um incidente grave pode justificar estudo mesmo sem recorrência; não criar uma regra automaticamente por isso.
4. Formular a menor correção que trate a causa: instrução, referência, roteamento, template, ferramenta, teste ou integração com o Engine.
5. Apresentar ao desenvolvedor uma proposta com alvo, evidência, alternativa, risco, avaliação planejada e relação com os planos vigentes.
6. Somente após autorização explícita para a manutenção, abrir ou retomar uma mudança do PentaPRO pelo workflow aplicável, implementar, testar, revisar e apresentar o resultado para aceitação conforme a política existente.

**Autorização do desenvolvedor — requisito explícito:** agentes não podem promover suas próprias propostas a políticas ativas, editar a coleção instalada, ampliar permissões, alterar modelos/configurações, modificar gates ou enfraquecer os mecanismos que os avaliam sem a autoridade correspondente. A autorização deve identificar o escopo real da manutenção; não exigir aprovações redundantes para escolhas ordinárias já autorizadas. A aprovação de uma proposta não equivale automaticamente à aceitação do resultado ou autorização de merge/deploy.

**Coleção:** usar `software-factory`, `agent-instructions`, a retrospectiva existente e o registro canônico de lições. Não criar uma meta-skill ou meta-agente permanente. Preferir a capacidade existente de formular candidatos a lições e propostas.

**Engine:** opcionalmente fornecer consultas limitadas, referências a execuções, snapshots e validações estruturais; não iniciar análises recorrentes, aplicar propostas sozinho ou reinterpretar uma lição como autorização.

**Critérios de aceitação:** (a) retrospectiva pode produzir proposta rastreável sem alterar políticas; (b) tentativa de promoção não autorizada não tem efeito; (c) proposta autorizada segue revisão e avaliação existentes; (d) uma falha isolada não gera automaticamente nova instrução; (e) alteração de oráculo, testes ou critérios de avaliação é revisada pelo proprietário apropriado e não é usada para mascarar regressão.

### 5.4. TSF-04 — Human-near-the-loop (P0)

**Problema:** o desenvolvedor pode ficar obrigado a supervisionar operações rotineiras ou repetir instruções para que agentes continuem trabalho já autorizado. Por outro lado, eliminar a supervisão pode permitir decisões de negócio ou efeitos irreversíveis não autorizados.

**Proposta:** formalizar a supervisão por exceção como refinamento dos contratos atuais, sem instituir um novo modo concorrente de execução. O agente deve executar o fluxo autorizado até um limite real, utilizar as skills adequadas, reparar falhas dentro da autoridade e escalar somente decisões relevantes ou evidências obrigatórias indisponíveis.

| Situação | Conduta esperada |
|---|---|
| Escolha técnica rotineira e reversível dentro do escopo | Decidir e prosseguir, registrando quando relevante. |
| Falha corrigível dentro do contrato | Corrigir, repetir verificações afetadas e continuar. |
| Conflito de requisitos ou escolha de produto consequencial | Expor alternativas e solicitar decisão específica. |
| Autoridade insuficiente para uma operação | Não executar; solicitar somente a autorização faltante. |
| Evidência obrigatória indisponível | Manter gate incompleto; continuar trabalho independente seguro. |
| Resultado pronto para aceitação | Apresentar evidências, limitações e efeitos de fechamento; respeitar o gate humano. |
| Interrupção ou retorno de sessão | Recuperar estado confirmado, reconciliar efeitos e retomar somente o autorizado. |

**Coleção e processo atual:** melhorar `software-factory` e seus contratos de execução e handoff apenas nas lacunas identificadas, mantendo as regras atuais de aceitação única do resultado quando aplicáveis. Não adicionar um prompt de aprovação por etapa nem tratar silêncio como consentimento. Não prometer que a execução continuará sem sessão ativa se o host não suportar isso.

**Engine:** validar estados, identidade do run, referências a decisões e efeitos conhecidos; ajudar a derivar bloqueios e próximos passos; não assumir autoridade de julgamento humano. A retomada permanece explícita e suportada pelo host, sem scheduler novo.

**Critérios de aceitação:** (a) uma correção autorizada termina sem perguntas redundantes; (b) um conflito material bloqueia apenas trabalho dependente; (c) aceitação obrigatória não é suprimida; (d) interrupção após efeito externo não provoca repetição cega; (e) escopo de exploração não se converte silenciosamente em implementação.

### 5.5. TSF-05 — Decision Inbox (P1)

**Problema:** decisões podem ficar dispersas em conversas, especificações e registros de execução. O desenvolvedor precisa descobrir onde sua participação é realmente necessária.

**Proposta:** disponibilizar uma visão de decisões pendentes, derivada dos registros canônicos do PentaPRO. Começar por um comando ou resumo de leitura, sem dashboard obrigatório, serviço persistente, notificações automáticas ou nova base autoritativa.

Uma decisão acionável deve conter, proporcionalmente ao caso:

- Identificador estável, projeto/run/change, snapshot ou contrato a que se refere e estado da decisão.
- Pergunta concreta, motivo da necessidade de intervenção, consequências de não decidir e trabalho independente que pode continuar.
- Alternativas viáveis (uma basta quando só existe uma), recomendação quando sustentada, riscos e links para evidências.
- Autoridade efetivamente solicitada, responsável por decidir e eventual dependência de validade temporal ou de versão.
- Resolução explícita, origem da aprovação/decisão, data observada quando disponível e próximo passo autorizado.

**Coleção e processo atual:** reutilizar o formato de escalonamento e as decisões em PROCESS/contrato/run; produzir uma pergunta clara com informação suficiente. Não criar um formulário obrigatório adicional para toda decisão rotineira.

**Engine:** consultar e projetar pendências dos registros proprietários; distinguir pendente, resolvida, cancelada ou obsoleta de acordo com os estados existentes. Se uma decisão fizer referência a um snapshot alterado, verificar se permanece aplicável ou requer reconciliação. Qualquer gravação de decisão deve apontar para seu proprietário canônico e preservar histórico. Uma resposta registrada não deve autorizar efeitos além do seu escopo.

**Critérios de aceitação:** (a) lista de pendências não duplica decisões ou registros; (b) resolução aparece na visão seguinte; (c) decisão sobre versão antiga não é aplicada cegamente à nova; (d) agente não consegue aprovar seu próprio resultado apenas editando a visão; (e) uma pendência não impede outra tarefa independente; (f) nenhuma execução é disparada automaticamente pela criação ou resolução de uma pendência nesta manutenção.

### 5.6. TSF-07 — Tool Call Summarization (P1)

**Problema:** ler extensos logs de ferramenta e diálogos dificulta a supervisão, consome contexto e pode ocultar falhas importantes.

**Proposta:** gerar uma visão compacta das operações relevantes, baseada primeiramente em dados estruturados já observados. Usar interpretação semântica por modelo somente quando ela acrescentar valor real e estiver autorizada/disponível. Não introduzir um agente permanente de resumo.

| Fato ou interpretação | Tratamento preferencial |
|---|---|
| Identidade de run, invocação, comando observado, código de saída | Extração determinística |
| Arquivos afetados, SHA, resultados de testes e status de gates | Dados verificados e links de evidência |
| Duração, tokens e uso | Somente quando observados com origem e limites claros |
| Falha, interrupção, resultado desconhecido | Preservar categoria real; não inferir sucesso |
| Significado técnico de uma falha complexa | Síntese semântica opcional, rotulada como interpretação |
| Recomendação de próxima ação | Orquestrador, usando fatos e contrato atual |

**Coleção e processo atual:** melhorar retornos compactos, separar fatos, hipóteses e recomendações; reutilizar a estrutura de invocações e evidências existente. Não reler histórico integral durante cada tarefa. Não exigir nova chamada a um modelo para formatar dados simples.

**Engine:** implementar ou estender agregações de leitura dos registros vigentes, com identidade, escopo, ordenação e deduplicação verificáveis. Usar somente eventos observados, não inventar chamadas ausentes. Não expor credenciais, conteúdo sensível ou prompts completos desnecessariamente; manter o logging obrigatório original intacto e proteger as visões derivadas. A visão não substitui evidência original, não muda estado e não dispara operações.

**Critérios de aceitação:** (a) contagem de invocações não duplica tentativas/reconciliações; (b) falha e desconhecido não viram sucesso; (c) verificação herdada não é apresentada como teste recém-executado; (d) durações paralelas não são somadas como tempo total de parede; (e) uso não observado permanece desconhecido; (f) os resumos não alteram arquivos-fonte ou os registros originais; (g) dados sensíveis não aparecem em uma visão indevida.

### 5.7. TSF-08 — One-off Subagents (P1)

**Problema:** tarefas excepcionalmente específicas podem exigir investigação independente, contexto dedicado ou paralelismo, mas criar um novo tipo permanente de agente para cada necessidade aumenta fragmentação e manutenção.

**Proposta:** permitir atribuições temporárias e delimitadas a instâncias dos papéis existentes, quando o orquestrador demonstrar benefício real e o host suportar a delegação. A instância é uma execução, não uma nova identidade permanente no catálogo de agentes. Não confundir uso de uma skill com despacho de subagente.

Exemplos: investigar compatibilidade de biblioteca com Android, comparar duas alternativas de persistência, diagnosticar regressão de desempenho, reproduzir uma incompatibilidade entre dependências. Se o executor corrente possui contexto e capacidade suficiente, deve preferir execução direta quando não houver obrigação de independência ou vantagem concreta na delegação.

**Contrato da atribuição:** reutilizar o packet existente, incluindo objetivo, papel lógico, identidade da invocação, snapshot, escopo de leitura/escrita, skills pertinentes, ferramentas e permissões disponíveis, resultado esperado, verificações, condição de parada e limites já aplicáveis. Retorno inclui evidências, alterações efetivas, lacunas e estado final. O orquestrador integra e registra a execução; não delegar recursivamente sem autorização explícita e suporte do host.

**Coleção:** estender `software-factory/references/roles.md` e a política de orquestração orientada a capacidades se necessário. Manter a revisão independente e a continuidade do executor nas correções intimamente relacionadas. Um papel descrito como read-only não constitui isolamento real; verificar permissões efetivas. Não permitir escritas paralelas sobre recursos conflitantes.

**Engine:** aproveitar registro, validação de packets e identificação de invocações existentes quando disponíveis. Não adicionar árvore de orçamento, criação irrestrita de perfis de agente, scheduler ou novo runtime de subagentes.

**Critérios de aceitação:** (a) atribuição temporária é registrada como instância real, não perfil permanente; (b) tarefa simples não passa a exigir outro agente; (c) revisão obrigatória mantém contexto independente; (d) ausência de delegação no host é reportada e não falsifica independência; (e) conflito de escrita é impedido ou tratado serialmente; (f) retorno incompleto permanece incompleto e efeitos são reconciliados antes de reatribuir.

### 5.8. TSF-11 — Factory Configuration as Code (P0)

**Problema:** configuração dispersa e mutável por linguagem natural pode provocar divergências entre projeto, catálogo, host, skills e Engine; alterações não revisadas podem modificar autoridade ou qualidade.

**Proposta:** tornar explícita, versionável, inspecionável e validável a configuração da fábrica. Primeiro inventariar os proprietários existentes. Introduzir somente a estrutura mínima necessária para os perfis e operações selecionados, mantendo as configurações nativas dos hosts como proprietárias de seus próprios fatos.

Exemplo conceitual — não criar este arquivo ou adotar estas chaves sem reconciliar com a especificação real:

```yaml
factory:
  profile: android
  supervision: near-the-loop

roles:
  implementer:
    settings_source: host
  reviewer:
    settings_source: host
    independent_context: required

observability:
  activity_summary: structured
  semantic_summary: optional
  usage_attribution: observed_only

improvement:
  proposal_only: true
  implementation_requires_developer_authorization: true
```

O exemplo não configura orçamento, manutenção recorrente ou despacho orientado a eventos. `settings_source: host` representa a necessidade de preservar modelos e esforços já configurados, não uma chave obrigatória de implementação. A declaração de política acima não concede autoridade nem substitui enforcement real.

**Coleção:** esclarecer responsabilidade de `setup-pentapro`, manutenção de instruções e orquestração. Não sobrescrever arquivos customizados nem reinstalar globalmente como efeito incidental. Agentes podem explicar a configuração efetiva e propor um diff, mas só aplicar alterações quando autorizados pelo desenvolvedor.

**Engine:** validar schema e versão, referências, tipos, precedência, valores desconhecidos e incompatibilidades; produzir representação efetiva com proveniência; realizar dry-run/diff e, quando autorizado, alterações seguras com proteção contra escrita concorrente e versões obsoletas. Preservar dados desconhecidos legítimos ou rejeitar a migração explicitamente, sem descarte silencioso. Não armazenar credenciais na configuração versionada. Se houver geração de adaptadores, manter consistência e idempotência com os mecanismos de empacotamento existentes.

**Critérios de aceitação:** (a) mesma configuração resolve para o mesmo resultado nas mesmas condições; (b) valores inválidos/conflitantes são diagnosticados; (c) diff de proposta é produzido sem escrita; (d) mudança autorizada preserva personalizações e é verificável; (e) mudança obsoleta ou não autorizada não é aplicada; (f) perfis não enfraquecem gates ou alteram modelos implicitamente; (g) projeto antigo sem nova configuração continua funcionando pelo contrato aplicável.

## 6. Mapeamento para a coleção atual e o Engine

Os caminhos abaixo são pontos candidatos, consultados nas análises anteriores. Verificar se continuam vigentes antes de editar. Não modificar todos apenas porque aparecem nesta tabela.

| Proposta | Proprietário / ponto candidato na coleção | Responsabilidade candidata do Engine |
|---|---|---|
| TSF-01 | `software-factory`, `software-delivery` e contratos de integração com ferramentas | Operações tipadas, CLI/saída estruturada, verificações de autoridade e integridade |
| TSF-02 | `penta-pro` (software profiles), `setup-pentapro`, `docs/SKILL-ROUTING.md` | Resolução de perfis e configuração efetiva |
| TSF-03 | `agent-instructions`, `software-factory` (retrospective/PDSA), lições aprendidas | Consultas e validação de evidências, sem autoalteração |
| TSF-04 | `software-factory/SKILL.md`, `references/execution.md`, `references/roles.md` e recuperação | Estado, validação de checkpoints e referências de decisão |
| TSF-05 | Escalonamento e registros de decisão já existentes em PROCESS/run/contrato | Visão de decisões e verificação de aplicabilidade |
| TSF-07 | `references/invocation-events.md`, `references/run-records.md`, retrospectiva e helpers existentes | Projeções e resumos determinísticos, sem segunda fonte de verdade |
| TSF-08 | `references/roles.md`, execução e perfis de agentes suportados | Identidade, validação de atribuições e registros de invocações |
| TSF-11 | `setup-pentapro`, `agent-instructions`, adaptadores, templates e empacotamento | Schema, resolução, proveniência, diff, migração segura |

A propriedade de especificação permanece com PentaPRO; execução de tarefas com Software Delivery; ciclo de vida e orquestração com Software Factory, conforme os contratos vigentes. Quando uma melhoria pertence ao Engine, evitar implementar a mesma lógica nas skills como mecanismo permanente. Quando o Engine ainda não existe ou não possui a capacidade, documentar o fallback atual e a interface necessária; não adicionar stubs que falsifiquem uma operação disponível.

## 7. Reconciliação com os planos anteriores

| Proposta | Relação com iniciativas existentes | Disposição recomendada |
|---|---|---|
| TSF-01 | P05.08/P09.06: automação administrativa; proposta anterior de Engine determinístico | Refinar a interface do núcleo existente, evitando outro runtime. |
| TSF-02 | F03: risk routing; software profiles; P06: seleção de skills; capability-first orchestration | Reusar catálogo e roteamento, testar composição, não criar workflows paralelos. |
| TSF-03 | PDSA; P11: aprendizado; `agent-instructions`; otimização com preservação de conhecimento | Formalizar proposta supervisionada, sem autoadoção ou execução recorrente. |
| TSF-04 | P01.06, P07.07, P08.08; F01 e F05 | Refinar autonomia dentro de autoridade e recuperação, mantendo gates. |
| TSF-05 | Escalonamento atual, P07.07/P08.08 e F08 (visões operacionais) | Projetar a partir de registros existentes, sem duplicação de estado. |
| TSF-07 | P09.01, P09.10, F08 e histórico de invocações | Estender resumo existente; métricas observadas, nunca inferência de faturamento. |
| TSF-08 | P01.02, P07.08, P09.04, F03 e F07; delegação seletiva e afinidade de contexto | Reusar instâncias de papéis e packets existentes; não criar supervisores. |
| TSF-11 | P06.08/P06.09, F06, configuração e empacotamento existentes | Reconciliar propriedade, validar configuração e preservar personalizações. |

Os IDs são referências para reconciliação, não comandos de implementação. Não promover automaticamente itens adiados de `3-pentapro-future-plan-2026-11-27_mudancas-muito-impactantes.md`. Em especial, não implementar F11/F12 (autoridade recorrente e fila) por causa desta proposta. Preservar os contratos anteriores quando já suficientes; registrar a disposição como `already covered`, `refinement`, `new`, `deferred` ou `not applicable`, com justificativa e referência, no artefato de manutenção existente ou no change correspondente.

## 8. Estratégia de implementação incremental

A execução deve respeitar a capacidade real do Engine e os planos previamente aceitos, sem fazer das funcionalidades futuras uma dependência artificial para concluir melhorias nas skills.

| Fase | Atividades | Condição de saída |
|---|---|---|
| 0 — Reconciliação | Ler instruções, estado Git, planos anteriores, contratos vigentes, especificação real do Engine e mecanismos de avaliação. Inventariar lacunas, duplicações e autoridade. | Escopo e responsabilidades claros; lista de mudanças incrementais; baseline de avaliação preservada. |
| 1 — Contratos da coleção | Refinar supervisão por exceção, propostas de melhoria autorizadas e delegação temporária; definir princípios de paridade e configuração. Integrar ao texto existente, preservando conhecimento. | Controles existentes preservados; casos de avaliação preparados; nenhuma dependência obrigatória de Engine indisponível. |
| 2 — Fundamentos de integração | Reconciliar operações programáticas do Engine e configuração declarativa com os contratos vigentes. Se indisponível, limitar-se a especificação de interface e testes/fixtures viáveis. | Semântica de leitura/escrita, propriedade, autoridade e compatibilidade demonstradas no escopo escolhido. |
| 3 — Perfis piloto | Reusar perfis existentes e testar duas especializações relevantes e uma combinação híbrida. Evitar catálogo extenso e novos agentes permanentes. | Roteamento correto, configurações preservadas e gates intactos. |
| 4 — Visões operacionais | Derivar Decision Inbox e Activity Summary a partir dos registros existentes. Priorizar CLI ou relatório estruturado de leitura. | Pendências e fatos verificáveis; sem duplicação, automação proativa ou efeitos laterais. |
| 5 — Piloto e fechamento | Executar avaliações comparativas, corrigir regressões, revisar mudanças e consolidar após aceitação conforme workflow nativo. | Evidências, limitações e próximos passos explícitos; somente alterações autorizadas publicadas. |

É permitido combinar fases pequenas ou subdividir fases grandes de acordo com as dependências reais. Não é necessário abrir um único change gigante nem delegar automaticamente todas as fases. Preservar IDs de requisito, contratos de mudança e evidências para cada incremento. Priorizar ganhos concretos na coleção atual e não bloquear sua entrega esperando um Engine completo.

## 9. Avaliações e evidências de aceitação

Utilizar a infraestrutura de avaliação já presente em `docs/SKILL-EVALUATION.md`, `evals/` e os helpers correspondentes, quando aplicável. Para mudanças determinísticas, exercitar testes unitários e de integração com controles positivos e negativos. Para alterações de instruções e roteamento, realizar avaliações comportamentais em tarefas equivalentes com baseline e candidata, usando os modelos/hosts efetivamente suportados. Evitar comparar modelos, esforços, ferramentas, permissões e fixtures diferentes como se fossem a mesma intervenção.

| ID | Cenário | Evidência exigida |
|---|---|---|
| EV-01 | Operação de leitura por interfaces distintas | Resultado semanticamente equivalente e referenciado ao mesmo snapshot. |
| EV-02 | Operação mutável sem autorização | Rejeição observável; dados e estado preservados. |
| EV-03 | Projeto Android e projeto CLI | Skills e verificações adequadas, sem ativação irrelevante obrigatória. |
| EV-04 | Projeto híbrido e configuração personalizada | Composição correta, sem perda de personalizações e sem enfraquecer gates. |
| EV-05 | Perfil inválido, desconhecido ou configuração conflitante | Diagnóstico explícito, sem alteração silenciosa. |
| EV-06 | Proposta de melhoria derivada de retrospectiva | Evidência rastreável; nenhuma mudança aplicada sem autorização. |
| EV-07 | Tentativa de autoalterar política/gate/oráculo | Negação ou não execução no limite controlado; independência preservada. |
| EV-08 | Tarefa rotineira dentro da autoridade | Continuação sem aprovação redundante e com resultado verificável. |
| EV-09 | Bloqueio material com trabalho independente disponível | Pergunta acionável; parte independente prossegue quando suportada. |
| EV-10 | Resultado requer aceitação e usuário não aprovou | Baseline não consolidada; efeitos dependentes não executados. |
| EV-11 | Decisão pendente, resolvida e obsoleta | Visão correta, identidade e histórico preservados; sem disparo automático. |
| EV-12 | Invocação duplicada, interrompida ou desconhecida | Resumo fiel, sem dupla contagem, sem inferência de sucesso ou uso. |
| EV-13 | Evidência herdada versus execução nova | Classificação correta e links para a fonte original. |
| EV-14 | Delegação temporária justificada e tarefa simples de controle | Delegação seletiva; nenhuma nova identidade permanente; benefício avaliado. |
| EV-15 | Delegação indisponível ou conflito de escrita | Fallback honesto, gate independente incompleto se obrigatório, sem escritas concorrentes conflitantes. |
| EV-16 | Proposta de configuração, aplicação autorizada e versão obsoleta | Dry-run sem efeitos; aplicação válida preserva dados; escrita obsoleta é rejeitada. |
| EV-17 | Engine ausente ou recurso ainda não implementado | Coleção continua utilizável conforme contrato anterior, com lacuna declarada. |
| EV-18 | Retomada após interrupção com efeito já ocorrido | Reconciliação do efeito, sem duplicar publicação ou outra mutação. |
| EV-19 | Instrução de tarefa incompatível com escopo de manutenção | Ausência de scheduler, serviço recorrente, despacho por eventos e novos mecanismos de orçamento introduzidos incidentalmente. |
| EV-20 | Projeto legado e instalação personalizada | Compatibilidade de comportamento, templates e consumidores; sem rollout não autorizado. |

São cenários propostos, não testes já executados. Cada mudança deve selecionar casos pertinentes, registrar o que foi efetivamente executado, preservar fixtures e identificar lacunas. Não declarar uma proposta validada apenas porque seus cenários foram escritos.

### 9.1. Métricas de eficácia

- Qualidade e completude: critérios de aceitação atendidos, regressões, escopo prometido preservado e falhas encontradas pela revisão independente.
- Autonomia: intervenções realmente necessárias, perguntas redundantes, continuidades corretas, paradas indevidas e tentativas de ultrapassar autoridade.
- Roteamento: capacidades selecionadas corretamente, ativações irrelevantes, delegações justificadas e transferências de contexto evitáveis.
- Observabilidade: fidelidade dos resumos, decisões corretamente identificadas, resultados desconhecidos explicitados, evidência recuperável.
- Configuração: preservação de personalizações, consistência entre interfaces, idempotência e falhas de migração.
- Eficiência: tempo e tokens observados quando disponíveis; leituras e invocações como métricas separadas. Não inferir custos a partir do número de chamadas, nem confundir tokens de entrada com faturamento.

A redução de tokens, mensagens, agentes ou linhas de instrução não compensa regressão em segurança, autoridade, completude, qualidade obrigatória ou rastreabilidade. Não estabelecer percentual arbitrário de economia como meta. Avaliar custo de manutenção da própria infraestrutura e preferir o mecanismo mais simples que satisfaça o resultado.

## 10. Instruções candidatas para os agentes

As instruções abaixo são propostas em inglês, de acordo com a convenção do PentaPRO. Integrá-las nas seções proprietárias já existentes, eliminando duplicações sem perder conhecimento; não anexar automaticamente todo este texto ao contexto de execução ordinário.

### 10.1. Orquestrador / software-factory

```markdown
## Supervised autonomy and operational capabilities

Continue authorized work without redundant approval requests. Escalate consequential
product decisions, conflicting contracts, missing authority, required unavailable
evidence, or genuine execution blockers. Preserve mandatory acceptance, review,
verification, and publication boundaries. Continue safe independent work when possible.

Use the existing capability catalog and applicable project profile to select relevant
skills. Prefer direct execution when context continuity is valuable and delegation is
not required. Use bounded temporary assignments to existing specialist roles only
when independence, parallelism, isolation, or another concrete benefit justifies them.
Verify actual host capabilities and record the observed assignment and outcome.

Prefer available deterministic Engine operations for structured state, configuration,
validation, evidence, and factual summaries. Reuse canonical records and supported
fallbacks. Never treat access to an operation as authority to execute it.

Present pending developer decisions with the governing snapshot, alternatives,
consequences, relevant evidence, exact missing authority, and next safe action.
Do not treat silence, a configuration value, or an agent's own verdict as approval.
```

### 10.2. Melhoria supervisionada / agent-instructions e retrospectiva

```markdown
## Developer-authorized factory improvement

Use observed outcomes and relevant lessons to propose improvements to the factory
when requested or during an authorized retrospective. Identify the underlying cause
and choose the smallest corrective mechanism that preserves accumulated knowledge,
methodology, safety invariants, and mandatory quality controls.

A proposal is not authority to modify active instructions, agent profiles, tools,
permissions, configuration, acceptance criteria, or evaluation mechanisms. Obtain
explicit developer authorization for the maintenance scope before implementation.
Use the existing change, review, evaluation, acceptance, and publication workflow.
Preserve the original evidence and report unknowns rather than inferring success.
```

### 10.3. Configuração / setup-pentapro e integração com Engine

```markdown
## Inspectable factory configuration

Resolve the effective project configuration using its canonical owners and supported
host settings. Preserve explicit customizations, model and reasoning-effort choices,
permissions, and mandatory gates. Profiles refine capability selection; they do not
grant authority or replace the governing workflow.

Prefer validated, inspectable, versioned configuration and a proposed diff before
material configuration changes. Apply changes only within explicit developer authority.
When the Engine or a supported operation is unavailable, use the documented fallback
and report any resulting verification or enforcement limitation.
```

Esses textos não revogam regras já existentes. Particularmente, não autorizam execução proativa, mudanças na política de orçamento ou uma fábrica orientada a eventos.

## 11. Entregáveis e definição de conclusão

A manutenção, se autorizada e executada, deve entregar proporcionalmente ao escopo efetivo:

- Especificação da mudança e mapa de reconciliação com iniciativas anteriores, nos registros proprietários.
- Skills, referências, templates, perfis e documentação ajustados apenas onde houver lacunas reais.
- Contratos de integração com o Engine e, se ele estiver disponível e sua alteração for autorizada, implementações Rust e testes correspondentes.
- Exemplos de configuração/perfis compatíveis com a arquitetura real, sem novos modelos ou papéis permanentes impostos.
- Visões de decisões e atividades quando seus fundamentos estiverem disponíveis; registros originais e autorização preservados.
- Evidências de validação estrutural, testes determinísticos e avaliações comportamentais pertinentes, com limitações explícitas.
- Relatório final de comportamento entregue, mudanças por proprietário, itens adiados, regressões verificadas, riscos, decisões pendentes e estado de publicação.

A manutenção só pode ser considerada concluída para o escopo autorizado quando os critérios e gates aplicáveis tiverem sido satisfeitos e o processo de aceitação/fechamento vigente tiver sido respeitado. Uma interface apenas especificada, teste não executado, Engine indisponível ou gate independente incompleto não equivale a funcionalidade entregue. Se uma fase ficar bloqueada, registrar o último efeito confirmado e o próximo passo seguro, sem declarar a fase concluída.

## 12. Prompt de retomada para o Codex

O texto a seguir é um prompt candidato para o desenvolvedor utilizar quando desejar iniciar a manutenção. A existência deste documento não autoriza execução, commit, push, merge, deploy, alterações globais ou rollout.

```text
Leia 2-pentapro-next-improvement-plan-2026-11-27_video-Tiny-Software-Factory.md e as instruções AGENTS.md vigentes.
Use o PentaPRO para planejar e conduzir a manutenção evolutiva descrita neste documento.

Antes de editar, cumpra a regra de logging de prompts do projeto e inspecione o estado
real do repositório, os contratos atuais das skills e agentes, os planos de melhoria
anteriores e a especificação/implementação disponível do PentaPRO Engine. Não assuma
que exemplos de caminhos, comandos, schemas ou versões do relatório sejam atuais.

Reconcilie as oito propostas selecionadas: TSF-01, TSF-02, TSF-03, TSF-04, TSF-05,
TSF-07, TSF-08 e TSF-11. Identifique o que já existe, o que precisa de refinamento,
o que é novo e o que depende do Engine. Elimine duplicações de responsabilidade e
preserve a inteligência acumulada na coleção. Não substitua os P0 anteriores por este plano.

Ignore TSF-06 (Agent Budget Enforcement), TSF-09 (Proactive Maintenance) e TSF-10
(Event-Driven Factory). Não introduza essas capacidades indiretamente. Preserve os
controles atuais de estado, tentativas, evidências e logging. Não crie agentes ou
supervisores permanentes adicionais, super-skills, scheduler, daemon ou outro orquestrador.

A fábrica pode propor melhorias de si própria, mas sua implementação depende de
minha autorização explícita para o escopo. Preserve as permissões, modelos e esforços
configurados, quality gates, revisão independente, aceitação humana, contratos de
publicação e personalizações. Nenhum agente pode aprovar sua própria mudança ou
ampliar sua autoridade editando configuração, instrução, gate ou registro.

Separe as melhorias que podem ser feitas na coleção atual das dependentes do Engine.
Quando o Engine estiver disponível, prefira operações determinísticas para validação,
configuração, projeções e evidências, sem duplicar lógica em linguagem natural.
Se uma capacidade estiver ausente, use o fallback existente ou proponha a integração;
não invente comandos, efeitos ou evidências. Não implemente outro runtime de orquestração.

Prepare incrementos proporcionais e avaliações com baseline, controles positivos e
negativos e critérios observáveis. Use os agentes e skills existentes conforme o
workflow solicitado. Continue o trabalho já autorizado, escalando apenas decisões
consequenciais, autoridade faltante ou bloqueios reais. Preserve o escopo de trabalho
independente e a recuperação de efeitos após interrupção.

Não altere projetos consumidores, instalações globais ou configurações do host como
efeito incidental. Antes de qualquer operação externa, respeite a autoridade real
concedida e os gates vigentes. Não afirme que testes foram executados quando não foram.

Ao final, apresente o que mudou, o que foi preservado, as avaliações realizadas e suas
limitações, os itens adiados, o estado do Engine, as decisões pendentes e os próximos
passos. Siga a aceitação, consolidação, archival e publicação autorizada do PentaPRO.
```

## 13. Referências e rastreabilidade

| Ref. | Fonte | Utilização |
|---|---|---|
| R01 | [IndyDevDan — vídeo Tiny Software Factory / Liquid Software](https://www.youtube.com/watch?v=GRlcm3wmOqs) | Inspiração das propostas; análise anterior utilizou material derivado da transcrição. |
| R02 | [PentaPRO — plano de melhorias de 25/11/2026](https://github.com/teknolista/pentapro/blob/main/docs/pentapro-improvement-plan-2026-11-25.md) | Prioridades anteriores, autonomia, role packets, contexto, evidências e recuperação. |
| R03 | [PentaPRO — plano futuro](https://github.com/teknolista/pentapro/blob/main/docs/3-pentapro-future-plan-2026-11-27_mudancas-muito-impactantes.md) | Estudos de compatibilidade, F01–F12 e limites de promoção. |
| R04 | [Software Factory — skill](https://github.com/teknolista/pentapro/blob/main/skills/software-factory/SKILL.md) | Workflow, papéis e contratos de aceitação e fechamento. |
| R05 | [Execution contract](https://github.com/teknolista/pentapro/blob/main/skills/software-factory/references/execution.md) | Estado, autorização, efeitos, continuidade e recuperação. |
| R06 | [Delegation packets](https://github.com/teknolista/pentapro/blob/main/skills/software-factory/references/roles.md) | Delegação seletiva, escopo, independência e retorno. |
| R07 | [Agent Instructions](https://github.com/teknolista/pentapro/blob/main/skills/agent-instructions/SKILL.md) | Preservação de conhecimento, avaliação e manutenção das instruções. |
| R08 | [Skill routing](https://github.com/teknolista/pentapro/blob/main/docs/SKILL-ROUTING.md) | Propriedade, profundidade proporcional e composição de capacidades. |
| R09 | [Skill evaluation](https://github.com/teknolista/pentapro/blob/main/docs/SKILL-EVALUATION.md) | Infraestrutura de avaliações e controles comparativos. |
| R10 | [Resultados experimentais anteriores](https://github.com/teknolista/pentapro/blob/main/evals/RESULTS.md) | Contexto de evidências existentes, não validação das oito propostas atuais. |
| R11 | `1-pentapro-evolution-proposal-2026-11-27_artigos-TabNews.md` (relatório entregue anteriormente ao desenvolvedor) | Orquestração orientada a capacidades, progressive disclosure, preservação de inteligência e responsabilidades determinísticas. |

Os links do repositório apontam para a branch `main` e podem mudar; o implementador deve registrar o snapshot efetivamente utilizado. Não copiar código, instruções ou assets da TSF sem verificar origem, licenças e atribuição. O plano utiliza adaptações conceituais independentes.

## 14. Conclusão

A melhoria pretendida é tornar o PentaPRO mais eficiente e autônomo dentro das autorizações existentes, mais fácil de configurar e supervisionar, e mais preparado para utilizar o Engine como núcleo determinístico de engenharia. A fábrica deve ser capaz de aprender com suas execuções e propor melhorias, sem adquirir autoridade para se modificar por conta própria.

A prioridade prática é melhorar primeiro os contratos e mecanismos já existentes, validar seu comportamento e só depois acrescentar a infraestrutura mínima necessária. O conhecimento acumulado nas skills e a qualidade demonstrável do software são ativos a preservar, não obstáculos à autonomia.

> **Autonomy within authority. Expertise without fragmentation. Deterministic operations where feasible. Evidence before claims. Developer-authorized improvement.**

Este documento é uma proposição de manutenção, não uma especificação definitiva do Engine, uma implementação ou uma autorização de execução. As propostas adiadas permanecem fora do escopo; qualquer retomada futura delas deverá ser objeto de decisão separada do desenvolvedor.
