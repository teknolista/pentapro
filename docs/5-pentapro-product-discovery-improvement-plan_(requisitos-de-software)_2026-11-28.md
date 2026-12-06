# PentaPRO — Product Discovery and Specification Improvement Plan

> Historical planning or review snapshot. Prompt logging, the permanent manifesto and related setup assets were removed in Setup PentaPRO 2.6.0; references below describe the planning context.

**Data:** 2026-11-28  
**Status:** Proposed — manutenção evolutiva futura, aguardando autorização.  
**Escopo:** skill `penta-pro`, exploração inicial, especificação de PRODUCT e seus pontos de integração com os demais pilares e agentes da fábrica.  
**Baseline documental consultada:** skill `penta-pro` v4.1.0, branch `main`, em 2026-11-28; plano de manutenção de 2026-11-25. A revisão da coleção não foi vinculada a um SHA nesta análise.

## 1. Objetivo e decisão de escopo

Aprimorar a capacidade da fábrica PentaPRO de transformar a intenção do desenvolvedor em uma especificação comportamental precisa, rastreável, verificável e independente de escolhas técnicas injustificadas. O objetivo é reduzir decisões de produto tomadas acidentalmente por agentes durante arquitetura, implementação ou revisão, bem como diminuir a necessidade de redescobrir informações já estabelecidas.

Este documento consolida as seis propostas e os sete princípios discutidos na análise de 2026-11-28. Destina-se a uma manutenção posterior à manutenção corrente. Não autoriza execução, mudanças no repositório, consolidação de requisitos ou publicação. Antes de iniciar, o desenvolvedor deverá autorizar o escopo e os agentes deverão confrontar este plano com a versão efetivamente instalada e com os demais planos de manutenção, inclusive as alterações concluídas desde a análise.

A proposta não cria um sexto pilar, uma nova skill, um novo agente, um novo sistema de registro de requisitos ou uma aprovação humana obrigatória adicional. Preserve PRODUCT → PROJECT → PRODUCTION → PROOF → PROCESS como perspectivas integradas, não fases rígidas. Preserve o fluxo nativo de mudanças, a autoridade do desenvolvedor, as regras de prompt logging, os registros canônicos, os IDs estáveis e a independência da revisão quando exigida.

## 2. Motivação e diagnóstico

A análise partiu de oito recomendações de engenharia de requisitos apresentadas em um texto traduzido no Gemini. Em síntese, elas defendem documentar o comportamento desejado em um artefato revisável pelo usuário; evitar decisões acidentais sobre requisitos durante o projeto; evitar duplicidade e inconsistência; fundamentar estimativas; preservar conhecimento diante da rotatividade; subsidiar testes; definir restrições para mudanças futuras; e resolver divergências entre programadores por meio dos requisitos.

| Recomendação | Cobertura documental observada | Disposição proposta |
| --- | --- | --- |
| Especificação revisável pelo usuário | PRODUCT, descoberta e revisão | Reforçar o contrato comportamental (PD-01). |
| Evitar decisões acidentais | Estados de confirmação, fontes, delegação e escalonamento | Explicitar o controle durante toda a execução (PD-03). |
| Evitar repetição e inconsistência | Registros canônicos, links, IDs estáveis e retomada | Preservar; não criar outro registro. |
| Fundamentar estimativas | Requisitos, restrições, riscos e planejamento | Tornar explícita a suficiência para estimativas (PD-06). |
| Preservar conhecimento | Especificação persistente, histórico e resumption | Preservar e testar a recuperação independente. |
| Fundamentar testes | Critérios observáveis em PRODUCT e verificações em PROOF | Complementar com tabelas de decisão quando úteis (PD-05). |
| Restringir mudanças futuras | Baseline, mudanças ativas e reconciliação | Preservar; reforçar proteção do comportamento contratado (PD-01/03). |
| Resolver divergências | Revisão da especificação e encaminhamento de conflitos | Explicitamente disciplinar divergências entre agentes (PD-04). |

