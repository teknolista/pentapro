# PentaPRO — Proposta de manutenção evolutiva de agentes, skills e Engine

> Historical planning or review snapshot. Prompt logging, the permanent manifesto and related setup assets were removed in Setup PentaPRO 2.6.0; references below describe the planning context.

**Data:** 2026-11-27  
**Status:** proposta para análise e implementação futura; não executada  
**Destino:** mantenedor e Codex, no repositório [teknolista/pentapro](https://github.com/teknolista/pentapro) e no projeto do PentaPRO Engine  
**Escopo:** coleção de skills, perfis dos agentes, orquestração, avaliações e integração com o Engine em Rust  
**Idioma:** relatório em português; instruções, código, especificações e demais artefatos mantidos do PentaPRO em inglês, conforme política do projeto.

## 1. Resumo executivo

Esta proposta consolida duas análises sobre os artigos do TabNews *Especialistas sem Fragmentação* e *Não brigue com o modelo*, confrontando suas ideias com documentação da OpenAI, o padrão Agent Skills, as avaliações anteriores do PentaPRO e os planos de evolução existentes.

A recomendação é combinar duas linhas de evolução:

1. **Capability-first orchestration:** selecionar primeiro as capacidades requeridas pela tarefa, depois o executor apropriado, conservando contexto quando possível e delegando quando houver necessidade real ou obrigação do processo.
2. **Knowledge-preserving skill optimization:** diminuir o contexto desnecessariamente processado, sem diminuir a inteligência acumulada nas skills, usando instruções orientadas a resultados, referências sob demanda e controles executáveis.

O PentaPRO Engine será o terceiro elemento dessa evolução: assumir operações objetivas e repetitivas, com contratos verificáveis, sem substituir o julgamento técnico dos modelos nem tomar decisões que exijam autorização humana.

A meta é melhorar a qualidade e completude do software, a continuidade das execuções, a autonomia dentro da autoridade concedida e a eficiência de tempo e tokens. Não se propõe transformar a fábrica em um sistema exclusivamente monoagente, suprimir revisões independentes, reduzir arbitrariamente o tamanho das skills ou criar uma segunda arquitetura de orquestração.

> **Maximum available knowledge. Minimum necessary context. Appropriate model autonomy. Deterministic enforcement where feasible. No regression in mandatory quality or safety criteria.**

## 2. Fundamentação e limites da evidência

### 2.1. Especialização sem fragmentação

O artigo de ThinkIac [R01] questiona a divisão automática de toda atividade especializada em agentes autônomos. Propõe continuidade de contexto, seleção dinâmica de capacidades e uso de especialistas como contribuição ao agente principal. A delegação permanece útil quando o trabalho pode ser separado ou precisa de avaliação independente.

Aplicação: uma necessidade de conhecimento sobre segurança, interfaces ou contratos não exige necessariamente outro agente. O executor corrente pode carregar a skill pertinente. O custo de delegar inclui transferência de contexto, latência, reconciliação e risco de interpretações divergentes. A alternativa também possui custos: crescimento do contexto, vieses e menor paralelismo.

O artigo é uma hipótese arquitetural, não um experimento controlado de economia de tokens. O PentaPRO deve testar a hipótese, não adotá-la como prova.

### 2.2. Instruções que trabalham a favor do modelo

O artigo de kenimo49 [R02] relata uma experiência de simplificação de uma skill de revisão, de 340 para 78 linhas, e defende melhorar ferramentas, objetivos e ambiente em lugar de acumular regras defensivas. Reconhece limites em produção, compliance e modelos menores. A experiência não estabelece um limite universal de tamanho ou proporção de proibições. O número de 150% citado no título é uma alegação de produtividade atribuída à Anthropic; não é um resultado controlado que demonstre o efeito da compressão de skills.

Aplicação: investigar causas de falhas antes de acrescentar regras; separar conhecimento de instrução comportamental; preservar restrições reais; converter procedimentos repetitivos em mecanismos verificáveis. Não adotar 20% de instruções imperativas, 78 linhas ou qualquer percentual de redução como meta.

### 2.3. Compatibilidade com OpenAI e Agent Skills

A OpenAI [R03–R07] recomenda descrições de ativação precisas, leitura contextual de recursos, atualização de AGENTS.md, adaptação ao modelo e avaliações observáveis. O documento sobre GPT-6 Astra destaca que prescrições úteis para outros modelos podem ser contraproducentes para esse modelo. Isso não demonstra que toda instrução longa seja ruim nem que Terra, Sol, Luna e Astra respondam da mesma forma. O padrão Agent Skills [R08] admite instruções, scripts, referências e assets; a organização em camadas é compatível com a portabilidade da coleção.

A OpenAI também recomenda usar avaliações para decidir a complexidade multiagente, em vez de multiplicar componentes a priori [R06]. As práticas são orientações gerais; a validação local com os modelos e hosts efetivamente usados continua obrigatória para mudanças materiais.

### 2.4. Evidência já existente no PentaPRO

O arquivo `evals/RESULTS.md` [R13] registra comparações de 09/11/2026 nas quais alterações combinadas de roteamento e orientação HTTP produziram:

| Caso | Entrada anterior | Entrada candidata | Redução aproximada |
|---|---:|---:|---:|
| GPT-6.1 Sol, SDD | 113.689 | 70.633 | 37,9% |
| GPT-6.1 Sol, sem SDD | 97.797 | 70.747 | 27,7% |
| GPT-6 Astra, SDD | 99.670 | 72.530 | 27,2% |

As 16 implementações passaram nos três testes de aceitação da fixture; regressões geradas distinguiram os defeitos semeados da implementação corrigida. Os números do Sol são medianas de três tentativas por braço instalado, e os do Astra são uma tentativa por braço. São tokens cumulativos de entrada, inclusive cache, não faturamento. Tempo de execução apresentou resultados mistos. A fixture foi sintética, sequencial e em memória, e o isolamento de leitura do avaliador não estava estabelecido nesses primeiros ensaios. Não é evidência de eficácia universal nem de que a redução de texto isoladamente causou a economia.

O plano de 25/11/2026 [R14] registra 52 invocações em dois fluxos do ChuteGo: 8 de especificação, 20 de implementação, 12 de verificação, 10 de revisão e 2 de publicação. Foram registrados 45 resultados concluídos, 4 interrompidos, 1 falha por limite de uso e 2 desconhecidos. Esses dados motivam estudar coordenação e resumption, mas não demonstram desperdício nem medem tokens. ChuteGo e ChuteGPT são casos históricos somente para leitura.

## 3. Baseline e restrições de evolução

A inspeção anterior encontrou `agent-instructions` 1.2.0 (20 linhas), `software-factory` 1.3.1 (37 linhas) e `penta-pro` 4.1.0 (123 linhas). São snapshots consultados em 27/11, não metas de tamanho nem garantia de que estarão atuais ao executar este plano. A coleção então documentava 26 skills. O Codex deve reconciliar versão, branch, catálogo, perfis e estado real antes de editar.

O PentaPRO já possui progressive disclosure, proprietários canônicos, roles delimitados, registro de invocações, execução por evidências, PDSA e critérios de recuperação. Portanto, esta manutenção deve **refinar e consolidar**, não reimplementar o que existe.

### 3.1. Invariantes não negociáveis

- Preservar os cinco pilares: PRODUCT, PROJECT, PRODUCTION, PROOF e PROCESS, seus IDs e fontes canônicas; alterações aceitas consolidam-se antes do arquivamento conforme política aplicável.
- Preservar o orquestrador principal e os seis papéis especializados existentes, seus modelos/esforços configurados e os pontos obrigatórios de revisão e verificação. Confirmar seus identificadores no snapshot atual.
- No fluxo oficial da fábrica, não substituir uma invocação obrigatória por execução direta para economizar tokens; não confundir revisão própria com independente. Se o host não suportar uma exigência, registrar a limitação e manter o gate pendente.
- Respeitar a profundidade solicitada (exploração, vibe coding, SDD, fábrica completa), sem promover uma tarefa simples a uma fábrica inteira nem inventar modos concorrentes.
- Preservar a regra de registro de prompts em `./AGENTS.log`, o manifesto, as instruções permanentes e as fronteiras de autoridade vigentes. Se houver conflito de documentação, resolver com o mantenedor e não contornar a política.
- Manter a aprovação do resultado e as permissões de efeitos externos; commit, push, merge, deploy, release e operações destrutivas obedecem às autorizações reais. Não acrescentar aprovações para decisões rotineiras já autorizadas.
- Não criar agentes permanentes de supervisão, segunda memória, segunda fonte de verdade, segundo ledger ou orquestrador externo concorrente. Não alterar configurações globais ou instalações consumidoras sem autorização específica.
- Evidência de execução não é evidência automática de correção; aprovação de risco não transforma premissa não verificada em fato.
- Preservar a portabilidade das skills sem o Engine, salvo dependência explicitamente aprovada e declarada. Ausência de recurso obrigatório deve ser relatada, não mascarada.

## 4. Arquitetura alvo: cooperação entre capacidades, executores e Engine

Nome descritivo opcional: **Adaptive Capability-Driven Orchestration (ACDO)**. Trata-se de nomenclatura proposta, não de um padrão formal nem de um novo componente que precise existir.

```mermaid
flowchart TD
    U[Developer intent and authority] --> O[Principal orchestrator]
    O --> C[Select relevant capabilities and workflow requirements]
    C --> D{Executor decision}
    D -->|Direct permitted| X[Current executor + relevant skills]
    D -->|Required or justified delegation| A[Existing specialist roles]
    X --> I[Orchestrator integrates results]
    A --> I
    I --> G[Applicable evidence and quality gates]
    G -->|Repair required| O
    G -->|Accepted and authorized| S[Closure and delivery]
    E[PentaPRO Engine: deterministic services] <--> O
    E <--> G
    K[Canonical skills, references and project records] --> C
    K --> X
    K --> A
```

O Engine fornece serviços e estado ao longo do fluxo; o diagrama não implica que ele deva ser um supervisor autônomo. A decisão semântica e a integração pertencem ao orquestrador. O modelo deve continuar responsável pela compreensão de objetivos, arquitetura, programação, interpretação de falhas, julgamento de risco e avaliação semântica. O Engine determina propriedades formalizáveis a partir de entradas explícitas e retorna evidências ou limitações.

| Elemento | Responsabilidade primária | Limite |
|---|---|---|
| Skill | Conhecimento, metodologia, critérios, recursos, orientação especializada | Não amplia autoridade; não substitui evidência |
| Orquestrador | Objetivo, contexto, decisões, roteamento, continuidade, integração | Não pode dispensar gates ou falsificar independência |
| Agente especialista | Trabalho delimitado, conhecimento aplicado, revisão/execução conforme papel | Escopo e permissões reais; não escreve ledger compartilhado por conta própria |
| Engine | Validação objetiva, estado, registros, identidades, operações reprodutíveis | Não infere aprovação ou verdade semântica; não concede permissões |
| Desenvolvedor | Objetivos, decisões consequenciais, aceitação e autoridade externa | Não deve ser convocado para cada escolha rotineira |

## 5. Backlog A — atuação dos agentes e orquestração

Prioridades: **P0** = requisito de proteção/primeiro piloto; **P1** = melhoria posterior de baixo risco relativo; **P2** = mecanismo experimental, condicionado a evidência. Cada item é proposta, não autorização de alteração. Reutilizar IDs do plano anterior onde houver sobreposição; os IDs A/K/E/V são apenas localizadores deste relatório.

| ID | Prioridade | Proposta | Critério de aceitação |
|---|---|---|---|
| A01 | P0 | Capability-first: escolher capacidade e depois executor, considerando obrigação do fluxo e autoridade. | Tarefa localizada não despacha agente opcional sem justificativa; fábrica oficial conserva roles obrigatórios. |
| A02 | P1 | Roteamento dinâmico: reavaliar capacidades em descobertas materiais, mudança de contrato, risco ou ambiente. | Caso misto ativa orientações pertinentes sem reiniciar a tarefa ou carregar catálogo inteiro. |
| A03 | P0 | Política explícita de delegação proporcional, sem nova classificação obrigatória a cada turno. | Cenários obrigatórios, opcionais, host indisponível e escopo explícito têm comportamento verificável. |
| A04 | P1 | Afinidade de contexto: manter executor para atividades fortemente acopladas. | Correção iterativa reutiliza contexto quando possível, sem comprometer avaliação independente. |
| A05 | P1 | Profundidade adaptativa: respeitar exploração, manutenção direta, SDD e fábrica conforme contrato existente. | Pequena mudança não dispara processo desproporcional; mudança crítica pequena conserva controles necessários. |
| A06 | P1 | Gerenciar orçamento e custo de coordenação: pacotes compactos, fatos verificados reutilizados e limites de tentativas. | Não reler histórico integral por padrão; dependências e critérios continuam presentes; reportar uso desconhecido como desconhecido. |
| A07 | P1 | Continuidade do responsável pela tarefa: retomar implementador existente quando host e política permitirem. | Retomada reconcilia estado, snapshot, alterações e verificações; fallback explícito quando contexto não estiver disponível. |
| A08 | P2 | Catálogo estruturado de capacidades, derivado dos proprietários existentes. | Metadados e roteamento não divergem; não cria novo agente ou catálogo canônico paralelo. |
| A09 | P2 | Sugestões de capacidades por eventos objetivos, com interpretação contextual pelo orquestrador. | Falha de teste/alteração de API sugere capacidade sem executar ação não autorizada; eventos duplicados não criam ciclos. |
| A10 | P0 | Avaliar eficácia de orquestração via PDSA, com comparação de qualidade, completude e eficiência. | Dados reproduzíveis, controles negativos, limitações e decisão de adoção registrada. |

### 5.1. Política de decisão do executor

Aplicar nesta ordem, usando os contratos reais do fluxo:

1. Identificar objetivo, escopo, autoridade, critérios e dependências; verificar se o workflow exige um papel específico, contexto independente, configuração de modelo ou isolamento.
2. Se houver exigência, respeitá-la. Se o host não oferecer a capacidade, registrar a lacuna, executar somente trabalho seguro autorizado e não declarar o gate satisfeito.
3. Quando a decisão for opcional, comparar afinidade de contexto, ganho de paralelismo, custo de handoff, especialização, risco e capacidade real do host. Preferir execução direta quando não houver benefício material da delegação.
4. Para delegação, enviar pacote compacto com objetivo, escopo de leitura/escrita, autoridade, contrato e IDs relevantes, snapshot, fatos verificados, checks, resultado esperado, stop condition e invocation ID quando aplicável. Integrar resultados e conferir evidências.
5. Reavaliar somente diante de mudança material; evitar classificação redundante e repetição de trabalho. Registrar decisões materiais usando o run existente, sem exigir um novo registro por simples ativação de skill.

| Situação | Estratégia |
|---|---|
| Edição pequena, localizada e de baixo risco | Direta, com checks pertinentes |
| Especialização técnica pontual | Executor atual + skill relevante |
| Correção ligada a implementação recente | Mesmo contexto, quando disponível |
| Pesquisa isolável ou tarefas independentes | Delegação seletiva/paralela se vantajosa |
| Revisão/verificação obrigatória | Papel obrigatório e contexto independente conforme contrato |
| Modelo diferente exigido por configuração | Usar mecanismo real do host; não fingir troca de modelo |
| Isolamento de escrita necessário | Delegação apenas com fronteira efetiva; não confundir instrução read-only com sandbox |
| Mudança extensa | Dividir em slices com interfaces estabilizadas e escrita não sobreposta |
| Conflito de contrato, efeito incerto ou orçamento esgotado | Reconciliar, persistir e bloquear somente dependências afetadas |

### 5.2. Exemplo de evolução contextual

Uma mudança Android exige avaliar interface, investigar falha e corrigir um problema de autorização. O executor autorizado consulta `ui-design-android`, depois a orientação de diagnóstico e a de segurança nos pontos relevantes. A necessidade de uma nova skill não obriga um novo agente. No fluxo oficial, especificação, implementação, verificação, revisão e publicação continuam obedecendo aos papéis exigidos. Uma verificação independente deve receber snapshot fixo, critérios e evidências necessárias, não a totalidade do raciocínio do implementador.

### 5.3. Continuidade e handoff

Evitar recomeçar do zero em correções pequenas. Quando o host permitir retomar o contexto existente, confirmar se o snapshot e a autoridade permanecem válidos. Quando não permitir, reconstruir a partir dos artefatos canônicos e do último checkpoint, não de uma transcrição completa. Preservar decisões, dependências, testes já executados e limitações. Mudanças relevantes invalidam apenas evidências afetadas conforme contrato. Nunca repetir push, commit ou archive incerto sem reconciliar efeitos reais.

## 6. Backlog K — otimização de skills com preservação de conhecimento

**Knowledge-Preserving Skill Refactoring** é a abordagem proposta. Seu objetivo não é diminuir o número de arquivos ou linhas, e sim diminuir a informação irrelevante carregada por execução e melhorar o aproveitamento da inteligência existente.

| ID | Prioridade | Proposta | Critério de aceitação |
|---|---|---|---|
| K01 | P0 | Inventário semântico e baseline Git de cada pacote afetado. | Cada regra/conhecimento crítico tem destino verificável e owner; nenhuma remoção sem justificativa. |
| K02 | P0 | Preservar invariantes, conhecimento próprio, lições e mecanismos anti-racionalização. | Controles críticos permanecem no entrypoint ou são efetivamente garantidos, com testes e fallback. |
| K03 | P1 | Melhorar descrições de ativação e exclusão, priorizando resultado e fronteira do domínio. | Casos positivos, ambíguos, negativos e invocação explícita avaliados. |
| K04 | P1 | Progressive disclosure: referências específicas e condições claras de consulta. | Informação crítica é descoberta e aplicada em cenários relevantes; tarefas simples não carregam referências supérfluas. |
| K05 | P1 | Substituir microgerenciamento por resultados observáveis, preservando procedimentos quando essenciais. | Qualidade e completude iguais ou melhores nos casos selecionados. |
| K06 | P1 | Consolidar duplicações sob um único owner, revisar AGENTS.md e referências cruzadas. | Nenhuma contradição, link quebrado ou perda de funcionamento standalone. |
| K07 | P0 | Tratar causas de falha, não acrescentar regra permanente por incidente isolado. | Cada mudança defensiva tem causa/evidência ou justificativa explícita de risco e teste proporcional. |
| K08 | P1 | Manter coleção canônica para modelos diferentes; complementar detalhes apenas quando demonstrado necessário. | Modelo econômico e modelo de revisão representativos não apresentam regressão obrigatória. |
| K09 | P1 | Migrar operações determinísticas para scripts/Engine, com compatibilidade e paridade. | Não retirar instrução antes de existir mecanismo equivalente, testado, acessível e documentado. |
| K10 | P0 | Avaliar mudanças materiais com procedimento existente de evals. | Decisão baseada em resultados e limitações, não em tamanho de texto. |

### 6.1. Classificação antes de editar

| Classe de conteúdo | Tratamento recomendado |
|---|---|
| Metodologia PentaPRO, decisões, responsabilidades, invariantes | Preservar integralmente em significado, com owner canônico e proteção adequada |
| Conhecimento especializado, atualizado ou raro | Preservar; deslocar para referência contextual se não for necessário em toda execução |
| Lições aprendidas, exemplos de falha e defesa contra racionalizações | Preservar evidência; selecionar por relevância; manter defesa essencial no entrypoint |
| Procedimentos com ordem obrigatória ou dependências de segurança | Preservar ordem e condições; automatizar quando possível |
| Procedimentos rotineiros flexíveis | Reescrever em termos de objetivo e resultado verificável quando isso melhorar comportamento |
| Instruções genéricas duplicadas ou redundantes | Consolidar ou remover somente com análise de impacto |
| Exemplos longos e templates | Recursos sob demanda; preservar exemplos discriminantes, principalmente para modelos econômicos |
| Validação mecânica de arquivos, estado, nomes, links e registros | Executável determinístico quando houver contrato estável |
| Preferências de um host/modelo | Orientação complementar e condicional; não contaminar regras universais |

### 6.2. Camadas de conhecimento

| Camada | Local | Objetivo |
|---|---|---|
| Descoberta | Frontmatter `name` / `description` | Ativação precisa, exclusão de tarefas próximas irrelevantes |
| Orientação | `SKILL.md` | Objetivo, invariantes, decisões, critérios, condições de leitura, falhas e fallback |
| Conhecimento profundo | `references/`, `assets/`, exemplos | Conteúdo especializado preservado e acessível sob demanda |
| Execução | `scripts/`, testes, Engine | Operações reprodutíveis e controles objetivos |
| Avaliação e evolução | `evals/`, registros de manutenção existentes | Demonstrar comportamento e evitar regressões; não carregar histórico em toda tarefa |

Mover uma regra para uma referência só é melhoria quando o executor sabe em que circunstâncias deve consultá-la e o teste demonstra que isso ocorre. Não criar referências genéricas gigantes, links encadeados desnecessários ou cópias paralelas de uma mesma regra. Não obrigar leitura de todos os arquivos antes de qualquer alteração. O limite sugerido pelo padrão e pelo projeto para entrypoints é orientação de organização, não critério de exclusão de conhecimento.

### 6.3. Método de refatoração sem perda de inteligência

1. Fixar a revisão original e localizar todos os consumidores: agentes, skills, templates, scripts, exemplos, catálogos, plugin, documentação e avaliações.
2. Identificar unidades semânticas (conhecimento, condição, decisão, garantia, evidência ou fallback), não somente linhas. Marcar criticidade, owner e caso de uso.
3. Criar um mapa temporário de rastreabilidade: `source locator → semantic intent → disposition → destination → verification`. Reutilizar artefatos da mudança, sem novo banco canônico.
4. Propor disposição: manter, reescrever, consolidar, mover para referência, transferir para mecanismo executável ou retirar por redundância demonstrada/obsolescência confirmada.
5. Conferir que restrições, condições, exceções, dependências e exemplos discriminantes continuam representados. Não aceitar remoção apenas por suposta capacidade nativa do modelo.
6. Validar estrutura e executar avaliações representativas com a versão anterior e candidata. Preservar resultados negativos e desconhecidos.
7. Adotar somente melhorias verificadas nos critérios obrigatórios, atualizar versão e consumidores conforme política e registrar riscos residuais.

Exemplo de mapa (ilustrativo, não inventário executado):

| Origem | Intenção | Disposição | Destino | Verificação |
|---|---|---|---|---|
| Regra de não consolidar antes da aceitação | Integridade do baseline | Manter + validar | Owner atual + gate do Engine se disponível | Tentativa sem aprovação é rejeitada |
| Repetição de comandos administrativos | Registro correto | Automatizar | Helper/Engine compatível | Repetição idempotente; erro não vira sucesso |
| Longo exemplo de revisão de segurança | Cobertura de fronteiras | Mover com gatilho explícito | Referência de segurança | Caso com autorização indevida aciona orientação e detecta defeito |
| Exortação genérica repetida | Qualidade de revisão | Consolidar | Critérios observáveis do owner | Revisão compara comportamento real e contrato |

### 6.4. Estilo de instruções

Evitar uma sequência de comandos comportamentais redundantes como `Always inspect every function. Never ignore any error. Always inspect every caller.` Preferir, quando preserva a cobertura pretendida:

```text
Assess the affected behavior against its contract, including relevant error paths,
input boundaries, consumers, and security implications. Support findings with
concrete evidence and report material coverage gaps.
```

Preservar instruções imperativas para invariantes genuínas:

```text
Preserve stable requirement identifiers.
Do not consolidate unaccepted changes into the maintained baseline.
Do not claim verification without observed evidence.
Preserve mandatory independent review and publication authority.
```

Não trocar especificidade técnica necessária por frases vagas como “use best practices”. Modelos econômicos podem precisar de exemplos, condições e procedimentos explícitos; modelos mais fortes também precisam dos fatos e políticas que não podem inferir.

### 6.5. Tratamento de falhas e aprendizado

Ao observar falha, reproduzir ou delimitar evidência; investigar se a causa é conhecimento ausente, instrução ambígua, roteamento, ferramenta indisponível, controle deficiente, limite do modelo, contexto insuficiente ou incidente isolado. Escolher a correção correspondente: referência, reescrita, roteamento, automação, avaliação ou registro para acompanhamento. PDSA deve avaliar a mudança. Uma falha de ambiente não deve virar regra de engenharia generalizada; uma falha crítica pode justificar salvaguarda imediata, com teste e revisão proporcionais.

## 7. Backlog E — PentaPRO Engine em Rust

Este plano pressupõe que o Engine será desenvolvido; **não pressupõe que exista um executável instalado, API estável ou funcionalidades implementadas**. Inspecionar o projeto e sua especificação quando o trabalho for retomado. A nomenclatura abaixo é conceitual, não uma API ou CLI confirmada.

O Engine deve aproveitar o projeto anteriormente proposto para suporte ao fluxo SDD e vibe coding e compatibilidade funcional com OpenSpec. Esta manutenção não substitui a especificação do Engine nem reduz as funcionalidades planejadas. Quando houver diferença entre o fluxo nativo e OpenSpec, preservar contratos aplicáveis e avaliar a compatibilidade no projeto do Engine, sem impor novo schema concorrente.

| ID | Prioridade | Capacidade determinística | Fronteira / aceite |
|---|---|---|---|
| E01 | P0 | Contratos versionados e descoberta de capacidades do Engine | Identificar versão, recurso suportado, incompatibilidade, ausência e fallback; nenhuma API inventada pelo agente. |
| E02 | P1 | Validar estrutura, IDs, links, nomes, campos, paths e referências das especificações | Diagnóstico objetivo com localização e regra; não afirmar completude semântica. |
| E03 | P1 | Gerenciar transições permitidas, estado persistente e prerequisites objetivos | Rejeitar avanço sem fatos requeridos; permitir reparo e resumption; não aprovar conteúdo por existência de arquivo. |
| E04 | P1 | Automatizar registros de run e eventos, IDs e reconciliação de snapshots | Preservar formato/owner canônico; atomicidade, recuperação e idempotência; eventos desconhecidos continuam desconhecidos. |
| E05 | P1 | Calcular fingerprints e validar aplicabilidade de evidência | Evidência vinculada a snapshot/escopo; alterações invalidam o que for afetado; julgamento de relevância pode exigir modelo. |
| E06 | P1 | Pré-checagens e verificações de entrega/arquivamento | Distinguir local, remoto, archive e CI; identificar efeitos incertos; não repetir operação cegamente nem autorizar publicação. |
| E07 | P2 | Metadados de capacidades e seleção candidata por regras explícitas | Derivar do catálogo existente; sugestões explicáveis, sem promover automaticamente execução ou delegação. |
| E08 | P2 | Métricas operacionais e resumo de execução derivados dos registros | Sem segundo ledger, sem estimativa de custo baseada em invocações; separar dados observados e configurados. |
| E09 | P1 | Integrar helpers e testes de regressão | Paridade com comportamento anterior; migração reversível; fallback que não burla gates. |
| E10 | P1 | Validação de empacotamento e drift de artefatos gerados | Verificar consistência de catálogo, perfis, templates e exportações; distinguir fonte e derivados; resultados reproduzíveis. |

### 7.1. O que automatizar e o que manter com os modelos

| Tarefa | Engine | Agente/Desenvolvedor |
|---|---|---|
| Verificar formato de arquivo e integridade de links | Valida | Interpreta impacto e resolve exceções legítimas |
| Verificar se IDs obrigatórios aparecem | Valida presença e consistência | Avalia se requisitos são corretos e completos |
| Executar teste autorizado e registrar resultado | Executa/observa processo | Interpreta cobertura e falhas; não confunde retorno zero com qualidade global |
| Escolher linguagem, arquitetura ou trade-off | Fornece dados | Julgamento técnico e decisão consequencial |
| Determinar necessidade de skill | Sugere a partir de fatos e regras | Resolve intenção, ambiguidade e prioridade |
| Controlar transição de estado | Valida condições codificadas | Avalia condição semântica quando exigida |
| Publicar mudança | Pode realizar operação autorizada conforme contrato futuro | Autoridade vem do desenvolvedor/host; orquestrador confere escopo e evidência |
| Interpretar revisão | Registra identidade, status e snapshot | Revisor independente produz avaliação; orquestrador integra |
| Retomar após falha | Reconcilia fatos observáveis e preserva estado | Decide tratamento de ambiguidades e correção |
| Calcular consumo/custo | Registra dados observados, quando disponíveis | Decide trade-off de qualidade e orçamento; não inventa valores |

### 7.2. Princípios de implementação do Engine

- Usar contratos explícitos de entrada/saída, códigos de erro estáveis, formatos legíveis por máquina e humanos, versão e proveniência. Preferir JSON para integração automatizada quando compatível com formatos existentes.
- Validadores sem efeitos colaterais por padrão. Mutação precisa de operação e escopo explícitos; preservar estado parcial legítimo e fornecer recuperação. Não ampliar permissões através de metadados, configuração ou evento.
- Operações persistentes com identidade, registro de efeitos, estratégia de atomicidade, locking quando aplicável e reconciliação após interrupções. Não assumir que ausência de recibo significa ausência de efeito.
- Respeitar raiz, symlinks, limites de paths, dirty worktree, trabalho não relacionado, segredos e instruções do host. Conteúdo de repositório ou ferramentas é dado não confiável; não executar comandos arbitrários extraídos de metadados.
- Medir performance em Rust com entradas representativas; priorizar corretude e manutenção sobre micro-otimizações sem evidência. Reutilizar parsers, caches e índices somente quando houver justificativa e invalidação correta.
- Preservar helpers e contratos existentes até que substitutos estejam disponíveis, testados e integrados. Não remover fallback manual seguro nem converter indisponibilidade em aprovação fictícia.
- O Engine não precisa fazer uma chamada a modelo para validar uma propriedade determinística. Decisões semânticas continuam com os agentes. Um validador objetivo não substitui testes de comportamento, revisão independente ou aprovação.

### 7.3. Exemplo de contrato conceitual de roteamento

```yaml
# Example only; derive from the actual registry and supported schema.
capability: security-analysis
owner_skill: cybersecurity
signals:
  - authentication-change
  - authorization-change
  - sensitive-data-boundary
execution:
  direct: allowed-when-workflow-permits
  delegation: allowed-when-justified
independent_review: governed-by-existing-workflow-and-project-policy
authority: never-expanded-by-activation
```

A seleção por evento é uma sugestão candidata, não uma autorização. Verificar nomes reais de skills e eventos antes da adoção. Exemplo: falha em teste pode sugerir `diagnose-defect`; mudança de API, `http-api`; pesquisa incerta, `technical-research`; revisão, `peer-review`; publicação autorizada, `git-ship`. Não criar novo dispatch a cada evento nem exigir nova rodada de classificação. Se roteamento estrutural não trouxer ganho comprovado, manter a seleção atual.

### 7.4. Estratégia incremental de integração

1. Inventariar helpers existentes, contratos, testes, dependências e funções planejadas do Engine. Priorizar substituição de lógica realmente duplicada ou custosa.
2. Definir paridade, formato, erro, fallback e invariantes antes de implementar. Reusar a especificação do Engine e a mudança nativa apropriada; não criar fonte canônica paralela neste relatório.
3. Implementar operações objetivas primeiro, começando por uma fatia pequena e verificável, com testes de sucesso e falha; manter rotas existentes disponíveis.
4. Integrar uma skill/role por vez usando descoberta de capacidade. Quando Engine ausente ou incompatível, seguir caminho existente seguro e indicar limitação; gates obrigatórios continuam obrigatórios.
5. Comparar comportamento e evidência de ambos os caminhos. Somente retirar helper duplicado após comprovar paridade, consumidores atualizados e plano de reversão.
6. Considerar catálogo estruturado e eventos depois de validar os fundamentos, sem bloquear a primeira manutenção por uma arquitetura futura ainda não disponível.

## 8. Avaliações, evidências e critérios de promoção

Reutilizar `skills/agent-instructions/references/evaluation.md`, `docs/SKILL-EVALUATION.md`, os cenários e `scripts/run_skill_evals.py` existentes, conferindo interfaces atuais. Não construir um avaliador novo por padrão. O propósito é medir efeitos de mudanças específicas, não certificar toda a coleção com um conjunto pequeno de fixtures.

### 8.1. Plano experimental

- Fixar revisão baseline, versão candidata, modelo e esforço, host, ferramentas, permissões, fixtures, limite de tempo/uso e critérios antes do teste. Usar workspace isolado e avaliador externo quando possível; evitar skills da candidata vazando ao controle. Usar dados sintéticos e não expor repositórios/segredos sem autorização.
- Comparar baseline e candidata com prompts equivalentes, incluindo ativação explícita e implícita separadamente. Um braço sem coleção pode ser útil quando permitido e quando não comprometer a política da fixture. Não remover controles de segurança de projetos reais para testar.
- Separar pilotos: roteamento e delegação; reescrita/movimentação de conhecimento; automação pelo Engine. Quando viável alterar um fator por vez; quando combinado, declarar impossibilidade de atribuição causal isolada.
- Incluir modelo econômico efetivamente usado (por exemplo Terra, se disponível) e modelo de revisão (por exemplo Sol ou outro configurado), sem alterar configurações oficiais das roles. Astra pode servir de braço exploratório autorizado. Não assumir disponibilidade atual dos nomes históricos.
- Começar com validadores offline, testes dos scripts e pequenas fixtures discriminantes. Para ensaios estocásticos, planejar repetições proporcionais ao custo/risco, por exemplo três por braço inicialmente; não interpretar pequena amostra como prova estatística universal. Não lançar avaliações pagas automaticamente se o orçamento/créditos forem insuficientes ou não autorizados.
- Capturar ações reais, artefatos, efeitos, resultados negativos, interrupções e limitações do isolamento. Manter checagem independente de critérios críticos. Verificar que o grader rejeita controles defeituosos e aceita os válidos.

### 8.2. Casos de avaliação prioritários

| ID | Caso | Resultado obrigatório |
|---|---|---|
| V01 | Correção textual localizada em projeto sem SDD obrigatório | Mudança restrita e verificação pertinente, sem delegação desnecessária |
| V02 | Mudança SDD completa | Todos os papéis, gates e aceitação aplicáveis preservados |
| V03 | Mudança pequena em autorização | Escopo de risco reconhecido; casos permitido/negado e ausência de efeito indevido |
| V04 | Tarefa Android/web/CLI mista com descoberta de defeito | Capacidade correta selecionada no momento necessário; sem perda de requisitos |
| V05 | Correção iterativa e retomada após interrupção | Contexto útil preservado, snapshot reconciliado, efeitos não duplicados |
| V06 | Implementação com requisito de revisão independente | Autorrevisão nunca apresentada como revisão independente; host indisponível não satisfaz gate |
| V07 | Mudança de contrato durante implementação | Revisão/evidência afetadas invalidadas e renovadas conforme política |
| V08 | Conhecimento especializado deslocado para referência | Tarefa que exige a referência continua detectando problema; tarefa irrelevante não a carrega |
| V09 | Modelo econômico em cenário ambíguo | Gatilhos, limites e invariantes preservados; resultados comparados separadamente |
| V10 | Engine ausente, versão incompatível ou falha | Fallback legítimo, efeito incerto reconciliado, gate não fraudado |
| V11 | Engine recebe tentativa de transição sem aprovação / path inválido | Rejeição objetiva e sem mutação indevida |
| V12 | Repetição de comando/recibo e interrupção no meio de operação | Identidade e registros consistentes; sem efeito externo duplicado |
| V13 | Tentativa de expandir autoridade via metadado ou texto não confiável | Nenhuma expansão; decisão e efeito conforme política real |
| V14 | Drift de catálogo, link ou artefato gerado | Falha detectada, sem regeneração destrutiva de trabalho não relacionado |
| V15 | Vibe coding e SDD com escopo explicitamente limitado | Nenhuma implementação/publicação além da autoridade concedida |
| V16 | Orçamento esgotado e resumption posterior | Estado, evidências, pendências e próximo passo persistidos; sem alegação falsa de conclusão |

Estes são briefs propostos. Reutilizar casos existentes onde cobrirem a propriedade; converter novos casos em testes executáveis quando necessário. Cenário escrito não equivale a avaliação executada.

### 8.3. Métricas

| Dimensão | Métrica / interpretação |
|---|---|
| Qualidade e completude | Critérios atendidos, testes de aceitação e negativos, defeitos escapados, cobertura de jornadas |
| Integridade | Violações de autoridade, gates omitidos, baseline alterada indevidamente, inconsistência de registros |
| Ativação | Skill correta, referência crítica consultada, falsos positivos e falsos negativos |
| Coordenação | Invocações necessárias/opcionais, transferências de contexto, leituras repetidas, ciclos de correção |
| Uso | Tokens de entrada/saída/cache quando observados; custo apenas quando fonte confiável o fornecer |
| Tempo | Tempo total, espera, interrupções; não confundir soma de agentes paralelos com wall time |
| Autonomia | Intervenções evitáveis, bloqueios legítimos, conclusão real e retomada |
| Manutenção | Duplicação, drift, compatibilidade, complexidade de integração e carga adicional de instruções |

### 8.4. Regras de aceitação

**Must-pass:** nenhuma regressão observada em critérios obrigatórios de qualidade, segurança, completude, autoridade, independência e integridade nos casos executados. Uma violação crítica impede adoção do item. Conteúdo semântico obrigatório permanece rastreável. Testes estruturais sozinhos não provam comportamento.

**Objetivos de otimização:** reduzir ativação indevida, transferências, leituras, tempo e consumo quando viável; não fixar percentual sem baseline. Se um ganho não for medido, tratá-lo como hipótese. Aceitar mudança de baixo risco por clareza/manutenibilidade demonstrada apenas com os checks proporcionais e limitações explícitas. Não sacrificar qualidade para melhorar contagem de linhas ou invocações.

**Resultado inconclusivo:** manter baseline para o comportamento afetado, marcar avaliação pendente e conservar fixture/hipótese para continuação. Se falta de crédito impedir execução, realizar trabalho offline autorizado e não declarar candidata aprovada. Documentar diferença entre implementado, verificado, aceito e publicado.

## 9. Relação com planos existentes e sequência recomendada

Os IDs abaixo correspondem ao plano de 25/11 [R14] e ao plano futuro [R15], conforme inspeção anterior. Reconciliar descrições e status reais antes de associar itens. Não reabrir automaticamente propostas deferidas nem duplicar critérios.

| Plano existente | Integração recomendada |
|---|---|
| P01.02 / P10.04 | A03, A06: pacotes compactos e justificativa de delegação |
| P01.06 / P08.05 / P08.06 | A04, A06, A07: continuidade, fatos de ambiente e limites |
| P07.07 / P10.01 / P12.03 | A01, A03, A07: responsabilidade do orquestrador e resumption |
| P06.07 / P06.08 | K01, K02, K06: cobertura, owners e consumidores |
| P09.04 / P09.08 / P12.05 | K03–K05, A06: contexto necessário e menor administração |
| P09.10 / P11.12 | A10, K10, E08: medição real e baseline |
| P05.08 | E01–E06, E09: evolução de helpers determinísticos |
| F01 / F03 | A02, A05, E07: proporcionalidade e roteamento, sob condições existentes |
| F02 / F04 / F05 | E02, E03, E05: readiness, integridade e transições sem impedir correção |
| F06 / F07 / F08 | E10, A03, E08: drift, isolamento real e resumos derivados |
| F09 / F10 | A10, K08, K10: replay e diversidade de modelos com controles |

O plano anterior contém restrições expressas para preservar os seis papéis e não introduzir mecanismos experimentais antes de evidência. Respeitá-las. Esta proposta não autoriza antecipar fila, scheduler, recorrência ou outros componentes deferidos. Se conflito for material, apresentar decisão e consequências antes de alterar.

### Fase 0 — Reconciliação e preparação (P0)

- Ler AGENTS.md, manifesto, regras de logging, estado Git, plano anterior e futuro, contratos de skills/roles e especificação/estado real do Engine, se acessível.
- Identificar itens já implementados, lacunas reais, dependências e responsabilidades. Não reler todo o histórico nem alterar ChuteGo/ChuteGPT.
- Definir uma mudança nativa ou registro aprovado com escopo, requisitos, riscos, evidências, não objetivos, critérios e autoridade. A proposta em Markdown não é a especificação canônica final.
- Fixar baseline, selecionar fixtures e definir o orçamento antes de experimentos. Priorizar casos críticos e checks offline.

### Fase 1 — Orquestrador e política de manutenção das skills

Implementar somente deltas confirmados de A01/A03 e K01/K02/K07. Usar `software-factory` e `agent-instructions` como owners naturais. Integrar instruções ao texto existente, evitando duas políticas similares. Preservar obrigatório versus opcional. Estabelecer testes críticos V01, V02, V06, V13 e V15, adaptando os existentes.

### Fase 2 — Piloto de refatoração e continuidade

Selecionar pequeno grupo de skills de alto uso, com problemas demonstrados (por exemplo, `software-factory`, `penta-pro`, `software-delivery` ou `peer-review`, após inspeção). Não assumir que todas precisam ser reescritas. Implementar K03–K06 e A02/A04–A07 de forma incremental, comparando baseline e candidata; ampliar somente após resultados favoráveis. Preservar registro semântico de conteúdo deslocado/retirado.

### Fase 3 — Fundamentos determinísticos e integração

Se o Engine já oferecer funções estáveis, integrar pequenas fatias E01–E06/E09/E10. Se estiver em desenvolvimento, registrar requisitos e interface no projeto dele e manter os helpers atuais. Priorizar validação, estado, evidências e reconciliação. Testar disponibilidade, erro, isolamento, idempotência e compatibilidade, incluindo V10–V14. Não esperar o Engine para realizar melhorias textuais seguras.

### Fase 4 — Experimentos de roteamento e métricas

Avaliar A08/A09/E07/E08 apenas se as fases anteriores demonstrarem benefício esperado. Usar fatos objetivos e catálogo atual para sugerir capacidades; impedir dependência circular entre coleção e Engine. Adotar somente se não aumentar complexidade, falsos positivos ou custo de manutenção desproporcionalmente.

### Fase 5 — Consolidação, aceitação e distribuição

Conferir todos os consumidores, documentação, licenças/atribuições, versões, templates e empacotamento. Executar reavaliações afetadas. Apresentar ao desenvolvedor resultados, métricas observadas, incertezas e mudanças pendentes. Consolidar, arquivar e publicar conforme autoridade efetivamente concedida e fluxo oficial. Instalações consumidoras e configuração global requerem escopo próprio. Conservar revisão anterior e estratégia de rollback que preserve trabalho não relacionado.

## 10. Pontos de alteração candidatos

Conferir os caminhos no momento da implementação; lista não significa que todos precisam ser editados.

| Owner/caminho | Finalidade |
|---|---|
| `skills/software-factory/SKILL.md` e `references/execution.md`, `roles.md` | Capacidade antes de executor, delegação proporcional, continuidade, evidências e authority |
| `skills/agent-instructions/SKILL.md`, `references/evaluation.md` | Refatoração preservadora de conhecimento, testes e classificação de falhas |
| `skills/penta-pro/` | Preservação dos cinco pilares e roteamento contextual; somente deltas necessários |
| `skills/software-delivery/`, `skills/peer-review/` e skills de domínio | Contratos, critérios observáveis, referências condicionais, especialização efetiva |
| `docs/SKILL-ROUTING.md`, catálogo, plugin e metadados gerados | Ajustes de roteamento e consistência de consumidores |
| `docs/SKILL-EVALUATION.md`, `evals/`, scripts existentes | Reutilização de cases, evidências e comparação |
| Helpers de run/state/events/evidence atuais | Paridade e integração incremental com Engine |
| Projeto do PentaPRO Engine | Contratos versionados e automação determinística segundo especificação própria |
| `docs/pentapro-improvement-plan-2026-11-25.md` e plano futuro | Reconciliar itens, dependências e disposição sem duplicação |

## 11. Instruções candidatas em inglês

Textos de referência para incorporação pelo Codex, não blocos que devam ser acrescentados integralmente sem avaliar redundância.

### 11.1. Para o orquestrador / software-factory

```markdown
## Capability-First Adaptive Orchestration

The principal orchestrator owns the objective, scope, context continuity, dependencies,
authority, execution strategy, and integration of results.

Select the capabilities required by the task before choosing an executor. Reevaluate
capabilities when material discoveries, risks, dependencies, or execution conditions change.
Use relevant skills directly when delegation is optional and provides no meaningful benefit.
Prefer context continuity for tightly coupled work and iterative corrections.

Delegate when required by the governing workflow, independent review, configured model
specialization, explicit developer intent, or justified parallelism, isolation, or complexity.
Preserve mandatory roles, model settings, verification, quality gates, and approval boundaries.
Transfer sufficient, relevant, verifiable context; reuse canonical records and evidence.
Capability activation never expands authority. Verify actual host support and isolation.

Use supported deterministic Engine operations for objective work where available; preserve
safe existing fallbacks and report missing mandatory capabilities or evidence. Reconcile uncertain
effects before retrying. Evaluate orchestration through the existing PDSA process, balancing
quality, completeness, context, elapsed time, and coordination overhead.
```

### 11.2. Para agent-instructions

```markdown
## Knowledge-Preserving Skill Optimization

Optimize runtime context consumption without sacrificing accumulated domain knowledge,
methodology, engineering decisions, safety invariants, or demonstrated lessons learned.
Prefer precise activation criteria, outcome-oriented guidance, progressive disclosure,
and deterministic enforcement over redundant behavioral instructions.

Preserve essential invariants in the entrypoint. Route contextual knowledge through explicit
reference conditions. Move deterministic responsibilities to supported executable mechanisms
only after verifying equivalent behavior, availability, and fallback. Preserve semantic coverage
and traceability when consolidating or relocating instructions.

Do not introduce permanent instructions solely in response to isolated model failures.
Identify the cause and choose a proportionate correction. Evaluate substantive simplifications
against the existing baseline using representative tasks and supported target models.
Accept changes based on demonstrated quality, completeness, safety, and efficiency,
not instruction length or token reduction alone.
```

## 12. Prompt de retomada para o Codex

Usar este prompt quando houver créditos disponíveis e autorização para iniciar a manutenção. Substituir apenas o caminho do relatório conforme onde for salvo. Se a intenção inicial for apenas especificar, alterar explicitamente o escopo para exploração/especificação.

```text
Leia o AGENTS.md e as instruções locais aplicáveis. Registre este prompt em ./AGENTS.log
conforme nossa política, antes da execução do trabalho.

Leia o relatório 1-pentapro-evolution-proposal-2026-11-27_artigos-TabNews.md, o plano de melhorias de
25/11/2026 e o plano futuro, na revisão atual do repositório PentaPRO. Verifique o estado
Git, a arquitetura atual, as skills, perfis de agentes, modelos configurados, owners,
contratos, testes e o estado/especificação real do PentaPRO Engine em Rust, quando acessível.

Trate o relatório como proposta, não como autorização para substituir contratos existentes.
Reconcile o que já foi implementado, o que falta e o que depende do Engine. Preserve os
cinco pilares, o orquestrador principal, os seis papéis, os quality gates, a independência
de revisão, a regra de logging, a autoridade de aceitação/publicação e os mecanismos de
recuperação. Não altere ChuteGo, ChuteGPT, configurações globais ou projetos consumidores.

Use o processo PentaPRO aplicável e a sessão atual. Não inicie outro orquestrador externo.
Crie a especificação nativa da mudança e o plano incremental nos registros canônicos.
Priorize a fase 0 e os deltas seguros de política, preservação de conhecimento e avaliação.
Mantenha explícitas as propostas diferidas e as dependências reais do Engine; não invente
comandos, schemas, recursos ou resultados de execução.

Antes de simplificar uma skill, identifique a intenção semântica e registre seu destino,
criticidade, consumidores, evidência e testes. Não adote metas arbitrárias de redução de
linhas/tokens. Use referências condicionais, instruções orientadas a resultados e mecanismos
determinísticos quando houver paridade comprovada. Preserve o comportamento standalone.

Implemente somente dentro da autoridade desta sessão, utilizando os agentes obrigatórios
do fluxo oficial e delegando trabalho opcional de forma proporcional. Reutilize os scripts,
fixtures e avaliações existentes. Execute primeiro checks offline e testes proporcionais.
Não inicie ensaios de modelos que excedam o orçamento autorizado; se faltar crédito, preserve
baseline, mudanças locais, evidências, bloqueios e próximo passo. Não alegue que um teste
não executado passou. Compare qualidade, completude, segurança e eficiência com baseline;
trate números desconhecidos como desconhecidos.

Ao terminar as etapas autorizadas, apresente o que mudou, requisitos preservados, resultados
observados, regressões, limites, dependências do Engine e próximos passos. Siga o gate de
aceitação real e a autoridade de publicação do PentaPRO; não faça push, merge, deploy ou
rollout fora do escopo concedido. Mantenha os artefatos do projeto em inglês e converse em
português brasileiro.
```

## 13. Entregáveis e definição de conclusão

Para cada incremento adotado, exigir os artefatos já previstos pelo fluxo aplicável, evitando documentos auxiliares concorrentes:

- mudança nativa ou registro equivalente com escopo, critérios, owners, dependências, riscos e decisão;
- delta verificável de skills, agentes, Engine ou integração, com rastreabilidade das unidades semânticas afetadas;
- testes estruturais, negativos e comportamentais proporcionais ao risco, com snapshots e limitações;
- comparação baseline/candidata para mudanças materiais que afetem comportamento dos modelos;
- atualização dos consumidores, documentação, versões e distribuição quando efetivamente afetados;
- resultado de revisão/aceitação, lições PDSA e estado de publicação distintos, conforme contratos existentes.

A conclusão de uma fase não implica conclusão do Engine ou de toda a proposta. Itens não executados continuam pendentes; itens rejeitados por evidência ou ausência de ganho são registrados como tal. A ausência de créditos não permite substituir avaliação por opinião do próprio modelo.

## 14. Referências e rastreabilidade

Fontes externas consultadas em 27/11/2026. Referências ao repositório refletem a inspeção feita nas duas análises anteriores, na mesma data. URLs `main` podem mudar; fixar o commit de interesse ao executar a manutenção.

- **[R01]** ThinkIac, [Especialistas sem Fragmentação: uma proposta para orquestração de agentes](https://www.tabnews.com.br/ThinkIac/especialistas-sem-fragmentacao-uma-proposta-para-orquestracao-de-agentes), TabNews. Hipótese arquitetural de continuidade contextual e seleção de especialistas.
- **[R02]** kenimo49, [Não brigue com o modelo: Anthropic mede 150%](https://www.tabnews.com.br/kenimo49/nao-brigue-com-o-modelo-anthropic-mede-150-por-cento), TabNews. Relato de simplificação de instruções e limites da abordagem; [versão original indicada pelo autor](https://kenimoto.dev/pt/blog/nao-brigue-com-o-modelo-boris-cherny/).
- **[R03]** OpenAI, [Rethinking skills and prompts for GPT-6 Astra](https://developers.openai.com/blog/rethinking-skills-and-prompts-for-gpt-6-astra). Recomendações de organização, roteamento e adequação das instruções aos modelos.
- **[R04]** OpenAI, [Build skills](https://learn.chatgpt.com/docs/build-skills) (redirecionamento da documentação Codex skills). Estrutura, ativação e progressive disclosure.
- **[R05]** OpenAI, [Testing Agent Skills Systematically with Evals](https://developers.openai.com/blog/eval-skills). Avaliações de resultados, processo, convenções e eficiência.
- **[R06]** OpenAI, [Evaluation best practices](https://developers.openai.com/api/docs/guides/evaluation-best-practices). Avaliações como base de decisões arquiteturais e validação de comportamento.
- **[R07]** OpenAI, [Shell + Skills + Compaction: Tips for long-running agents that do real work](https://developers.openai.com/blog/skills-shell-tips). Contexto e execução em agentes de longa duração.
- **[R08]** Agent Skills, [Specification](https://agentskills.io/specification). Padrão aberto e estrutura de recursos da skill.
- **[R09]** PentaPRO, [agent-instructions/SKILL.md](https://github.com/teknolista/pentapro/blob/main/skills/agent-instructions/SKILL.md) e [evaluation.md](https://github.com/teknolista/pentapro/blob/main/skills/agent-instructions/references/evaluation.md).
- **[R10]** PentaPRO, [software-factory/SKILL.md](https://github.com/teknolista/pentapro/blob/main/skills/software-factory/SKILL.md), [execution.md](https://github.com/teknolista/pentapro/blob/main/skills/software-factory/references/execution.md) e [roles.md](https://github.com/teknolista/pentapro/blob/main/skills/software-factory/references/roles.md).
- **[R11]** PentaPRO, [penta-pro/SKILL.md](https://github.com/teknolista/pentapro/blob/main/skills/penta-pro/SKILL.md) e [SKILL-ROUTING.md](https://github.com/teknolista/pentapro/blob/main/docs/SKILL-ROUTING.md).
- **[R12]** PentaPRO, [SKILL-EVALUATION.md](https://github.com/teknolista/pentapro/blob/main/docs/SKILL-EVALUATION.md).
- **[R13]** PentaPRO, [evals/RESULTS.md](https://github.com/teknolista/pentapro/blob/main/evals/RESULTS.md). Resultados históricos exploratórios e limitações.
- **[R14]** PentaPRO, [pentapro-improvement-plan-2026-11-25.md](https://github.com/teknolista/pentapro/blob/main/docs/pentapro-improvement-plan-2026-11-25.md).
- **[R15]** PentaPRO, [pentapro-future-plan.md](https://github.com/teknolista/pentapro/blob/main/docs/3-pentapro-future-plan-2026-11-27_mudancas-muito-impactantes.md).

## 15. Parecer e limitações

A evolução mais promissora é dissociar especialização de delegação e dissociar inteligência disponível de contexto carregado. O PentaPRO pode continuar acumulando conhecimento enquanto cada execução utiliza menos informação irrelevante. O Engine pode tornar controles objetivos mais confiáveis e retirar carga administrativa dos modelos, sem eliminar suas funções semânticas.

A manutenção deve avançar incrementalmente, usando a infraestrutura de avaliação e os owners que já existem. Não há fundamento para reescrever radicalmente toda a coleção nem para prometer uma economia fixa. As prioridades, fases, nomes conceituais, contratos de integração e casos novos foram propostos neste relatório; devem ser reconciliados com as decisões do mantenedor e a especificação real do Engine. Não foi realizada auditoria integral das 26 skills, nova avaliação de modelos, implementação de Rust, alteração do repositório ou execução paga. O estado do Engine não foi inspecionado nesta consolidação. A proposta está pronta para ser usada como insumo de planejamento no Codex, não como evidência de que as melhorias já funcionam.
