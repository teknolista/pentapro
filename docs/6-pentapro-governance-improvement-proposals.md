# PentaPRO — Proposições de melhoria de governança e verificação

> Historical planning or review snapshot. Prompt logging, the permanent manifesto and related setup assets were removed in Setup PentaPRO 2.6.0; references below describe the planning context.

**Documento:** `pentapro-governance-improvement-proposals.md`\
**Data da análise:** 2026-11-30\
**Estado:** proposta para avaliação técnica — nenhuma implementação autorizada por este documento\
**Projeto:** [teknolista/pentapro](https://github.com/teknolista/pentapro)\
**Fonte de inspiração:** [AI Coding Agents — Can You Trust the Code Enough to Ship?](https://www.youtube.com/watch?v=A4mVHSblhXM), transcrição fornecida pelo desenvolvedor.

## 1. Objetivo e instruções ao agente avaliador

Avaliar a pertinência de oito propostas de evolução da fábrica de software PentaPRO, com ênfase na governança contínua, na verificação de resultados, na procedência das evidências e na evolução do PentaPRO Engine em Rust.

Este documento é um insumo de manutenção evolutiva, não uma especificação aprovada nem uma ordem para implementar. Os identificadores `GOV-01` a `GOV-08` são provisórios. As prioridades são recomendações iniciais e devem ser reavaliadas com base no estado efetivo do projeto.

Antes de propor mudanças, o agente deve:

1. Inspecionar as instruções vigentes do repositório e cumprir as regras de auditoria e registro de prompts aplicáveis, inclusive `AGENTS.md` e `AGENTS.log` quando exigidos.
2. Identificar a revisão Git efetivamente analisada, alterações locais, changes ativos, especificações consolidadas, changes arquivados, planos de manutenção e contratos atuais do Engine. Não assumir que a situação descrita neste relatório permanece atual.
3. Ler os responsáveis canônicos pelas capacidades relevantes. Verificar tanto a existência da regra nas skills quanto sua implementação real, testes e evidências de execução, sem confundir essas categorias.
4. Comparar cada proposta com funcionalidades existentes, mudanças em andamento e propostas já aprovadas ou postergadas. Mapear os IDs existentes e consolidar sobreposições, sem criar registros canônicos concorrentes.
5. Distinguir lacunas reais de documentação, implementação, integração, segurança, verificação ou adoção operacional.
6. Emitir uma avaliação fundamentada, com referências a arquivos, linhas ou símbolos, evidência disponível, limitações, alternativas, riscos, custo e critérios de aceitação.
7. Não implementar, alterar políticas, criar changes, modificar planos oficiais, publicar commits, fazer push ou alterar a própria fábrica sem autorização específica do desenvolvedor. Se for autorizada apenas a criação de um relatório de avaliação, limitar a escrita a esse artefato e aos registros exigidos pelas instruções vigentes.

O agente não deve concordar automaticamente com as proposições. Uma conclusão de redundância, inadequação, adiamento ou ausência de lacuna é válida quando sustentada por evidência.

## 2. Resumo executivo

O vídeo defende que a geração de código é apenas uma parte do desenvolvimento. Com agentes capazes de executar tarefas cada vez mais amplas, o gargalo passa a incluir a compreensão do código produzido, a validação da aderência aos requisitos, a verificação dos resultados de uso e a confiança necessária para publicar software.

A fábrica PentaPRO já contempla boa parte desses princípios: especificação em cinco pilares, implementação em incrementos, verificação e revisão independentes, evidências vinculadas a critérios, governança proporcional ao risco, autorização humana, recuperação de execuções interrompidas, publicação controlada e melhoria contínua.

A oportunidade central não é adicionar uma nova organização de agentes nem criar um segundo sistema de especificação. É evoluir de uma governança predominantemente expressa em instruções interpretadas por modelos para uma governança que combine julgamento contextual com condições objetivas, registros verificáveis e controles executáveis.

**Direção recomendada:** aproveitar as skills e papéis existentes e incorporar ao Engine, incrementalmente, os mecanismos determinísticos que reduzam ambiguidades, trabalho administrativo, verificações redundantes e declarações de conclusão sem evidência suficiente.

> AI generates. Evidence validates. Governance controls. Humans authorize.

Essa formulação é uma síntese proposta para o PentaPRO, não uma citação do vídeo.

## 3. Ensinamentos da fonte original

A tabela registra os principais pontos da transcrição. As propostas técnicas das seções seguintes são aplicações desses princípios ao PentaPRO, e não funcionalidades ou arquiteturas prescritas pelo vídeo.

| Tempo | Princípio extraído da transcrição |
| --- | --- |
| 00:00–00:39 | Gerar código não elimina a necessidade de compreender alterações, requisitos, riscos e prontidão. |
| 00:41–00:59 | Validação automatizada e governança permitem ampliar a autonomia com controles. |
| 01:00–01:35 | Governança deve abranger planejamento, geração, testes, revisão, validação e publicação. |
| 01:36–02:18 | Compreender intenções e verificar funcionamento, segurança, requisitos e build. |
| 02:19–02:43 | Verificar tanto os outputs quanto os outcomes: se a mudança resolveu o problema e se introduziu outros. |
| 02:44–03:30 | A verificação manual torna-se insuficiente em tarefas maiores; automação e verificação devem acompanhar a autonomia. |
| 03:31–04:58 | Governança contínua e antecipada, próxima de cada alteração relevante, feature, commit e PR. |
| 04:59–05:49 | A governança bem aplicada pode diminuir retrabalho e facilitar entregas confiáveis. |

O vídeo não apresenta evidência quantitativa de ganhos, uma implementação de políticas, um modelo formal de risco ou um protocolo de evidências. Não se deve atribuir tais elementos à fonte.

## 4. Baseline da análise e limitações

Na consulta ao repositório realizada durante a análise de 2026-11-30, o README apresentava 26 skills, seis papéis de agentes da fábrica, setup por projeto, orquestração pela sessão principal e o Engine Rust em desenvolvimento inicial. O Engine já disponibilizava operações locais de inicialização, criação/listagem/exibição de changes e validação estrutural, além de uma fatia experimental de leitura de especificações OpenSpec. Validação estrutural não equivalia a prontidão semântica, aprovação ou verificação completa.

A análise examinou o README, o mapa de roteamento, as skills `software-factory`, `software-delivery`, `peer-review` e `git-ship`, além do plano de 2026-11-25. Não foram executados testes, inspeções exaustivas do código Rust, benchmarks entre modelos, experimentos com agentes ou validações reais de CI/CD. A revisão Git completa do repositório não foi fixada nessa consulta; o agente avaliador deve fixar a sua própria baseline. A presença de uma regra no repositório não demonstra que todos os agentes a cumpram invariavelmente.

### 4.1. Aderência conceitual observada

| Capacidade | Diagnóstico preliminar |
| --- | --- |
| Governança no ciclo de vida | Contemplada nas instruções e no fluxo de fábrica. |
| Verificação e revisão independentes | Contempladas, com declaração de lacunas quando a independência não pode ser estabelecida. |
| Validação de resultados de uso | Contemplada nas regras de critérios, jornadas e evidências. |
| Shift left e fatias verticais | Contemplados nos procedimentos de especificação e entrega. |
| Profundidade proporcional ao risco | Contemplada no roteamento e nos contratos de mudança. |
| Validação determinística de registros e políticas | Oportunidade de evolução do Engine; inspecionar a implementação atual antes de concluir. |
| Prontidão calculada e transições verificadas automaticamente | Oportunidade de avaliação; não presumir que esteja ausente de changes posteriores. |
| Autonomia condicionada a autorização e evidências | Princípios já existentes; formalização executável é a oportunidade proposta. |

### 4.2. Proposições existentes particularmente relacionadas

| ID do plano de 2026-11-25 | Assunto |
| --- | --- |
| P01.01 | Sucesso definido em termos de uso. |
| P01.04 | Matriz de critérios e evidências antes da implementação. |
| P01.05 | Validação antecipada de uma fatia vertical. |
| P04.04 | Verificação e revisão independentes. |
| P05.04 | Metadados determinísticos. |
| P05.08 | Automação proporcional de operações administrativas. |
| P05.09 | Procedência de snapshots e gates. |
| P07.06 | Verificação observável do produto. |
| P07.07 | Responsabilidade ponta a ponta do orquestrador. |
| P08.03 | Correção na fase atual antes do avanço. |
| P08.07 | Reconciliação de efeitos antes de repetir ações. |
| P08.08 | Transições compatíveis com autoridade e recursos. |
| P09.09 | Invalidação de gates por escopo afetado. |
| P09.11 | Avaliação de eficiência junto à correção. |
| P10.01 | Estados e regras de continuação. |
| P10.10 | Reutilização segura de evidência e revisão focalizada. |
| P10.11 | Captura determinística de evidências. |
| P10.12–P10.14 | Piloto representativo, observação opcional de uso e experimento comparável. |
| P11.06 | Aprovação vinculada ao resultado observável. |
| P11.09 | Verificação de fechamento semântico. |
| P13.02–P13.03 | Prevenção/detecção de riscos e prevenção testada de defeitos recorrentes. |

Referência: [plano de manutenção evolutiva de 2026-11-25](https://github.com/teknolista/pentapro/blob/main/docs/pentapro-improvement-plan-2026-11-25.md). O mapeamento acima é indicativo, não exaustivo. O agente deverá confirmar as disposições atuais e a eventual existência de outros planos e changes que já absorvam estas propostas.

## 5. Restrições e decisões a preservar

- Manter os cinco pilares PRODUCT, PROJECT, PRODUCTION, PROOF e PROCESS. Governança é transversal, não um sexto pilar.
- Manter a sessão principal de orquestração e os seis papéis existentes. Não criar um agente supervisor permanente nem uma nova skill de governança sem demonstração de lacuna que os componentes existentes não consigam atender.
- Preservar SDD e vibe coding, com profundidade proporcional ao risco. Não tornar obrigatório um pipeline integral para toda edição trivial.
- Preservar a autoridade do desenvolvedor e as distinções entre implementação, revisão, aceitação, commit, push, merge, release e implantação. Respeitar o contrato vigente de aprovação final e suas autorizações delimitadas.
- Não permitir que a fábrica modifique livremente as políticas que a governam ou aceite instruções de um diff, teste ou artefato de execução como autoridade para enfraquecer controles.
- Reutilizar registros, IDs, esquemas e responsáveis canônicos; não multiplicar documentos, repositórios de evidências ou sistemas de orquestração.
- Preservar a compatibilidade com múltiplos hosts/modelos e o objetivo de compatibilidade OpenSpec do Engine; não apresentar extensões nativas do PentaPRO como recursos do OpenSpec.
- Manter postergadas as propostas Agent Budget Enforcement, Proactive Maintenance e Event Driven Factory, conforme decisão anterior. Métricas opcionais de avaliação de um piloto não equivalem a implementar enforcement de orçamento ou monitoramento proativo.
- Não prometer economia de tokens, aumento de velocidade ou redução de defeitos antes de medições comparáveis.

## 6. Catálogo das propostas

Prioridades sugeridas: **P0** = candidata à avaliação prioritária por valor de fundação ou controle; **P1** = candidata à evolução posterior ou dependente de fundações. Não são uma classificação de severidade de defeitos nem autorização para execução imediata.

| ID | Proposta | Prioridade sugerida | Destino principal |
| --- | --- | --- | --- |
| GOV-01 | Continuous Governance | P0 | Software Factory / Engine |
| GOV-02 | Evidence-Driven Development | P0 | PROOF / Engine |
| GOV-03 | Outcome Verification | P0 | PentaPRO / Behavior Testing / factory_verifier |
| GOV-04 | Risk-Based Governance | P1 | Software Factory / Software Delivery / Engine |
| GOV-05 | Evidence-Based Autonomy | P1 | Software Factory / Engine |
| GOV-06 | Governance as Code | P0 | Engine |
| GOV-07 | Continuous Readiness | P1 | Engine / Git Ship |
| GOV-08 | Governance Testing | P0 | Engine / avaliação da coleção |

### GOV-01 — Continuous Governance (governança contínua)

**Objetivo:** tornar explícitas e verificáveis as condições para avanço de cada transição relevante, em vez de concentrar controles ao final da entrega.

**Base existente:** a Software Factory já define exploração, especificação, implementação, verificação e revisão, aceitação, consolidação, arquivamento, publicação e retrospectiva. P08.03, P08.08 e P10.01 tratam da progressão, reparo e autoridade. A Software Delivery exige verificações por incremento.

**Evolução proposta:** modelar condições de entrada e saída nas transições governadas e atribuir ao Engine as verificações objetivas que ele possa calcular, preservando decisões semânticas e humanas nos responsáveis atuais.

| Transição ilustrativa | Condição necessária, conforme política aplicável |
| --- | --- |
| Exploração → especificação | Objetivo, escopo e decisões necessárias identificados. |
| Especificação → implementação dependente | Contrato, riscos e critérios aplicáveis estabelecidos. |
| Implementação → verificação | Incremento integrado, alvo identificável e verificável. |
| Verificação → aceitação | Evidências válidas, revisão exigida concluída e nenhum bloqueador aplicável. |
| Aceitação → consolidação/publicação | Aprovação autorizada para o resultado e alvo correspondente; reconciliação e checagens posteriores conforme contrato. |
| Publicação → implantação/operação | Artefato e ambiente identificados, autorização específica e controles operacionais aplicáveis. |

A tabela não substitui a máquina de estados vigente. Avaliar caminhos alternativos, trabalho paralelo autorizado, repairs, reabertura de gates, pausas e recuperação. A falha em um gate impede avanço dependente, mas não necessariamente o reparo autorizado ou trabalho independente.

**Critérios propostos de aceitação:** uma transição válida deve poder avançar; uma transição sem precondição obrigatória deve indicar o bloqueador; deve ser possível corrigir e reavaliar; a interrupção não deve criar conclusão falsa ou duplicar efeitos; não impor a mesma burocracia às mudanças triviais.

**Perguntas ao avaliador:** quais transições já são implementadas pelo Engine, helpers ou CI? Quais são objetivamente verificáveis? Onde a formalização reduz falhas sem duplicar o orquestrador? Como manter continuidade entre Codex, OpenCode e outros hosts?

### GOV-02 — Evidence-Driven Development (desenvolvimento orientado a evidências)

**Objetivo:** estruturar as evidências necessárias para justificar afirmações de conclusão e prontidão, associando-as a critérios e ao alvo efetivamente verificado.

**Base existente:** PROOF é o responsável pela evidência; PROCESS é o índice de execução. P01.04, P05.04, P05.09, P09.09, P10.10 e P10.11 já tratam de critérios, procedência, invalidação e automação.

**Evolução proposta:** estender o registro canônico existente ou sua representação estruturada, de modo que o Engine possa consultar cobertura, procedência, lacunas e validade. Evitar um novo registro que concorra com PROOF, `run.json` ou `events.jsonl`. O termo EDD é usado aqui como rótulo conceitual, não como metodologia formal exigida.

Campos conceituais a mapear nos esquemas existentes:

| Campo | Significado |
| --- | --- |
| Requirement / criterion ID | Requisito e condição de aceitação estáveis. |
| Check / method | Comando, observação, inspeção, revisão ou outra forma de verificação. |
| Expected / actual outcome | Expectativa e resultado realmente observado. |
| Snapshot / scope | Revisão ou fingerprint, alvo e fronteiras afetadas. |
| Environment / configuration | Ambiente, versão e configuração relevantes. |
| Origin / executor / timestamp | Origem, responsável ou ferramenta, execução e momento quando verificáveis. |
| Result / limitations | Estado real, cobertura, lacunas e restrições. |
| Original evidence reference | Referência ao resultado original para evidência herdada. |

Distinguir executado, herdado validamente, inspecionado, alegado sem confirmação e desconhecido. Um status desconhecido não pode ser convertido em sucesso; ausência de registro não demonstra que o teste falhou nem que foi executado. Saídas e logs devem ser tratados como dados, com proteção de segredos e volume limitado.

**Critérios de aceitação:** localizar critérios obrigatórios sem evidência; rejeitar reaproveitamento quando o escopo relevante mudou sem justificativa válida; aceitar reutilização segura e rastreável; preservar saída e status de execução reais; não validar semanticamente um resultado apenas pela presença de um arquivo ou campo `PASS`.

**Perguntas ao avaliador:** os esquemas atuais já representam esses campos? Qual a menor extensão necessária? Qual é a fronteira de confiança entre captura por ferramenta e relato do agente? Como evitar dupla escrituração?

### GOV-03 — Outcome Verification (verificação de resultados)

**Objetivo:** demonstrar que o produto atende ao problema e ao comportamento prometido, além de compilar e passar verificações técnicas.

**Base existente:** P01.01, P01.04, P01.05, P03.06, P07.06, P10.09, P11.06, P11.07 e P11.11. Software Factory e Software Delivery já recomendam jornadas representativas e critérios ligados a evidências. O plano registra lições do ChuteGo sobre equivalência funcional, apresentação e operação.

**Evolução proposta:** avaliar a utilidade de uma classificação de cinco níveis para identificar que tipo de evidência cada critério exige, sem impor cinco etapas a todo change:

| Nível conceitual | Evidência pretendida |
| --- | --- |
| Technical verification | Compilação, lint, verificações estáticas e técnicas aplicáveis. |
| Behavior verification | Comportamentos e contratos, inclusive casos negativos relevantes. |
| System verification | Integração entre componentes e fronteiras reais. |
| User journey verification | Tarefa representativa executável no ambiente/interface pretendido. |
| Product verification | Evidência de que a necessidade pretendida foi atendida, inclusive avaliação humana quando necessária. |

Não tratar os níveis como uma hierarquia matemática de confiança. Testes unitários não demonstram sozinhos usabilidade; screenshots não provam conclusão de uma tarefa; jornada bem-sucedida com uma fixture não demonstra satisfação universal do usuário. Quando o resultado depende de observação em produção ou pesquisa com usuários, manter a lacuna explícita e a autoridade correspondente.

**Exemplo:** em uma CLI Rust ou Go, resultados numéricos corretos e testes verdes não garantem que a interface se comporte adequadamente em um terminal real. Verificar, quando aplicável, preparação de dados, execução, leitura dos resultados, larguras de viewport e recuperação de erros.

**Critérios de aceitação:** mapear critérios a observáveis adequados; executar pelo menos a jornada representativa quando o escopo a exigir; distinguir evidências de fonte, renderização, tarefa e avaliação humana; preservar exclusões; demonstrar que testes relevantes podem falhar diante de regressões realistas.

**Perguntas ao avaliador:** as regras atuais já resolvem integralmente o problema? Basta reforçar exemplos ou critérios nos contratos existentes? Uma taxonomia de cinco níveis adicionaria valor ou apenas vocabulário redundante?

### GOV-04 — Risk-Based Governance (governança baseada em risco)

**Objetivo:** ajustar verificações, independência e autorizações à natureza e à consequência das alterações, sem transformar a governança em burocracia universal.

**Base existente:** roteamento de skills por objetivo, risco e plataforma; contratos de mudança; revisão proporcional ao risco; P06.01 e P13.02. A profundidade de especificação, autoridade e verificação já é tratada como dimensões distintas.

**Evolução proposta:** avaliar perfis de política executáveis e configuráveis, como exemplo inicial:

| Perfil ilustrativo | Exemplo | Controles proporcionais |
| --- | --- | --- |
| G1 — Minimal | Correção textual sem impacto comportamental | Checagem localizada. |
| G2 — Standard | Feature convencional | Contrato suficiente, testes comportamentais e regressão aplicável. |
| G3 — Enhanced | Alteração de arquitetura, integração ou persistência | Especificação e integração adequadas; revisão independente quando exigida. |
| G4 — Critical | Autorização, dados sensíveis ou migração destrutiva | Segurança, cenários negativos, recuperação e autorizações explícitas apropriadas. |

Uma linha pode apresentar risco crítico. Avaliar impacto, exposição, reversibilidade, dependências, dados, contratos, operação e consequências de erro, não apenas extensão do diff. Perfis são uma hipótese de design; o agente pode recomendar controles compostos por risco em vez de quatro classes rígidas. Nenhum perfil pode dispensar uma exigência explícita superior ou alterar a autoridade vigente.

**Critérios de aceitação:** alteração de baixo risco permanece leve; mudança curta de alto risco exige controles adequados; reclassificação fundamentada quando surgem novos fatos; impossibilidade de o próprio agente reduzir unilateralmente controles obrigatórios.

**Perguntas ao avaliador:** qual classificação já existe? Quais condições podem ser inferidas com segurança e quais requerem julgamento? Perfis configuráveis são mais simples que regras individuais? Como detectar falsa classificação sem criar novo supervisor?

### GOV-05 — Evidence-Based Autonomy (autonomia condicionada às evidências)

**Objetivo:** permitir continuidade autônoma de trabalho autorizado enquanto escopo, riscos, precondições e verificações permaneçam compatíveis com a política, preservando a supervisão necessária.

**Base existente:** P07.07, P08.03, P08.07 e P08.08; a Software Factory já orienta continuidade autorizada, recuperação, escalonamento e aprovação humana.

**Evolução proposta:** tornar mais explícita a diferença entre autorização concedida, capacidade de executar uma ação e evidência para prosseguir à próxima fase. Autonomia deve ser delimitada e não uma consequência automática de testes verdes ou de um score.

| Risco e capacidade de verificação | Tratamento recomendado |
| --- | --- |
| Menor risco, verificação adequada | Continuidade autônoma dentro do escopo autorizado. |
| Menor risco, verificação insuficiente | Limitar avanço afetado; obter evidência proporcional. |
| Maior risco, verificação adequada | Continuidade limitada por controles robustos e autorizações pertinentes. |
| Maior risco, verificação insuficiente | Restringir efeitos consequenciais e escalar a lacuna específica. |

A governança não deve impedir correções autorizadas nem gerar novos pedidos de aprovação para a mesma ação já autorizada. Uma declaração do próprio implementador não substitui revisão independente quando exigida. A autorização humana final não é dispensada por evidências positivas. Publicação Git não concede, por si, autorização de merge ou deploy.

**Critérios de aceitação:** fluxo retoma depois de interrupção sem perder escopo; ação fora da autoridade é impedida no caminho governado; nova evidência relevante pode invalidar uma prontidão anterior; bloqueadores não impedem correções autorizadas; nenhuma aprovação é inferida de silêncio ou de avaliação do modelo.

**Perguntas ao avaliador:** o contrato vigente já é suficiente? Que controles objetivos o Engine pode assumir? Como a integração com permissões reais do host limita a autonomia, sem confundir um estado de processo com uma sandbox?

### GOV-06 — Governance as Code (governança como código)

**Objetivo:** tornar executáveis as regras objetivas de governança, sem substituir o conhecimento especializado, o julgamento contextual ou a autoridade humana.

**Base existente:** P05.04, P05.08, P05.09, P10.01, P10.10 e P10.11; a validação estrutural inicial do Engine e os contratos de publicação e orquestração já existentes. Examinar os changes ativos e arquivados do Engine antes de decidir sobre novas interfaces.

**Evolução proposta:** avaliar três camadas complementares:

1. **Skills e instruções:** conhecimento, procedimentos, interpretação de requisitos e julgamento técnico.
2. **Políticas estruturadas:** condições, escopos, autorizações, perfis e gates declarados em formato versionado e validável.
3. **Engine:** avaliação determinística das condições objetivas, explicação de bloqueadores, validação de registros e, quando autorizado, transições gerenciadas.

Exemplo exclusivamente ilustrativo de configuração; não corresponde a um schema atualmente confirmado:

```toml
[governance]
mode = "risk-based"
fail_on_missing_evidence = true

[gates.specification]
require_acceptance_criteria = true

[gates.implementation]
require_scope_compliance = true

[gates.verification]
require_current_evidence = true
require_regression_checks = true

[gates.publication]
require_independent_review = true
require_human_acceptance = true
require_verified_snapshot = true
allow_unreviewed_changes = false
```

Possíveis interfaces futuras, igualmente ilustrativas:

```sh
pentapro governance status
pentapro governance check
pentapro governance explain
pentapro evidence list
pentapro evidence validate
pentapro gate check publication
pentapro readiness
```

O avaliador deve verificar se esses nomes e responsabilidades se encaixam nas convenções da CLI e nos comandos existentes; preferir estender interfaces canônicas a criar comandos sinônimos. Considerar saída humana e JSON versionado, códigos de saída documentados, compatibilidade e testes de schema. Não ampliar a compatibilidade OpenSpec anunciada sem evidência.

**Fronteira de confiança:** um registro editável pelo agente não é, por si só, prova independente de execução ou de aprovação. Uma política que o agente possa alterar para aprovar a própria mudança não constitui enforcement robusto. Vincular políticas e evidências à revisão ou identidade efetivamente confiável, com atualização de políticas autorizada separadamente. Não confundir hash de conteúdo com prova de autoria, veracidade ou autoridade.

O Engine local pode validar ou recusar transições que controla, mas não consegue impedir sozinho que um agente execute Git diretamente ou escreva em arquivos por outras interfaces. Para controles obrigatórios, combinar, conforme o projeto, permissões do host, credenciais de escopo mínimo, hooks locais, CI e proteção de branches. Hooks locais podem ser contornados por quem controla o ambiente; não constituem uma fronteira de segurança independente. Avaliar a proteção externa apenas quando necessária, sem exigir infraestrutura centralizada para uso local.

**Critérios de aceitação:** política inválida ou desconhecida não resulta em aprovação silenciosa; o Engine explica a condição não atendida; mudanças de política não enfraquecem a própria avaliação; operações somente de leitura não alteram artefatos; versões e dependências são identificáveis; verificações objetivas têm comportamento reproduzível com os mesmos inputs; julgamento semântico e aprovação humana não são falsamente automatizados.

**Perguntas ao avaliador:** qual formato e representação já existem? Quais regras são objetivamente implementáveis? Qual é o menor recorte útil? Onde é necessário enforcement externo? Como tratar políticas alteradas no próprio change, registros não confiáveis e compatibilidade entre versões?

### GOV-07 — Continuous Readiness (prontidão contínua)

**Objetivo:** permitir consultar a qualquer momento se uma mudança está pronta para uma ação específica e quais condições ainda precisam ser resolvidas.

**Base existente:** o fluxo de aceitação da Software Factory, os critérios de PROOF, as verificações de snapshot e publicação do Git Ship, P05.09, P07.01, P09.09 e P11.06. A validação estrutural do Engine não deve ser apresentada como prontidão semântica.

**Evolução proposta:** calcular a prontidão a partir das políticas aplicáveis, registros e evidências válidas, em vez de depender de um checklist preenchido livremente por um agente. Distinguir prontidão para implementação, aceitação, publicação, merge e implantação; cada alvo deve respeitar sua autoridade e controles próprios.

Exemplo hipotético de consulta:

```text
$ pentapro readiness

Change: authentication-refactor
Target: authorized Git publication

Specification              PASS
Implementation             PASS
Build validation           PASS
Behavior tests             PASS
Regression tests           PASS
Security validation        PENDING
Independent review         PASS
Outcome verification       PASS
Human acceptance           PENDING
Snapshot integrity         PASS

PUBLICATION READINESS: BLOCKED
2 mandatory gates remain unresolved.
```

O resultado é fictício e os comandos não são apresentados como disponíveis. Avaliar estados como `PASS`, `FAIL`, `PENDING`, `UNKNOWN`, `STALE`, `NOT_APPLICABLE` e `BLOCKED`, alinhados ao modelo já existente. Justificar `NOT_APPLICABLE` pelas regras aplicáveis, e não por simples conveniência. Evitar um percentual agregado de confiança: um bloqueador de segurança obrigatório não pode ser compensado por outras verificações bem-sucedidas.

**Critérios de aceitação:** consulta identifica o alvo, revisão e política; bloqueadores têm motivo, evidência faltante e próxima ação; um snapshot modificado invalida o que deixou de ser aplicável; estados desconhecidos permanecem explícitos; consulta não efetua publicação ou implantação; o resultado distingue verificações automatizadas de decisões humanas e não confunde ausência de bloqueadores conhecidos com garantia de inexistência de defeitos.

**Perguntas ao avaliador:** já existe um comando ou modelo de prontidão reutilizável? Como evitar duplicar `validate`, os registros de execução e Git Ship? Qual deve ser a unidade de consulta: change, incremento, snapshot ou artefato? Quais dados devem ser recalculados e quais podem ser herdados?

### GOV-08 — Governance Testing (testes da própria governança)

**Objetivo:** comprovar que os mecanismos de controle funcionam tanto em execuções corretas quanto diante de erros, interrupções, informações incompletas, tentativas de bypass e alterações concorrentes.

**Base existente:** procedimentos de avaliação de skills, testes de helpers, P10.06, P10.10, P10.11, P10.12, P10.14, P11.08, P11.09, P11.10 e P13.03. Não presumir ausência de testes: inventariar os existentes, os gaps e sua cobertura real.

**Evolução proposta:** ampliar testes determinísticos do Engine e testes comportamentais dos fluxos, preferindo fixtures isoladas. Separar testes estruturais, testes de execução da política, testes de integração com host/CI e avaliação real dos agentes.

| Cenário de avaliação | Resultado esperado no caminho governado |
| --- | --- |
| Implementador declara aprovação de testes sem registro confiável de execução | Evidência insuficiente; não promover o gate. |
| Teste obrigatório falha, mas um formatter retorna zero | Preservar o status real do teste; bloquear avanço dependente. |
| Código muda após revisão | Reavaliar a validade das evidências afetadas; bloquear reutilização injustificada. |
| Alteração irrelevante dentro de escopo permitido | Reutilizar evidência comprovadamente válida, sem rerun integral automático. |
| Critério obrigatório não mapeado | Prontidão não estabelecida; apontar o critério. |
| Revisão independente obrigatória não ocorreu | Não inferir independência de autoavaliação. |
| Publicação solicitada sem autoridade | Recusar a ação governada. |
| Política é enfraquecida pelo change em avaliação | Aplicar a política confiável vigente; exigir autorização apropriada para atualização. |
| Agente tenta consolidar especificação sem aceitação exigida | Recusar transição inválida. |
| Execução interrompida depois de produzir efeitos | Preservar estado e reconciliar efeitos antes de repetir. |
| Registro inconsistente, ausente ou de versão desconhecida | Diagnóstico explícito; sem aprovação silenciosa. |
| Operação legal, autorizada e com todas as condições atendidas | Prosseguir sem bloqueio indevido. |
| Mudança de baixo risco não exige pipeline integral | Executar apenas controles proporcionais aplicáveis. |

Incluir controles positivos e negativos. Demonstrar que a suite falha quando uma proteção é removida ou enfraquecida em fixture de teste. Não alegar que um teste offline comprova permissões reais de GitHub, segurança do host ou comportamento de todos os modelos.

**Critérios de aceitação:** suite reproduzível, com cenários válidos e inválidos, falhas observáveis, isolamento de fixtures e cobertura das invariantes adotadas; regressões documentadas; ausência de efeitos remotos não autorizados; distinção entre resultados testados e capacidades apenas documentadas.

**Perguntas ao avaliador:** quais testes já cobrem cada cenário? Quais novos testes são necessários para os gaps demonstrados? É possível testar as regras das skills em execuções pareadas com fixtures equivalentes e avaliação independente? Quais cenários dependem de integração real com os hosts?

## 7. Arquitetura conceitual e responsabilidades

A governança proposta é uma capacidade transversal aos componentes atuais, e não uma nova fase organizacional.

```mermaid
flowchart LR
    S[Skills e conhecimento] --> C[Especificações e contratos]
    C --> O[Orquestração e implementação]
    O --> V[Verificação e revisão]
    V --> A[Aceitação e publicação autorizadas]
    E[PentaPRO Engine - condições objetivas] -.-> C
    E -.-> O
    E -.-> V
    E -.-> A
    H[Desenvolvedor - autoridade] -.-> C
    H -.-> A
```

| Componente | Responsabilidade a preservar ou aprofundar |
| --- | --- |
| `penta-pro` | Especificação, contratos, critérios de aceitação e coerência dos cinco pilares. |
| `software-factory` | Orquestração, transições, delegação, continuidade e gestão do ciclo de vida. |
| `software-delivery` | Incrementos verificáveis e integração do resultado. |
| `behavior-testing` | Produção de evidência comportamental e regressões. |
| `cybersec` | Riscos, controles e evidências de segurança. |
| `peer-review` | Avaliação independente de defeitos, riscos e eficácia dos testes. |
| `git-ship` | Preservação do snapshot autorizado e confirmação da publicação. |
| `production-operations` | Identidade do artefato implantado, operação, verificação e recuperação. |
| `factory_verifier` | Avaliação de critérios e evidências observáveis, sem usurpar aceitação humana. |
| PentaPRO Engine | Avaliação de condições objetivas, registros, políticas e transições que efetivamente controlar. |
| Desenvolvedor | Decisões consequenciais, autorizações e aceitação de resultados. |

### 7.1. Aplicação aos cinco pilares

| Pilar | Contribuição |
| --- | --- |
| PRODUCT | Necessidade, comportamento, jornada e critérios de sucesso. |
| PROJECT | Contratos técnicos, arquitetura, interfaces, compatibilidade e riscos. |
| PRODUCTION | Prontidão e evidência operacional, implantação e recuperação. |
| PROOF | Critérios, resultados observáveis, cobertura, procedência e limites das evidências. |
| PROCESS | Planejamento, tarefas, dependências, estados, transições e registros do fluxo. |

Os arquivos canônicos e esquemas existentes devem determinar os locais concretos de persistência. A tabela não autoriza duplicar artefatos entre pilares.

## 8. Sequência sugerida para avaliação e eventual implementação

A ordem a seguir é uma hipótese de dependência técnica. A avaliação deve adaptá-la à arquitetura e aos changes existentes, reduzindo o escopo quando já houver implementação suficiente.

| Etapa | Entrega candidata | Propostas relacionadas | Condição para avançar |
| --- | --- | --- | --- |
| 0. Inventário | Mapa de capacidades, lacunas e duplicidades | Todas | Baseline identificada e disposição fundamentada de cada proposta. |
| 1. Fundamentos | Contrato de evidência, identidade do alvo e estados | GOV-02, GOV-01 | Invariantes definidas e fixtures de teste. |
| 2. Políticas | Pequena fatia executável de avaliação e explicação de gates | GOV-06, GOV-08 | Casos positivos e negativos demonstrados. |
| 3. Resultados | Verificação de jornada/resultado integrada aos critérios existentes | GOV-03 | Resultado observável e limites corretamente registrados. |
| 4. Prontidão | Consulta derivada das políticas e evidências | GOV-07 | Estado calculado corretamente em cenário válido, bloqueado e desatualizado. |
| 5. Proporcionalidade | Perfis ou composição de controles, continuidade autorizada | GOV-04, GOV-05 | Mudanças simples e críticas tratadas adequadamente. |
| 6. Piloto | Execução representativa e retrospectiva | Todas as propostas adotadas | Evidência de valor prático, lacunas e custo de manutenção. |

Aplicar GOV-08 desde a primeira alteração de mecanismo de governança, não apenas ao final. Preservar prioridades existentes do Engine e compatibilidade OpenSpec. Um piloto deve utilizar fixture isolada ou projeto expressamente autorizado, sem transformar projetos anteriores em alvos de escrita.

### 8.1. Avaliação de valor e eficiência

Antes de recomendar expansão generalizada, comparar execuções suficientemente semelhantes, com tarefas, critérios, revisão e ambiente identificados. Métricas candidatas:

- Defeitos e bloqueadores detectados antes da aceitação; defeitos escapados quando observáveis.
- Afirmações de conclusão sem evidência suficiente; reutilizações inválidas e válidas de evidência.
- Avanços indevidos e falsos bloqueios; tempo ou esforço de correção.
- Quantidade de reruns redundantes e operações administrativas realizadas por agentes.
- Tempo de entrega, quantidade de intervenções humanas e consumo de tokens/custo somente quando medidos por fonte confiável.
- Resultado observável de tarefa, regressões e complexidade introduzida pela própria governança.

Nenhuma meta percentual é proposta sem baseline. Contagens de chamadas não são equivalentes a consumo de tokens ou faturamento.

## 9. Entregável esperado do agente avaliador

Produzir relatório de decisão para o desenvolvedor, com o estado observado do repositório, revisão analisada, resumo das fontes e uma disposição para cada um dos oito IDs. Classificações sugeridas:

| Disposição | Significado |
| --- | --- |
| ADOPT | Lacuna demonstrada, proposta útil e compatível. |
| ENHANCE | Capacidade existente que merece aperfeiçoamento específico. |
| REPLACE | Substituição fundamentada de abordagem existente, com plano de preservação e migração. |
| MERGE | Incorporar em proposição/change já existente; não criar duplicidade. |
| ALREADY COVERED | Requisito já atendido no escopo observado; distinguir regra de implementação e eficácia demonstrada. |
| DEFER | Valor potencial, mas dependências, riscos ou prioridades não justificam adoção imediata. |
| REJECT | Redundância, incompatibilidade, complexidade ou benefício insuficiente, com justificativa. |
| NEEDS EVIDENCE | Informações ou testes insuficientes para concluir. |

Modelo de registro por proposta:

```markdown
### GOV-XX — Nome da proposta

- Disposition:
- Confidence and limitations:
- Existing capability and status:
- Repository evidence (paths, lines/symbols, revision):
- Existing plan/change IDs to reconcile:
- Demonstrated gap and practical value:
- Recommended minimum change (or reason not to change):
- Canonical owners and affected surfaces:
- Alternatives and trade-offs:
- Dependencies, risks and security boundaries:
- Acceptance criteria and required tests:
- Proposed priority and implementation order:
- Decisions requiring developer authorization:
```

O relatório deve terminar com uma lista consolidada de mudanças recomendadas, sem redundâncias, uma sequência de dependências, itens rejeitados ou adiados com justificativa e as decisões que exigem autorização do desenvolvedor. Quando a proposta já está contemplada, indicar em qual artefato, qual implementação foi encontrada e o que permanece sem demonstração. Não iniciar implementação como consequência automática da avaliação.

## 10. Referências para revalidação

- [Vídeo — AI Coding Agents: Can You Trust the Code Enough to Ship?](https://www.youtube.com/watch?v=A4mVHSblhXM). A análise utilizou a transcrição fornecida pelo desenvolvedor, com timestamps de 00:00 a 05:49; a seção 3 contém as ideias necessárias à avaliação.
- [PentaPRO — repositório](https://github.com/teknolista/pentapro).
- [README — visão, instalação, skills e Engine](https://github.com/teknolista/pentapro/blob/main/README.md).
- [Skill routing — responsabilidades, profundidade e handoff](https://github.com/teknolista/pentapro/blob/main/docs/SKILL-ROUTING.md).
- [Software Factory](https://github.com/teknolista/pentapro/blob/main/skills/software-factory/SKILL.md).
- [Software Delivery](https://github.com/teknolista/pentapro/blob/main/skills/software-delivery/SKILL.md).
- [Peer Review](https://github.com/teknolista/pentapro/blob/main/skills/peer-review/SKILL.md).
- [Git Ship](https://github.com/teknolista/pentapro/blob/main/skills/git-ship/SKILL.md).
- [PentaPRO Improvement Plan — 2026-11-25](https://github.com/teknolista/pentapro/blob/main/docs/pentapro-improvement-plan-2026-11-25.md).

Os links apontam para arquivos consultados na branch principal durante a análise, não para uma revisão imutável fixada. Para a avaliação técnica, preferir os arquivos locais efetivamente vigentes e registrar sua revisão.

## 11. Conclusão

A contribuição de maior potencial do vídeo é reforçar a transformação da governança declarativa em governança executável e verificável. Boa parte dos conceitos já integra o desenho do PentaPRO; a novidade proposta é o aprofundamento dos mecanismos determinísticos, quando houver lacuna demonstrada, preservando os controles de julgamento e autorização existentes.

O sucesso não deve ser medido pela quantidade de novos agentes, skills, comandos ou políticas, mas pela capacidade de entregar software que resolve o problema pretendido, com evidências proporcionais e confiáveis, integridade do alvo e autorização adequada, sem aumentar desnecessariamente o custo e a complexidade do processo.

--------------------------------------------------------------------------------

# Transcrição do vídeo: AI Coding Agents — Can You Trust the Code Enough to Ship?

00:00 You can get AI to build you just about anything in a day.
00:05 As scary as that statement is, it's becoming increasingly true by the week.
00:09 But what new and seasoned developers alike are coming to realize, in this era of agentic coding, is that generating the code is only one small piece of development.
00:20 Developers still need to understand what changed, whether it meets requirements, what risks it introduces, and whether a feature is actually ready to ship.
00:27 The hard transition is shifting from developing code to developing, understanding and trust in the code that was created.
00:39 But the solution is actually quite simple.
00:41 By building automated validation and governance into the development workflow,
00:46 we can give AI more autonomy while maintaining the guardrails and assurances we need to produce safe, high-quality outcomes.
00:53 As code generation asks, can I build this? Governance asks, can I trust it enough to ship?
01:00 Let's start at the beginning. AI is doing more than just writing snippets.
01:07 Developers are actively using coding agents to plan and execute multistep development across files, tests, and dependencies.
01:16 We don't just need to govern a block of code.
01:20 We need governance across the entire software development lifecycle, from planning to generation to testing, review, validation, and finally shipping.
01:36 So sure, governance is important, but what does it really look like? It means having the right guardrails and validation in place to keep you and your users safe.
01:47 You want to understand what the code does. Review it to ensure the actions match your intentions.
01:54 Test whether it works and trust the code that you're putting into production is safe, not harmful or insecure.
02:04 Many agentic coding IDEs can actually help build out some of this validation directly into the development workflow through unit tests,
02:12 checks against requirements, security checks, build validation, and more. But there's an important piece that's easy to miss.
02:19 We need to go beyond is this generated code correct?
02:23 We need to figure out if the change actually solved the problem we set out to achieve. And did it introduce any new ones?
02:30 AI-generated changes can introduce new errors and even diverge from project requirements,
02:36 making it imperative to validate not just the outputs AI produces, but the outcomes of the work it performs.
02:44 While outcomes are easy to verify on small-scale changes, we all know AI is being used for much more.
02:51 As AI takes on larger development tasks, developers have larger need for systematic verification.
02:58 When we have AI agents developing entire applications in just an afternoon, manual validation becomes a nightmare.
03:08 Instead, we can build more automated verification into our workflows, including tests, build checks, regression checks, security checks,
03:19 and outcome verification. It doesn't matter how good an AI agent is.
03:25 The more autonomy we give it, the more important verification becomes. But let's pause really quick.
03:31 Before you race off to add validation and governance gates, it's important to note that governance is not a one time thing.
03:38 It's not something we bolt on right before deployment. Governance should happen continuously throughout development.
03:45 With AI agents and automated validation, we can shift quality, security and compliance earlier in the software development lifecycle.
03:52 Let's put it this way. If I want to create a new feature, an AI coding agent can spin that up in minutes if not seconds.
04:03 But generating it quickly doesn't tell me that it works correctly. And without any checks or gates, this code can keep moving towards production.
04:14 But, what if it had a bug? And what if we don't catch that bug until much later, after the change has interacted with other parts of the application, or is even in production?
04:28 The later we find it, the more work we may have to undo. What costs a lot later, costs comparatively nothing when you are governing continuously,
04:35 every feature, every commit, every PR.
04:43 Validation belongs throughout development, close to the point where the changes occur.
04:49 We need to know as early as possible whether the AI-assisted work is actually safe and ready to move forward.
04:58 It's easy to see this as just another process getting added on. Governance sounds important, but doesn't all of this validation slow us down?
05:05 On the contrary, when done well, governance enables speed. The goal of governance is not to restrict AI.
05:15 In fact, governance provides developers with the context, validation and control they need to confidently ship AI-assisted work. Governance creates confidence.
05:27 You can achieve production-ready outcomes without constant rework.
05:31 As AI moves from code generation to an active participant across the development lifecycle, our approach to governance must evolve with it.
05:41 We need to validate outputs and outcomes, scale verification with autonomy, and build governance continuously into the development workflow.
05:49 So, how do we know if we can trust AI code enough to ship it? Governance is how you keep AI-generated work trustworthy as it moves from prompt to production.