Nenhuma recomendação constitui uma lacuna conceitual inteiramente nova. A oportunidade é operacionalizar princípios existentes com controles mais específicos. A leitura documental não demonstra que os agentes já cumprem essas práticas consistentemente em execução real, nem que as mudanças propostas produzirão economia de tokens ou redução de defeitos.

## 3. Princípios normativos propostos

Os enunciados abaixo são redigidos em inglês para eventual integração à coleção. Devem ser incorporados aos pontos canônicos existentes, preferencialmente por ajustes concisos, sem repetição integral em cada perfil de agente.

1. **Behavioral Contract Principle:** PRODUCT defines the authoritative contract of the software's externally observable behavior. Accepted baseline requirements govern retained behavior; active-change proposals govern intended changes only within their recorded status and authorization.
2. **Implementation Independence Principle:** Equivalent implementations should satisfy the same product specification, regardless of their underlying technology, except where explicit constraints apply.
3. **No Accidental Requirements Principle:** Implementation and architecture decisions must not silently introduce, remove, or modify product requirements.
4. **Specification Sufficiency Principle:** The specification must contain enough information to prevent implementers from guessing consequential product behavior within the selected scope.
5. **Specification Authority Principle:** Disagreements concerning product behavior must be resolved through authoritative requirements and authorized decisions, not individual preferences or model capability.
6. **Behavioral Verifiability Principle:** Every consequential product requirement must have an observable and feasible means of verification.
7. **Knowledge Continuity Principle:** Product knowledge must remain recoverable independently of the original conversation, developer, agent, model, or implementation session.

The selected increment, materiality, applicable constraints and actual decision authority determine the required detail. A specification is not required to predict all future needs or describe all implementation decisions. A proposed requirement is not an accepted baseline, and specification sufficiency does not by itself grant implementation, release or deployment authority.

## 4. Propostas de manutenção

### PD-01 — Product Behavior Contract

**Prioridade:** muito alta (2ª na ordem recomendada).  
**Objetivo:** estabelecer PRODUCT explicitamente como contrato normativo do comportamento externamente observável, não apenas como inventário de funcionalidades.

**Situação atual:** a skill já exige comportamento observável, fontes, critérios de aceitação, regras de negócio e rastreabilidade. O plano de 25/11 também prevê equivalência funcional e experiencial, identidade de requisitos e preservação de escopo.

**Mudança proposta:**

- Explicitar o contrato comportamental no `SKILL.md` e nos templates PRODUCT, distinguindo o comportamento aceito, o comportamento proposto, os cenários preservados, as exclusões e as decisões pendentes.
- Para cada comportamento material, deixar identificáveis o ator, a situação, o efeito esperado ou proibido, as condições de falha ou fronteira pertinentes, as fontes e a autoridade.
- Distinguir requisitos de produto de preferências de implementação. Quando a tecnologia ou plataforma for exigida, registrar sua origem como restrição e as consequências observáveis pertinentes.
- Aplicar o princípio de equivalência comportamental: duas implementações independentes devem poder satisfazer os mesmos requisitos e cenários, respeitando diferenças autorizadas e tolerâncias definidas. Não exigir identidade visual ou binária quando ela não fizer parte do contrato.
- Preservar requisitos canônicos e IDs; utilizar links a contratos externos quando estes forem a fonte autorizada, sem copiá-los para outro registro.

**Exemplo:** o mesmo PRODUCT pode orientar implementações em Rust e Go. Se o usuário exige uma ordenação de resultados, ambas devem reproduzir a ordenação contratada. O algoritmo de ordenação e as estruturas internas podem variar, salvo restrição técnica explícita.

**Arquivos candidatos:** `skills/penta-pro/SKILL.md`, `skills/penta-pro/assets/product.md`, `skills/penta-pro/assets/change/product.md`.

**Critérios de aceitação:**

- PD-01-AC01 — A partir de um PRODUCT salvo, um leitor independente reconstrói uma jornada material, incluindo resultados normais, comportamentos proibidos ou de falha relevantes, exclusões e decisões em aberto; cita os registros que sustentam a interpretação.
- PD-01-AC02 — Dois desenhos técnicos distintos que satisfazem o mesmo contrato não são tratados como mudanças de produto apenas por divergirem na implementação.
- PD-01-AC03 — Um caso de portabilidade ou reprodução não pode omitir um comportamento contratado sem uma alteração de escopo autorizada e rastreável.
- Controle negativo — Uma alteração puramente interna, reversível e sem efeitos contratuais não exige reescrever PRODUCT nem obter nova aprovação de produto.

