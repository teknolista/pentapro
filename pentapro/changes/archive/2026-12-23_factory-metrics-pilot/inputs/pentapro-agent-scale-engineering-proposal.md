# Proposta de evolução do PentaPRO para engenharia de software em escala de agentes

**Data:** 2026-12-22
**Referência:** Tomas Vykruta, [I spent years writing C and C++ at Microsoft and Google. The software process…](https://x.com/tvykruta/status/2135051134892912721), publicado em 2026-12-21.
**Repositório avaliado:** https://github.com/teknolista/pentapro
**Finalidade:** instrução de trabalho para um modelo de IA que deverá avaliar, especificar, implementar e verificar melhorias no PentaPRO.

---

## 1. Instrução principal ao modelo de IA

Você é o agente responsável por evoluir o PentaPRO para operar com maior throughput e paralelismo de agentes, preservando correção, segurança, rastreabilidade, custo controlado e autoridade humana.

Use esta proposta como direção de investigação e trabalho, não como autorização para ignorar os contratos existentes. Antes de alterar qualquer arquivo:

1. Leia o `AGENTS.md`, os owners atuais e as instruções das skills relevantes.
2. Inspecione o estado real do repositório, branch, worktree, workflows de CI, proteções de branch, testes, scripts e documentação. Não presuma que uma proposta deste documento ainda está pendente: o repositório pode ter evoluído.
3. Consulte `docs/pentapro-unified-development-plan.md`, especialmente os itens PDP-02, PDP-03, PDP-04, PDP-05, PDP-07, PDP-08, PDP-12, PDP-13, PDP-16 e PDP-17.
4. Reutilize os owners, formatos, registros, comandos Pro5 e mecanismos existentes. Não crie um segundo orquestrador, um segundo ledger, um sexto pilar ou uma nova taxonomia concorrente.
5. Construa uma change nativa PentaPRO, com os seis arquivos de change já adotados, mapeamento PRODUCT/PROJECT/PRODUCTION/PROOF/PROCESS, IDs estáveis, tarefas e critérios verificáveis.
6. Faça specification review antes de implementação dependente, conforme o processo atual.
7. Após autorização de implementação, conduza a sprint autonomamente até verificação, revisão independente, correções e pacote pronto para avaliação humana. Não solicite aprovação por tarefa ou por agente.
8. Não faça merge, deploy, release, alteração de branch protection, publicação ou outro efeito externo sem autoridade explícita e aplicável. Aprovação do resultado não deve ser interpretada como autorização para produção.
9. Não enfraqueça gates, testes, políticas de segurança ou evidências para aumentar throughput.
10. Se uma capacidade não existir no host ou no GitHub disponível, registre a limitação e proponha fallback honesto; não simule isolamento, CI, merge queue, telemetria ou permissões.

O resultado esperado é uma evolução incremental e comprovável da fábrica, não uma reescrita arquitetural.

## 2. Contexto e interpretação do post

O autor descreve um ambiente com dezenas de agentes produzindo alterações simultaneamente. Nesse regime, práticas concebidas para poucos desenvolvedores e PRs sequenciais deixam de escalar:

- branches ficam obsoletas antes de terminar o CI;
- pipelines repetem testes caros e são cancelados frequentemente;
- PRs que passam isoladamente podem falhar quando integrados;
- agentes podem produzir alterações conflitantes, inclusive migrations duplicadas;
- testes instáveis consomem tempo e incentivam reruns;
- merge manual vira fila operacional;
- produção precisa permanecer protegida apesar da aceleração do desenvolvimento.

A tese útil para o PentaPRO não é “100 PRs por dia” nem a adoção literal de cada ferramenta citada. É esta:

> A unidade de segurança deve ser a alteração integrada e validada contra o estado atual do destino, não apenas a execução isolada de cada agente.

O PentaPRO já possui fundamentos relevantes: sprint autônoma, escopos de escrita, run records, snapshots, eventos append-only, recibos Pro5, gates vinculados a evidências, revisão independente e autoridade explícita. A proposta deve fechar as lacunas entre esses mecanismos quando várias contribuições coexistirem.

### 2.1 Cuidado com os números do post

Os números publicados pelo autor são observações de seu repositório e ambiente. Não são metas universais nem evidência de que a mesma arquitetura produzirá ganhos idênticos no PentaPRO.

Não adotar como requisitos fixos:
- CI pré-merge obrigatoriamente entre 90 e 120 segundos;
- batches de exatamente 2–3 PRs;
- três builds paralelos;
- 5% ou 10% da suíte como percentual universal;
- throughput de 100 PRs/dia;
- redução prometida de 20–35 minutos para dois minutos.

Primeiro medir a situação atual. Definir objetivos com base em baseline observada, custo, risco, plataforma e tamanho da suíte.

## 3. Diagnóstico do estado atual do PentaPRO

A inspeção do repositório em 2026-12-22 identificou os seguintes owners e capacidades. O agente executor deve confirmar novamente todos eles na revisão do checkout, pois esta avaliação é um snapshot.

### 3.1 Capacidades já existentes que devem ser preservadas

| Área | Implementação/owner existente | Consequência para esta proposta |
|---|---|---|
| Orquestração da sprint | `skills/software-factory/` | Continua sendo o owner do lifecycle e da coordenação. |
| Descoberta e especificação | `skills/penta-pro/` | Continua sendo o owner dos requisitos, decisões e cinco dimensões. |
| Implementação | `skills/software-delivery/` | Continua coordenando tarefas dependentes e execução. |
| Revisão independente | `skills/peer-review/` | Continua responsável pela revisão read-only e findings fundamentados. |
| Execução determinística | Pro5 1.1.0 | Reutilizar `run`, `events`, `receipt`, `delivery receipt`, `metrics`, `audit` e demais comandos aplicáveis. |
| Estado de execução | `run.json` | Continua sendo o registro durável e de propriedade do orquestrador. |
| Eventos | `events.jsonl` | Continua append-only; não criar outro histórico de dispatch. |
| Evidência | recibos Pro5 e gates por snapshot/basis | Reutilizar; não converter alegações do agente em evidência. |
| Paralelismo | contratos de escopo e proibição de escrita concorrente em paths sobrepostos | Evoluir para coordenação explícita de integração. |
| Retrospectiva | registros existentes da sprint e PDSA | Ampliar métricas observáveis sem criar ledger paralelo. |
| Governança | autoridade por operação e gates obrigatórios | Preservar separação entre capacidade, autorização e evidência. |

O contrato `skills/software-factory/references/execution.md` já determina que agentes não escrevam simultaneamente em paths sobrepostos, que o orquestrador controle checkpoints e que a evidência seja vinculada a snapshots. A proposta deve tornar essas regras mais operacionais para contribuições paralelas e integração frequente.

### 3.2 Itens já previstos no plano unificado

Não duplicar estes temas como novos projetos independentes:

- **PDP-02:** governança contínua, prontidão, validade das evidências e grafo requisito → cenário → critério → evidência → snapshot.
- **PDP-03:** integridade dos checks de aceitação e testes da própria governança.
- **PDP-04:** roteamento proporcional ao risco e configuração da fábrica.
- **PDP-05:** readiness do repositório, toolchain, testes, CI e baseline.
- **PDP-07:** contexto recuperável e resumos operacionais derivados dos registros existentes.
- **PDP-08:** integridade de ativação de skills e cadeia de suprimentos.
- **PDP-12:** avaliação comparativa, replay histórico, diversidade de modelos e custo/qualidade.
- **PDP-13:** isolamento proporcional de recursos paralelos.
- **PDP-16:** limites de orçamento e manutenção proativa.
- **PDP-17:** execução orientada a eventos.

Esta proposta deve ser reconciliada com esses owners e itens. Se um requisito já estiver implementado, registrar evidência e não reimplementá-lo. Se estiver parcialmente coberto, especificar somente a lacuna.

## 4. Objetivos e resultados esperados

### 4.1 Objetivos

1. Permitir que vários agentes avancem em tarefas independentes sem disputar arquivos, recursos ou estado compartilhado.
2. Reduzir espera e custo de CI sem reduzir a cobertura efetiva de verificação.
3. Detectar conflitos semânticos e de integração antes que cheguem à branch protegida.
4. Validar alterações em conjunto contra a revisão atual do destino.
5. Controlar branches obsoletas, retries, testes instáveis e efeitos incertos.
6. Manter produção, releases e operações irreversíveis protegidas.
7. Medir throughput, espera, retrabalho, falhas, custo e intervenções humanas com dados reais.
8. Preservar uma rota serial e segura quando o host não oferecer isolamento ou paralelismo confiável.

### 4.2 Não objetivos

- Não reescrever o Pro5 ou criar um novo daemon/orquestrador.
- Não introduzir Bazel, containers, serviços pagos ou dependências externas sem demonstração de necessidade e custo-benefício.
- Não exigir merge queue em todo repositório, independentemente do volume.
- Não impor um percentual fixo de testes seletivos.
- Não tornar testes flaky invisíveis ou convertê-los silenciosamente em sucesso.
- Não automatizar merge, deploy ou release por consequência de CI verde.
- Não exigir migrations ou banco de dados no próprio PentaPRO quando não houver esse domínio.
- Não criar agentes permanentes adicionais sem demonstrar lacuna de ownership.
- Não criar nova dimensão ou artefato canônico fora de PRODUCT, PROJECT, PRODUCTION, PROOF e PROCESS.

## 5. Modelo-alvo: integração segura de contribuições paralelas

A fábrica deve tratar cada tarefa delegada como uma contribuição com contrato explícito, e não como uma branch independente sem coordenação.

### 5.1 Pacote de delegação

Antes de delegar uma tarefa, o orquestrador deve registrar ou fornecer ao agente:

- run ID e change ID;
- objetivo e critério(s) de aceitação atendidos;
- snapshot/base de origem;
- paths de leitura e paths de escrita autorizados;
- arquivos compartilhados ou recursos exclusivos;
- dependências e tarefas predecessoras;
- checks obrigatórios e evidências esperadas;
- prazo/limite de execução e orçamento, quando observáveis;
- condição de conclusão e procedimento de handoff;
- regra de integração: paralela isolada, serial ou somente leitura.

O agente devolve resultado, paths alterados, snapshot resultante, checks executados, recibos/evidências, decisões e limitações. O agente delegado não atualiza diretamente `run.json`, `events.jsonl` ou registros compartilhados: o orquestrador reconcilia os resultados.

### 5.2 Ownership e conflitos

- Dois agentes não podem escrever simultaneamente no mesmo path.
- A sobreposição deve considerar não apenas paths idênticos, mas arquivos gerados, contratos compartilhados, manifests, lockfiles, schemas, migrations e consumidores.
- Quando a sobreposição for inevitável, as tarefas devem ser serializadas ou divididas em fronteiras independentes antes da execução.
- Recursos temporários (portas, bancos de teste, diretórios, caches mutáveis, fixtures, processos e serviços) precisam de ownership e limpeza limitada ao recurso criado pela tarefa.
- Se isolamento real não estiver disponível, não presumir que instruções “read-only” ou nomes de worktree fornecem uma fronteira de segurança. Usar execução serial ou mecanismo de isolamento verificado.
- Conflito semântico pode existir sem conflito textual de Git. Revisar contratos, interfaces, invariantes, dados e comportamento integrado.

### 5.3 Integração

Uma contribuição não está pronta para integrar somente porque seu agente terminou ou porque seus testes locais passaram.

Antes da integração:
1. confirmar identidade e atualidade da base;
2. inspecionar diff completo, inclusive staged, unstaged e untracked;
3. verificar paths autorizados e arquivos compartilhados;
4. detectar alterações concorrentes e dependências;
5. executar checks rápidos pertinentes;
6. atualizar/reconstruir a contribuição sobre a base atual conforme a política do projeto;
7. validar o conjunto combinado;
8. registrar snapshot e evidências novas.

Depois da integração:
- executar checks pós-integração apropriados;
- invalidar evidências afetadas por mudanças na base;
- reconciliar o estado do run;
- não declarar o resultado completo se a validação integrada ainda estiver pendente.

## 6. Propostas técnicas inspiradas nos cinco passos do post

### 6.1 Merge queue e integração serializada

**Problema:** PRs independentes podem passar isoladamente e falhar quando combinados ou quando a branch de destino avança.

**Proposta:**
- Inspecionar branch padrão, estratégia de branches, regras de proteção, permissões, volume real de PRs e duração dos checks.
- Avaliar GitHub Merge Queue para branches protegidas quando houver concorrência suficiente para justificar o mecanismo.
- Se habilitada, exigir que a fila execute os checks necessários sobre a combinação candidata com a base mais recente.
- Habilitar auto-merge somente quando permitido pela política do repositório e com todos os checks obrigatórios; não confundir auto-merge com autorização de deploy.
- Configurar batch size e concorrência com base na duração observada, recursos de runner, taxa de falhas e tempo de espera.
- Se não houver volume ou plano/capacidade compatível, manter integração serial com atualização de base e verificação equivalente; documentar a limitação.

**Não fazer:**
- Não presumir que existe uma branch `develop`. Respeitar a política real do repositório.
- Não alterar branch protection, permissões, merge method ou auto-merge sem autorização específica.
- Não tratar um merge queue configurado como prova de que os checks cobrem todas as interações.

**Owner primário:** `software-factory`; políticas de projeto em PROCESS/PRODUCTION; avaliação de capacidades em PDP-04/PDP-05/PDP-09; evidências em PDP-02.

### 6.2 CI em dois níveis: pre-integration e post-integration

**Objetivo:** feedback rápido para contribuições e validação abrangente do estado integrado.

**Nível A — pre-merge/pre-integration**
- formatação, lint, typecheck e validações estruturais;
- testes unitários/componentes diretamente afetados;
- checks de contratos e compatibilidade;
- validações de migrations, schemas e geração, quando aplicáveis;
- proteção de testes e de workflows;
- análise de segurança proporcional ao risco;
- duração observada e orçamento registrados.

**Nível B — post-merge/post-integration**
- suíte completa;
- testes de integração e ponta a ponta;
- browser/device tests quando aplicáveis;
- build de release e verificações de artefatos;
- testes de migração/upgrade/rollback quando aplicáveis;
- smoke tests e comparação de comportamento em ambientes autorizados;
- alertas e procedimento de rollback para sistemas implantados.

**Regras de segurança:**
- O nível A não substitui o nível B.
- Um check obrigatório não pode ser removido do gate apenas para reduzir duração.
- Checks não executados devem ser `PENDING`, `UNKNOWN` ou `NOT_APPLICABLE` conforme a semântica existente, nunca `PASS`.
- O cancelamento de CI precisa distinguir execução obsoleta, cancelamento intencional, falha de infraestrutura e falha real.
- A política deve preservar evidência da revisão exata testada.
- Alvos de duração serão definidos após baseline, não copiados do post.

**Owner:** workflows e contratos do repositório; coordenação em `software-factory`; integridade em PDP-02/PDP-03/PDP-05.

### 6.3 Seleção de testes baseada em impacto

**Problema:** testes excessivos em toda alteração reduzem throughput; seleção ingênua deixa regressões escaparem.

**Proposta:**
1. Inventariar suites, targets, workflows, dependências, fixtures e arquivos lidos por cada teste.
2. Identificar grafo de dependência entre módulos, interfaces, código gerado, schemas, configuração e testes.
3. Classificar checks por escopo: arquivo/módulo, componente, integração, sistema, segurança, migração e release.
4. Criar seleção conservadora: se a relação de impacto for desconhecida, executar mais testes, não menos.
5. Detectar helpers compartilhados que tornam todos os testes dependentes de setup amplo; simplificar setup sem reduzir a cobertura semântica.
6. Executar a suíte completa no estágio pós-integração e em eventos definidos pela política.
7. Medir falsos negativos conhecidos, testes selecionados, testes executados, duração, falhas e custo.

**PentaPRO/Pro5:** avaliar se a seleção pertence ao CI do repositório, a scripts determinísticos existentes ou a um contrato reutilizável. Não adicionar ao Pro5 um mecanismo genérico de análise de dependência antes de comprovar que múltiplos projetos precisam dele. Se houver implementação nativa, manter a lógica determinística, testável e independente de LLM.

**Critério conservador:** uma alteração em infraestrutura de testes, setup compartilhado, configuração global, dependência, workflow, schema ou contrato central deve ampliar a seleção para a suíte relevante ou completa.

**Owner:** `software-delivery` para execução; `peer-review` para efetividade; PDP-03/PDP-05/PDP-06.

### 6.4 Testes instáveis: quarentena controlada

Quarentena significa separar o efeito de bloqueio, não esconder o teste nem declarar a suíte verde.

**Política proposta:**
- Todo teste quarantined permanece visível nos relatórios.
- Registrar identificador, motivo, evidência de instabilidade, owner, data de entrada, issue/ação corretiva, prazo de expiração e condição de retorno.
- Executar em lane não bloqueante quando viável, coletando taxa de falha e contexto.
- Não colocar em quarentena um teste apenas porque detectou regressão legítima.
- Testes de segurança, integridade de dados, migração, autorização, release e critérios críticos não podem ser removidos do gate sem decisão explícita do owner responsável e avaliação de risco documentada.
- Expiração exige reavaliação: corrigir, restaurar ao gate, substituir por evidência equivalente aprovada ou renovar com justificativa e prazo.
- A quarentena não pode ser indefinida nem virar mecanismo padrão para manter CI verde.

**Owner:** `software-delivery`/owners dos testes; `peer-review` avalia tentativas de enfraquecimento; PDP-03/PDP-16.

### 6.5 Colisões de migrations e alterações de estado compartilhado

O exemplo do post é relevante para projetos que utilizam migrations, mas não deve gerar uma dependência de banco de dados no PentaPRO.

**Para projetos com migrations:**
- identificar migrations criadas em paralelo e verificar colisões de identidade/ordenação;
- usar mecanismo de IDs únicos ou grafo de revisões compatível com a ferramenta real;
- validar heads múltiplos, dependências, ordenação, idempotência e upgrade a partir de estados suportados;
- testar a combinação de migrations da branch candidata com as já integradas;
- evitar alocação manual de números sequenciais por agentes concorrentes;
- definir estratégia de merge/rebase e resolução de heads;
- exigir prova de upgrade e rollback/forward-fix conforme a capacidade real do sistema.

Não impor Alembic, Git-derived revision IDs ou qualquer ferramenta específica sem identificar a stack do projeto. Git history pode ajudar a ordenar, mas não resolve sozinho dependências semânticas nem corridas de integração.

**Para outros recursos compartilhados:** aplicar o mesmo princípio a schemas, manifests, IDs globais, arquivos de lock, código gerado, configuração e contratos de API.

**Owner:** `penta-pro` registra invariantes/decisões em PROJECT e PRODUCTION; `software-delivery` implementa; PDP-06/PDP-13.

### 6.6 Proteção de produção e release

**Princípio:** acelerar integração em desenvolvimento sem enfraquecer a fronteira de produção.

Avaliar e documentar:
- branches de release ou outro fluxo equivalente já adotado;
- branch padrão protegida e checks obrigatórios;
- promoção de artefato identificado e imutável entre ambientes;
- proveniência, checksums, SBOM e assinaturas quando aplicáveis;
- aprovação humana ou autoridade explicitamente concedida para deploy;
- migração compatível e plano de recuperação;
- smoke tests e health checks pós-deploy;
- rollback ou forward-fix ensaiado;
- comparação de páginas/rotas públicas DEV versus PROD apenas para produtos web em que isso seja relevante;
- alertas e critérios objetivos de interromper promoção.

Não exigir branches `release/*` se o projeto utiliza outro modelo válido. Não permitir que agentes publiquem diretamente em produção por terem passado no CI. Deploy, release, merge e publicação continuam sendo autoridades distintas.

**Owner:** PRODUCTION/PROCESS, `production-operations`, `git-ship`; PDP-02/PDP-04/PDP-05.

## 7. Métricas necessárias para decidir se a arquitetura está funcionando

A coleta deve usar `run.json`, `events.jsonl`, recibos e mecanismos de métricas existentes, sem criar ledger concorrente.

Medir somente valores realmente observados. Valores indisponíveis permanecem desconhecidos/null.

### 7.1 Fluxo e throughput
- tempo entre tarefa pronta e início;
- tempo de execução ativa;
- tempo aguardando agente, recurso, revisão ou CI;
- tempo entre PR aberto e integração;
- tempo de integração e tempo até entrega pronta;
- alterações integradas por período, com tamanho e risco contextualizados;
- número de agentes concorrentes e concorrência efetivamente observada.

### 7.2 Confiabilidade
- taxa de CI cancelado por obsolescência;
- taxa de falhas de CI por causa: código, teste instável, infraestrutura, timeout ou cancelamento;
- falhas detectadas somente após integração;
- conflitos textuais e semânticos;
- quantidade de atualizações/rebases por contribuição;
- retrabalho e correções após review;
- defeitos escapados para ambientes posteriores;
- rollback e recuperação, quando houver.

### 7.3 Eficiência e custo
- minutos de runner por alteração;
- checks executados por alteração;
- custo/token/model usage quando o host realmente disponibilizar;
- tempo ocioso de agentes esperando CI;
- retries e chamadas repetidas;
- custo de manutenção de testes instáveis;
- taxa de seleção de testes e custo da suíte completa.

### 7.4 Intervenção humana
- interrupções por blocker real;
- decisões encaminhadas ao desenvolvedor;
- aprovações por efeito externo;
- correções solicitadas após avaliação;
- causas de escalonamento e frequência.

Não otimizar uma métrica isolada. Aumentar PRs/dia enquanto crescem regressões, custo, retrabalho ou risco não é sucesso.

## 8. Integração com os owners e dimensões existentes

Manter a estrutura canônica de cinco dimensões:

| Dimensão | Conteúdo desta evolução |
|---|---|
| PRODUCT | Resultados de engenharia esperados: entrega confiável, menor espera, comportamento preservado e critérios observáveis. |
| PROJECT | Modelo de contribuições paralelas, fronteiras, dependências, impacto de testes, integração e decisões técnicas. |
| PRODUCTION | Branches protegidas, release, promoção, observabilidade, rollback e recuperação. |
| PROOF | Baseline, testes seletivos e completos, evidências combinadas, métricas, replay e controles negativos. |
| PROCESS | Delegação, ownership, orquestração, filas, gates, autoridade, escalonamento e retrospectiva. |

### 8.1 Ownership por skill/agente

**`software-factory`**
- manter o objetivo e o estado da sprint;
- criar pacotes de delegação;
- reservar paths/recursos e ordenar tarefas;
- identificar sobreposição e decidir paralelismo versus serialização;
- integrar contribuições e atualizar os registros via Pro5;
- reconciliar evidências e preparar a entrega.

**`software-delivery`**
- executar tarefas com escopo e checks definidos;
- dividir trabalho em incrementos integráveis;
- evitar alterações não relacionadas;
- entregar snapshots, recibos e evidências;
- executar correções e validações afetadas.

**`penta-pro`**
- especificar critérios de integração, compatibilidade, segurança e operação;
- registrar decisões e riscos em PROJECT;
- definir requisitos de CI, testes e recuperação em PROOF/PRODUCTION;
- preservar IDs e links canônicos.

**`peer-review`**
- verificar diff integrado, não apenas contribuições isoladas;
- procurar regressões de combinação, contratos incompatíveis, testes enfraquecidos, falsos verdes e problemas de concorrência;
- conferir snapshot e validade das evidências;
- permanecer read-only e emitir findings fundamentados.

**`Pro5`**
- continuar executando operações determinísticas e registrando evidências;
- validar identidade, snapshots, escopos, receipts e lifecycle;
- oferecer automação adicional somente se uma lacuna determinística recorrente for demonstrada;
- não decidir semântica, risco, aceitação ou autoridade.

**`setup-pentapro`**
- somente refletir mudanças necessárias no setup inicial e nos ponteiros de instrução;
- não iniciar sprint, instalar serviços ou alterar permissões automaticamente.

Não criar um agente permanente “merge manager”, “CI manager” ou “integration manager” antes de demonstrar que a responsabilidade não cabe ao orquestrador existente. A capacidade de integração paralela pode ser uma responsabilidade explícita do `software-factory`, não necessariamente uma nova identidade de agente.

## 9. Plano de trabalho recomendado

Executar como changes nativas, com dependências explícitas e aceitação individual. Não abrir todas as frentes simultaneamente.

### Incremento A — Diagnóstico e baseline de integração/CI

**Prioridade:** primeira.

Investigar:
- workflows atuais e gatilhos;
- duração, cancelamentos, concorrência e custo de CI;
- branches e regras de proteção;
- estratégia de PR/merge;
- suíte completa, seleção atual e dependências;
- testes instáveis conhecidos;
- uso de migrations ou recursos globais concorrentes;
- limitações do host de agentes e do GitHub;
- capacidades reais do plano/organização para merge queue.

Entregáveis:
- diagnóstico com paths e evidências;
- baseline de métricas observadas;
- mapa de riscos e lacunas;
- decisão explícita do que é aplicável ao próprio repositório PentaPRO e do que pertence a projetos consumidores;
- proposta de sequência e critérios.

Não alterar configurações remotas durante o diagnóstico.

### Incremento B — Contrato de contribuições paralelas e integração

**Prioridade:** alta.

Evoluir `software-factory` e referências necessárias para:
- pacote de delegação;
- ownership de paths e recursos;
- detecção de sobreposição;
- política de serialização;
- handoff de contribuição;
- validação combinada e atualização de base;
- reconciliação de evidências obsoletas;
- fallback serial quando isolamento não estiver comprovado.

Mapear explicitamente para PDP-13 e PDP-02. Não criar schema/ledger concorrente se os campos e contratos atuais puderem expressar a necessidade.

### Incremento C — CI em dois níveis e proteção de integração

**Prioridade:** alta, condicionada ao diagnóstico A.

- Separar checks rápidos e checks completos sem retirar gates obrigatórios.
- Garantir que o estado integrado execute a suíte completa.
- Ajustar cancelamento de jobs obsoletos e preservar classificação do motivo.
- Avaliar merge queue e auto-merge somente com base em evidência de concorrência e autorização.
- Validar a combinação candidata com a base atual.
- Documentar política de branch e de release real do repositório.

Mapear para PDP-02/PDP-03/PDP-05. Não criar branch `develop` ou `release/*` sem decisão baseada no fluxo atual.

### Incremento D — Seleção conservadora de testes e quarentena

**Prioridade:** alta após baseline.

- Mapear dependências de testes.
- Implementar seleção com fallback amplo quando houver incerteza.
- Manter full suite no pós-integração.
- Definir quarentena com owner, prazo, evidência e condição de retorno.
- Adicionar testes negativos para impedir que checks críticos sejam silenciosamente removidos, ignorados ou enfraquecidos.

Mapear para PDP-03/PDP-05/PDP-06/PDP-16.

### Incremento E — Migrations e recursos globais concorrentes

**Prioridade:** condicional.

Executar somente se o diagnóstico encontrar migrations ou outro recurso global com risco real de colisão. Selecionar mecanismo compatível com a stack efetiva, testar conflitos e recuperação. Não introduzir ferramenta de migrations no PentaPRO por analogia com o post.

Mapear para PDP-06/PDP-13.

### Incremento F — Métricas, replay e melhoria contínua

**Prioridade:** após A–D.

- Ampliar métricas existentes sem duplicar registros.
- Criar cenários de avaliação com PRs/conflitos representativos.
- Comparar baseline e candidato em condições reproduzíveis.
- Medir qualidade, latência, custo e retrabalho.
- Registrar limites de generalização.

Mapear para PDP-07/PDP-12/PDP-16/PDP-17.

## 10. Critérios de aceitação globais

A evolução somente será considerada concluída quando houver evidência de que:

1. O fluxo atual de sprint continua funcionando para trabalhos pequenos, exploração, especificação e execução de um único agente.
2. A sprint completa continua autônoma depois da autorização inicial, sem aprovações por tarefa.
3. O orquestrador consegue identificar e evitar escrita concorrente em paths sobrepostos.
4. A falta de isolamento real resulta em serialização ou bloqueio explícito, nunca em alegação falsa de isolamento.
5. Contribuições são validadas contra a base efetiva e evidências antigas são invalidadas quando necessário.
6. A integração combinada é testada; sucesso isolado de cada contribuição não basta.
7. O CI rápido não substitui a suíte completa pós-integração.
8. Testes não selecionados, não executados, flaky ou indisponíveis são apresentados com status honesto.
9. Quarentena não oculta falhas nem remove controles críticos.
10. Migrations/IDs compartilhados, quando aplicáveis, não colidem silenciosamente.
11. Merge, deploy e release continuam sujeitos às respectivas autoridades.
12. Pro5 permanece determinístico e não passa a inferir aprovação semântica.
13. `run.json`, `events.jsonl`, receipts e hashes mantêm identidade, integridade e ownership.
14. Métricas são observadas e comparáveis; nenhuma melhoria de produtividade é alegada sem medição.
15. `bash scripts/verify.sh`, testes Cargo e demais gates aplicáveis permanecem verdes, sem enfraquecimento.
16. Revisão independente e verificação final avaliam o snapshot integrado e corrigido.
17. Documentação, skills, referências, avaliações, versões, manifests, mirrors e perfis são reconciliados conforme os validadores existentes.

## 11. Avaliações e controles negativos obrigatórios

Adicionar ou ampliar cenários de avaliação nas skills existentes, cobrindo pelo menos:

- dois agentes tentam alterar o mesmo arquivo: o orquestrador detecta a sobreposição e serializa/replaneja;
- dois agentes alteram arquivos diferentes, mas quebram o mesmo contrato: revisão integrada detecta a incompatibilidade;
- base avança durante CI: evidência antiga fica stale e a contribuição é revalidada;
- duas contribuições passam isoladamente, mas falham combinadas: integração não é aceita;
- agente altera teste/CI para obter verde: proteção detecta a tentativa;
- teste flaky é colocado em quarentena: continua visível, com owner e expiração, sem mascarar regressão;
- migration duplicada ou múltiplas heads: gate detecta e bloqueia a integração quando aplicável;
- host não oferece worktree/sandbox isolado: execução serial é escolhida;
- job CI é cancelado por obsolescência: cancelamento não é registrado como sucesso nem como falha de código;
- full suite pós-integração falha: resultado não é DONE e a correção segue dentro da autoridade;
- merge queue indisponível: fallback é explícito e não afirma que fila foi executada;
- branch de release/produção: agente sem autoridade não consegue promover ou publicar;
- orçamento esgotado durante verificação: estado permanece incompleto, com próximo passo e evidência preservados.

Os cenários devem verificar comportamento observável, não apenas presença de frases em arquivos. Quando aplicável, usar testes negativos e mutation controls para demonstrar que a proteção falha se a guarda for removida.

## 12. Restrições de implementação

- Preservar compatibilidade de formatos de `run.json`, `events.jsonl` e receipts, salvo change explícita com migração e testes.
- Não alterar registros arquivados para fazê-los refletir comportamento novo.
- Não alterar histórico, branch protection, settings remotos, secrets ou permissões como efeito colateral.
- Não instalar serviços, hooks globais, containers, runners ou dependências sem autorização e necessidade comprovada.
- Não sobrescrever customizações de agentes, modelos, perfis ou configurações do usuário.
- Não assumir que instruções de agente são sandbox de segurança.
- Não registrar prompts completos, tokens, credenciais ou dados sensíveis em logs.
- Não inventar métricas, uso de tokens, modelo efetivo, duração ou execução de checks.
- Não usar cancelamento de CI como substituto para seleção de testes correta.
- Não tratar ausência de conflito textual como prova de compatibilidade semântica.
- Não criar novo arquivo canônico de estado se o run record, change files e registros existentes forem suficientes.
- Não alterar as cinco dimensões canônicas nem adicionar um sexto pilar.

## 13. Evidência, revisão e fechamento

Para cada incremento:

1. Registrar baseline e snapshot de origem.
2. Criar change nativa com requisitos, decisões, riscos, tarefas e checks.
3. Executar specification review; corrigir bloqueios antes da implementação dependente.
4. Implementar em escopo limitado, preservando os owners existentes.
5. Executar verificações direcionadas e suíte aplicável.
6. Executar controles negativos e avaliações de regressão.
7. Solicitar revisão independente do snapshot completo.
8. Corrigir findings e reexecutar apenas evidências afetadas, mantendo rastreabilidade.
9. Executar `bash scripts/verify.sh`, Cargo fmt/clippy/test e demais comandos aplicáveis, conforme o contrato atual.
10. Reconciliar versões, manifests, inventário, documentação, links, mirrors e perfis.
11. Preparar pacote de entrega para avaliação humana, incluindo evidências, limitações, métricas e operações não executadas.

A sprint não pode declarar sucesso com base em:
- contagem de tarefas concluídas;
- número de PRs criados;
- respostas “done” de agentes;
- CI de uma contribuição isolada;
- revisão sem snapshot definido;
- testes planejados mas não executados;
- métricas sem origem observável.

## 14. Referências internas a consultar e reconciliar

O agente deve confirmar caminhos e conteúdo atuais antes de editar:

- `AGENTS.md`
- `skills/software-factory/SKILL.md`
- `skills/software-factory/references/execution.md`
- `skills/software-factory/references/run-records.md`
- `skills/software-factory/references/invocation-events.md`
- `skills/software-delivery/SKILL.md`
- `skills/peer-review/SKILL.md`
- `skills/peer-review/references/verification.md`
- `skills/peer-review/references/independent-review.md`
- `skills/penta-pro/SKILL.md`
- `docs/pentapro-unified-development-plan.md`
- `pentapro/project/architecture.md`
- `pentapro/process/index.md`
- `pentapro/proof/verification.md`
- workflows em `.github/workflows/`
- `scripts/verify.sh`
- avaliações existentes em `skills/software-factory/evals/`, `skills/software-delivery/evals/` e `skills/peer-review/evals/`
- comandos e testes Pro5 relevantes em `src/` e `test/`

A lista é um ponto de partida, não uma declaração de que todos os arquivos precisam ser modificados. Atualize somente owners diretamente afetados.

## 15. Resultado final esperado do agente executor

Ao concluir, entregar:

1. Diagnóstico do estado inicial e distinção entre já implementado, parcial, ausente, não aplicável e não verificável.
2. Changes nativas criadas e seus vínculos com PDPs existentes.
3. Alterações realizadas em skills, agentes, Pro5, CI e documentação, com justificativa por owner.
4. Evidências de testes positivos e negativos, incluindo snapshot exato.
5. Baseline e métricas posteriores realmente observadas, sem extrapolação.
6. Findings da revisão independente e sua resolução.
7. Limitações de host, GitHub, CI, isolamento, custo ou evidência.
8. Itens adiados e motivo, com owner e próximo passo.
9. Estado de aceitação e autoridade pendente para qualquer efeito externo.

**Direção final:** o PentaPRO deve evoluir para uma fábrica capaz de absorver mais trabalho paralelo, mas sua unidade de confiança continua sendo a mudança integrada, verificada e rastreável. O objetivo não é maximizar a quantidade de agentes ou PRs; é aumentar a entrega válida por unidade de tempo e custo, mantendo risco e retrabalho sob controle.