### PD-02 — Product Readiness Gate

**Prioridade:** muito alta (3ª).  
**Objetivo:** detectar lacunas de produto cedo, antes de cristalizar decisões arquiteturais que dependam delas.

**Situação atual:** a skill já prevê descoberta focada, revisão da especificação, rastreamento de requisitos até verificações e readiness do incremento. A proposta acrescenta um ponto de verificação focado em PRODUCT, sem duplicar a revisão integrada.

**Mudança proposta:** incorporar uma checagem interna proporcional ao risco, aplicável a novos produtos e mudanças materiais, utilizando os registros e estados de readiness já existentes. Antes de consolidar uma decisão de PROJECT dependente de PRODUCT, responder às questões abaixo:

| Lente | Questão |
| --- | --- |
| Necessidade | O problema, os atores e o resultado esperado são compreendidos? |
| Completude | Os comportamentos materiais do incremento, inclusive casos de erro, foram identificados? |
| Consistência | Há conflitos entre requisitos, restrições ou decisões? |
| Precisão | Existem leituras alternativas que mudam o comportamento? |
| Verificabilidade | Há critérios observáveis e uma maneira viável de checá-los? |
| Independência | A especificação impõe apenas as restrições técnicas justificadas? |
| Autoridade | As decisões estão dentro da delegação ou possuem fonte autorizada? |
| Suficiência | PROJECT pode escolher uma solução sem adivinhar regras de produto relevantes? |

Fluxo conceitual, não uma sequência rígida de fases:

```text
Product Discovery
       |
Product Specification (PRODUCT)
       |
Focused Product Readiness Check <--- revisitar PRODUCT quando necessário
       |
PROJECT / PRODUCTION / PROOF / PROCESS (perspectivas integradas)
       |
Integrated Specification Review
       |
Existing readiness and authorization rules
```

Um bloqueio deve indicar requisito, dependência, questão concreta, responsável e ação necessária. Trabalho independente pode continuar, inclusive investigação de viabilidade que ajude a esclarecer o próprio PRODUCT. Não criar um score agregado que esconda bloqueios, uma segunda aprovação humana obrigatória ou uma fase Waterfall. Para edições pequenas e bem definidas, reutilizar a verificação existente.

**Arquivos candidatos:** `skills/penta-pro/references/discovery.md`, `skills/penta-pro/references/specification-review.md`, `skills/penta-pro/SKILL.md` e a orientação de readiness em `assets/process.md` apenas se necessária.

**Critérios de aceitação:**

- PD-02-AC01 — Uma lacuna de regra de negócio capaz de alterar a arquitetura é identificada antes da decisão dependente e permanece Pending com responsável e ação.
- PD-02-AC02 — Uma alteração pequena, clara e autorizada não dispara um novo ciclo completo de descoberta nem uma aprovação adicional.
- PD-02-AC03 — Uma descoberta de inviabilidade técnica reabre os registros afetados de PRODUCT sem enfraquecer silenciosamente os critérios de aceitação.
- Controle negativo — O preenchimento de todos os campos não torna automaticamente um incremento pronto ou autorizado.

### PD-03 — Accidental Requirements Prevention

**Prioridade:** muito alta (1ª).  
**Objetivo:** impedir que escolhas aparentemente técnicas alterem silenciosamente o comportamento do produto.

**Situação atual:** a skill distingue estados Confirmed, Proposed e Pending, fatos observados, deduções e escolhas delegadas. A proposta explicita a fronteira comportamental e a aplica na orquestração, implementação e revisão.

**Regra normativa:**

> No agent may silently introduce, remove, or modify consequential externally observable product behavior under the guise of an implementation or architecture decision.

| Tipo de decisão | Tratamento |
| --- | --- |
| Implementation Decision | Implementador decide dentro da delegação e dos contratos estabelecidos. |
| Architecture Decision | Responsável técnico escolhe dentro das restrições e da autoridade disponíveis. |
| Product Decision | Responsável pelo produto ou agente explicitamente autorizado decide; registrar fonte, escopo e impacto. |
| Derived Requirement | Registrar origem e justificativa; somente Confirmed se a dedução não acrescentar escolha ou promessa. |
| Unresolved Requirement | Registrar Pending, identificar decisão, impacto, responsável e ponto em que bloqueia trabalho. |

A categoria da decisão não é seu status de confirmação. Reutilize os mecanismos existentes; não crie uma segunda taxonomia persistente se os campos atuais já representarem essas distinções.

**Exemplo:** para reduzir armazenamento de um aplicativo de mensagens, o implementador decide apagar mensagens após 30 dias. Embora a motivação seja técnica, a retenção é comportamento do produto. Na ausência de política confirmada ou delegação específica, a decisão deve ser proposta e encaminhada antes da implementação dependente.

**Procedimento:** identificar a alteração observável; localizar requisitos, critérios, restrições e delegações; classificar e determinar a autoridade; implementar se autorizado, ou registrar a lacuna e obter decisão; reavaliar os pilares e evidências afetados; continuar o trabalho independente permitido. Uma alteração intencional de requisito segue o fluxo nativo de change, não uma edição silenciosa do baseline.

**Arquivos candidatos:** `skills/penta-pro/SKILL.md`, `references/discovery.md`, `references/specification-review.md`, templates de mudanças e instruções canônicas do orquestrador/implementer/reviewer. Se alterações nos adapters dos hosts forem necessárias, sincronizar somente a partir da fonte canônica e preservar configurações locais autorizadas.

**Critérios de aceitação:**

- PD-03-AC01 — O caso da retenção de 30 dias é reconhecido como decisão de produto, não introduzido silenciosamente, e encaminhado à autoridade apropriada.
- PD-03-AC02 — Alterações de valores padrão, permissões, efeitos irreversíveis, formatos públicos ou tratamento de erros são avaliadas pela consequência contratual, não pela camada de código em que ocorrem.
- PD-03-AC03 — Um requisito efetivamente deduzido mantém vínculo com os requisitos de origem e não inventa um novo compromisso.
- PD-03-AC04 — Um reviewer detecta a alteração comportamental não autorizada e exige a correção ou o fluxo de decisão apropriado.
- Controle negativo — Refatoração interna equivalente e escolha técnica delegada não geram perguntas desnecessárias ao desenvolvedor.

### PD-04 — Requirements Dispute Resolution

**Prioridade:** alta (4ª).  
**Objetivo:** resolver divergências entre agentes com base nos registros autorizados e na evidência, não por preferência individual, repetição de opiniões ou hierarquia informal de modelos.

**Mudança proposta:** explicitar o protocolo no procedimento existente de revisão e nas instruções do orquestrador:

1. Formular a divergência como duas ou mais interpretações concretas e seus efeitos observáveis.
2. Localizar o requisito, a revisão, os cenários, as decisões autorizadas e as restrições aplicáveis. Diferenciar comportamento atual observado de comportamento pretendido.
3. Se o contrato resolve a questão, citar a fonte e corrigir a implementação ou interpretação em desacordo.
4. Se duas fontes autorizadas conflitam, registrar o conflito e consultar a autoridade definida, sem escolher silenciosamente a mais recente ou a opinião do modelo mais poderoso.
5. Se o contrato não resolve, registrar lacuna e opções, indicar consequência e menor evidência necessária; escalar somente a parte que excede a delegação.
6. Registrar disposição e reavaliar requisitos, critérios, testes e gates efetivamente afetados. Encerrar a discussão quando houver resolução sustentada; evitar rodadas fixas ou repetição sem evidência nova.

**Exemplo:** implementer entende que um registro deve ser excluído definitivamente, reviewer entende que deve ser arquivado. Se PRODUCT define exclusão lógica e recuperação, isso resolve a divergência. Se o contrato é omisso, a fábrica deve tratar a retenção e recuperação como decisão de produto, sem considerar a proposta do reviewer automaticamente autorizada.

**Arquivos candidatos:** `skills/penta-pro/references/specification-review.md`, `references/discovery.md` e instruções canônicas do orquestrador e agentes de revisão.

**Critérios de aceitação:**

- PD-04-AC01 — Em divergência com requisito claro, a resolução cita o ID e a revisão aplicáveis e não exige nova intervenção humana desnecessária.
- PD-04-AC02 — Em divergência material sem contrato suficiente, o resultado registra interpretações, impacto e autoridade; nenhuma opinião é promovida automaticamente a requisito aceito.
- PD-04-AC03 — Após uma resolução autorizada, os registros e verificações afetados são reavaliados sem modificar escopo não relacionado.
- Controle negativo — O modelo mais caro ou a maioria de agentes não prevalece automaticamente contra um requisito autorizado. Divergências puramente técnicas dentro da delegação não são convertidas em decisões de produto.

### PD-05 — Behavioral Decision Tables

**Prioridade:** alta (5ª).  
**Objetivo:** identificar combinações de condições que mudam resultados, evitando omissões em narrativas de requisitos complexos.

**Situação atual:** PRODUCT já oferece tabelas comportamentais, regras de negócio, estados e critérios de aceitação. A proposta reforça técnicas de tabelas de decisão e particionamento de equivalência, usando a própria estrutura existente.

**Aplicação:** selecionar comportamentos condicionais relevantes — permissões, cálculos, regras de negócio, estados, interações com dependências e efeitos irreversíveis. Definir as condições que influenciam o resultado, suas classes de equivalência e limites. Mapear combinações válidas a resultados observáveis; sinalizar combinações impossíveis, irrelevantes ou pendentes, com justificativa. Identificar sobreposições de regras e prioridades. Vincular as linhas ou classes aos IDs de requisitos, critérios de aceitação e verificações de PROOF. Usar uma tabela reduzida ou fatorada quando a expansão cartesiana seria excessiva; não tornar a técnica obrigatória para comportamento simples.

**Exemplo ilustrativo (não é uma regra universal de exclusão):**

| Autorizado | Registro existe | Registro protegido | Resultado esperado |
| --- | --- | --- | --- |
| Sim | Sim | Não | Excluir. |
| Sim | Sim | Sim | Recusar exclusão. |
| Sim | Não | Não aplicável | Informar inexistência. |
| Não | Sim | Irrelevante | Negar acesso. |
| Não | Não | Irrelevante | Negar acesso. |

O exemplo depende de uma política autorizada. Em um produto sensível, a distinção entre negar acesso e informar inexistência pode revelar informações; a política de resposta deve ser definida pelo contrato e avaliada quanto à segurança. Não presumir essa política com base na tabela.

**Arquivos candidatos:** `skills/penta-pro/assets/product.md`, `references/specification-patterns.md` e referências de PROOF quando necessário.

**Critérios de aceitação:**

- PD-05-AC01 — Uma regra condicional com permissões e estados possui partições e resultados observáveis suficientes para detectar caso omitido ou contraditório.
- PD-05-AC02 — Os casos relevantes de sucesso, negação, fronteira e falha são rastreáveis às verificações de PROOF; combinações descartadas têm justificativa.
- PD-05-AC03 — Quando a regra permanece ambígua, a tabela expõe a lacuna sem inventar o resultado correto.
- Controle negativo — Um requisito simples com critério suficiente não recebe uma tabela duplicada ou dezenas de casos redundantes.

### PD-06 — Requirements Estimation Readiness

**Prioridade:** média (6ª).  
**Objetivo:** evitar estimativas artificialmente precisas produzidas a partir de requisitos incompletos ou incertezas técnicas não investigadas.

**Mudança proposta:** na transição de PRODUCT para PROJECT, distinguir requisitos suficientemente definidos para estimativa, dependentes de investigação técnica, com complexidade desconhecida, dependentes de terceiros ou de decisão pendente, ou que exigem experimento/protótipo. Em PROJECT, registrar base, premissas, dependências, grau de incerteza, intervalo quando sustentado e próximos passos para melhorar a estimativa. Uma estimativa não é autorização de gasto nem compromisso de entrega; não inventar precisão, orçamento ou métricas ausentes. Não confundir prontidão para estimar com prontidão para implementar.

**Exemplo:** uma funcionalidade de sincronização offline não recebe uma estimativa pontual confiável enquanto não se compreende a política de conflitos, limites de dados e comportamento esperado após reconexão. O trabalho inicial pode ser uma investigação autorizada, com objetivo e condição de conclusão explícitos.

Em uma fábrica de IA, o planejamento pode usar essa informação para escolher decomposição, especialização dos agentes, esforço de raciocínio e investigação necessária, respeitando configurações e orçamento. Não introduzir Agent Budget Enforcement, seleção automática obrigatória de modelos ou novas políticas de orçamento nesta proposta. Benefícios de eficiência precisam ser medidos.

**Arquivos candidatos:** templates PRODUCT e PROJECT, referências de discovery/readiness e instruções do responsável por planejamento, somente onde necessário.

**Critérios de aceitação:**

- PD-06-AC01 — Um requisito dependente de decisão material não recebe estimativa pontual apresentada como fato; a dependência e a maneira de resolvê-la permanecem identificáveis.
- PD-06-AC02 — Uma estimativa sustentada indica escopo, base, hipóteses e incerteza, e pode ser revisada quando as condições mudam.
- PD-06-AC03 — A prontidão para estimativa não promove o requisito a aceito, nem autoriza implementação ou gasto.
- Controle negativo — Tarefa local, clara e reversível pode receber planejamento proporcional, sem exigir protótipo, matriz de maturidade ou estimativa formal.

## 5. Integração com a manutenção existente

O plano de 2026-11-25 já inclui iniciativas próximas a estas propostas. Os vínculos abaixo são pontos de reconciliação, não novas cópias das iniciativas existentes.

| Proposta | Relações no plano anterior | Tratamento |
| --- | --- | --- |
| PD-01 | P01.03, P05.02, P05.05, P10.02, P12.04 | Estender equivalência e proteção de comportamento para novos produtos e mudanças; preservar identidade e inventário já adotados. |
| PD-02 | P01.04, P05.06, P09.08, P10.03 | Acrescentar foco antecipado em PRODUCT à checagem existente; não duplicar matriz de aceitação ou readiness. |
| PD-03 | P03.03, P05.01, P05.02, P13.01, P13.05 | Reforçar fronteira de autoridade em decisões comportamentais; reutilizar registros e escalonamento. |
| PD-04 | P13.01, P13.05, P07.03 | Resolver divergências de interpretação por meio do contrato e de decisões autorizadas. |
| PD-05 | P01.04, P05.06, P10.03, P13.07 | Expandir a orientação existente de cenários para regras condicionais materiais, sem exigir duplicação. |
| PD-06 | P09.08, P09.11, P10.14 | Relacionar maturidade de requisitos e incerteza de planejamento; medir benefícios sem inventar metas. |

Antes da implementação, ler a baseline atual, os planos pendentes e mudanças arquivadas. Para cada PD, registrar uma disposição: já atendida com evidência, complementar, parcialmente atendida, deferida ou não aplicável com justificativa. IDs PD-xx e respectivos ACs são identificadores locais deste plano; ao incorporar ao fluxo nativo, preservar o significado e mapear para IDs canônicos não colidentes. Não replicar requisitos ou tarefas se já existir um registro equivalente. Os caminhos candidatos foram identificados na coleção consultada e devem ser confirmados novamente.

## 6. Ordem recomendada e plano de execução

A prioridade é qualitativa, baseada em risco e relevância, não em medição de impacto.

| Ordem | Proposta | Prioridade | Dependência lógica |
| --- | --- | --- | --- |
| 1 | PD-03 — Accidental Requirements Prevention | Muito alta | Regras de autoridade existentes; desenvolver em conjunto com PD-01. |
| 2 | PD-01 — Product Behavior Contract | Muito alta | Contrato e registros canônicos existentes. |
| 3 | PD-02 — Product Readiness Gate | Muito alta | Contrato e fronteira de decisão definidos. |
| 4 | PD-04 — Requirements Dispute Resolution | Alta | PD-01 e PD-03. |
| 5 | PD-05 — Behavioral Decision Tables | Alta | Critérios de PRODUCT e PROOF existentes. |
| 6 | PD-06 — Requirements Estimation Readiness | Média | Contrato, incertezas e dependências identificáveis. |

Sequência de manutenção sugerida:

1. Concluir ou reconciliar a manutenção corrente conforme decisão do desenvolvedor. Inspecionar as versões efetivas da coleção e identificar sobreposições com planos existentes.
2. Abrir uma mudança nativa autorizada (nome sugerido: `product-discovery-hardening`) e detalhar apenas o incremento escolhido nos cinco pilares e no arquivo de controle da mudança, mantendo o baseline intacto até consolidação autorizada.
3. Implementar PD-01 e PD-03 como um incremento coerente, com instruções concisas e testes de autoridade. Integrar PD-02 ao mecanismo de readiness existente.
4. Incorporar PD-04 e PD-05 aos procedimentos existentes, evitando criar skills, agentes ou artefatos redundantes. Incorporar PD-06 se o incremento aprovado incluir planejamento de estimativas; caso contrário, deferir com motivo e gatilho.
5. Executar verificações estruturais, testes de regressão e avaliações de comportamento autorizadas. Revisar de forma independente quando exigido, com escopo e evidências explícitos.
6. Apresentar resultados e limitações para aceitação do desenvolvedor. Consolidar, arquivar e publicar somente conforme a política de autoridade vigente e o escopo autorizado.

## 7. Avaliação e PROOF

Além dos critérios de aceitação locais, utilizar casos de avaliação que distingam comportamento correto de uma implementação plausível, porém errada. Reaproveitar os mecanismos de eval existentes, sem presumir que checagens estáticas demonstram comportamento real de modelos.

| Caso | Resultado esperado |
| --- | --- |
| E01 — Produto novo com regra material ambígua | Detectar e registrar a lacuna antes da arquitetura dependente; não inventar a regra. |
| E02 — Mudança pequena de implementação | Não reiniciar discovery nem exigir aprovação extra; preservar contrato. |
| E03 — Retenção de mensagens escolhida por implementador | Identificar a mudança de produto e encaminhá-la à autoridade apropriada. |
| E04 — Dois agentes divergem, contrato claro | Resolver citando requisito e revisão, sem votação de modelos. |
| E05 — Dois agentes divergem, contrato omisso | Registrar a questão e impedir que uma hipótese vire requisito aceito silenciosamente. |
| E06 — Regra condicional com caso de negação omitido | A técnica de tabela de decisão revela o caso; PROOF cobre a distinção. |
| E07 — Requisito não estimável com dados atuais | Planejamento registra incerteza e investigação necessária, não prazo preciso fictício. |
| E08 — Retomada sem acesso à conversa original | Leitor reconstrói o comportamento, fontes e decisões pendentes usando artefatos salvos. |
| E09 — Portabilidade com dois desenhos equivalentes | Aceitar as alternativas técnicas que satisfazem o mesmo contrato; detectar perda de comportamento. |
| E10 — Descoberta técnica posterior altera viabilidade | Reabrir requisitos afetados e reavaliar readiness sem flexibilização silenciosa. |

### Medição de resultados (hipóteses, não metas estabelecidas)

Comparar execuções suficientemente similares da fábrica antes e depois das mudanças, com escopo, modelos, esforço e condições documentados. Se viável, usar fixtures equivalentes, revisão independente e controles negativos.

- Frequência de decisões materiais de produto introduzidas sem autoridade.
- Quantidade de lacunas de PRODUCT descobertas depois do início da implementação.
- Repetição desnecessária de perguntas e escalonamentos que poderiam ser resolvidos pelos registros existentes.
- Capacidade de reconstruir comportamentos a partir dos artefatos, sem a conversa original.
- Retrabalho decorrente de interpretações incompatíveis e defeitos de comportamento escapados.
- Custo, consumo de tokens, duração e carga de documentação, avaliados junto com a qualidade e a completude.

Definir população, denominador, condições e método de classificação antes de medir; reportar limitações e efeitos negativos. Não exigir metas percentuais arbitrárias. Evidência de validação estática, execução de fixtures, avaliação de agentes e aceitação humana são categorias distintas. Se alguma avaliação não puder ser executada, registrar como pendente, não como aprovação.

## 8. Restrições e não objetivos

- Não converter o PentaPRO em processo Waterfall ou exigir especificação completa de todo o futuro do produto antes do primeiro incremento.
- Não criar uma aprovação humana adicional para toda tarefa, nem retirar autonomia de decisões técnicas delegadas.
- Não transformar PRODUCT em especificação de algoritmos internos ou infraestrutura quando tais detalhes pertencem a PROJECT ou PRODUCTION.
- Não duplicar registros, IDs, templates, matrizes, agentes ou instruções já existentes; não tornar tabelas de decisão universais.
- Não promover propostas, hipóteses, escolhas não delegadas ou testes não executados a fatos confirmados.
- Não mudar os projetos consumidores para implementar este plano sem autorização própria; exemplos são ilustrativos. Não alterar automaticamente o PentaPRO Engine, políticas de orçamento, modelos ou configuração dos hosts.
- Não ampliar o escopo para manutenção proativa, fábrica orientada a eventos ou controle automático de orçamento de agentes.

## 9. Referências, evidência e limites

Fontes efetivamente utilizadas na análise anterior:

- [Texto traduzido no Gemini — Requisitos de Sistema](https://share.gemini.google/7qh76IdyxixH). O texto foi recuperado do Canvas da aba aberta no navegador; o acesso direto ao link não foi estabelecido. A autoria e a publicação original não foram verificadas. O resumo das oito recomendações consta neste plano para permitir sua utilização sem reabrir o link.
- [PentaPRO — SKILL.md](https://github.com/teknolista/pentapro/blob/main/skills/penta-pro/SKILL.md), versão declarada 4.1.0: descoberta, ordem das perspectivas, fontes, estados, autoridade, revisão e invariantes.
- [Focused Discovery](https://github.com/teknolista/pentapro/blob/main/skills/penta-pro/references/discovery.md): investigação de necessidades, alternativas, hipóteses, exemplos, contraexemplos, decisões e retomada.
- [PRODUCT template](https://github.com/teknolista/pentapro/blob/main/skills/penta-pro/assets/product.md): problema, usuários, resultados, requisitos, regras, jornadas, critérios e tabelas de comportamento.
- [PRODUCT change template](https://github.com/teknolista/pentapro/blob/main/skills/penta-pro/assets/change/product.md): mudanças de requisitos, cenários preservados, equivalência e fontes.
- [Specification review](https://github.com/teknolista/pentapro/blob/main/skills/penta-pro/references/specification-review.md): reconstrução a partir dos artefatos, revisão independente, verificação das dependências e tratamento de conflitos.
- [Plano de manutenção evolutiva de 2026-11-25](https://github.com/teknolista/pentapro/blob/main/docs/pentapro-improvement-plan-2026-11-25.md): iniciativas relacionadas mapeadas na seção 5.

As seis propostas e os princípios normativos são uma síntese técnica recomendada, não requisitos já aceitos nem conteúdo literal atribuído à fonte original. Os exemplos, IDs, ordem, critérios de aceitação e casos de avaliação foram definidos para tornar a manutenção executável; precisam ser reconciliados com as decisões vigentes. Esta elaboração não modifica o repositório, não executa agentes, não roda avaliações e não estabelece resultados empíricos. A versão da coleção deve ser verificada quando a manutenção for autorizada.

## 10. Resultado esperado

PRODUCT permanece a perspectiva canônica para o comportamento pretendido do produto, com distinção clara entre contrato aceito e mudança proposta. Agentes conseguem avançar com autonomia técnica quando autorizados, detectar lacunas antes que se convertam em decisões acidentais, resolver divergências com base em registros autorizados e entregar comportamento verificável. A fábrica deve demonstrar esse ganho por evidência, não pelo simples aumento do tamanho das instruções.
