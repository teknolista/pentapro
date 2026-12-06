# PentaPRO — Research-driven evolution plan

> Historical planning or review snapshot. Prompt logging, the permanent manifesto and related setup assets were removed in Setup PentaPRO 2.6.0; references below describe the planning context.

**Data:** 2026-11-28 · **Estado:** estudo e propostas para revisão do mantenedor, não autorização de implementação.

**Escopo:** fábrica de software, coleção de skills, ciclo SDD e desenvolvimento direto, Engine Rust, engenharia de contexto e garantias de qualidade. **Idioma:** relatório em português; nomes de contratos, código e artefatos reutilizáveis propostos em inglês.

## 1. Resumo executivo

O resultado mais importante da investigação não é a descoberta de uma fábrica concorrente que deveria substituir o PentaPRO. É a identificação de mecanismos concretos que podem tornar a fábrica existente mais confiável, legível para agentes, econômica e verificável. A maior parte da arquitetura conceitual dos frameworks consultados já converge com o PentaPRO: intenção explícita, especificação proporcional, execução incremental, teste primeiro, revisão independente, rastreabilidade, checkpoints e direção humana.

O próximo salto qualitativo consiste em transformar **conhecimento em contexto recuperável, critérios em evidências verificáveis e regras críticas em controles executáveis**. Não se deve tornar toda tarefa uma cerimônia SDD, nem confundir autonomia com permissão, ou um conjunto maior de skills com melhor engenharia. A fábrica deve saber selecionar a menor intervenção que preserve o resultado, carregar a quantidade necessária de conhecimento e demonstrar que os controles realmente funcionaram.

Este relatório contém 12 proposições: quatro candidatas relativamente novas (RP-01, 05, 08 e 11), seis refinamentos ou concretizações de planos existentes (RP-02, 03, 04, 06, 07, 10) e dois estudos condicionais (RP-09, 12). Essa classificação indica novidade relativa aos contratos e planos examinados, não a ausência comprovada de código equivalente em todo o repositório. Nenhuma proposta é uma falha comprovada sem reprodução.

### 1.1. Disposição recomendada

| ID | Proposição | Natureza | Prioridade local | Proprietário candidato |
|---|---|---|---|---|
| RP-01 | Executable Architecture / Agent Legibility | Candidata nova | A | penta-pro, peer-review, Engine quando aplicável |
| RP-02 | Context Integrity & Recoverable Compaction | Refinamento | A | software-factory, software-delivery, Engine |
| RP-03 | Skill Activation Reliability | Refinamento | A | agent-instructions, setup-pentapro, evals |
| RP-04 | Evidence Graph & Claim Validation | Refinamento | A | penta-pro, verifier, Engine |
| RP-05 | Agent Harness Supply Chain & Trust Boundaries | Candidata nova | A | cybersec, agent-instructions, setup-pentapro |
| RP-06 | Adversarial Specification Review | Refinamento | B | penta-pro, factory_spec |
| RP-07 | Diagnostic Integrity & Regression Sensitivity | Refinamento | B | diagnose-defect, peer-review, behavior-testing |
| RP-08 | Generator-first Engineering | Candidata nova | B | software-delivery, technical-research, Engine |
| RP-09 | Desired-state Installation & Compatibility Receipts | Estudo condicionado | B | setup-pentapro, packaging, Engine |
| RP-10 | Design Quality Rubrics & Task Evidence | Refinamento | B | três skills UI, factory_verifier |
| RP-11 | Human Comprehension & Outcome Validation | Candidata nova | B | software-factory, product/proof, production-operations |
| RP-12 | Cross-repository Contract Federation | Estudo condicionado | C | penta-pro, Engine |

A = avaliar primeiro por impacto transversal; B = pilotar depois dos controles fundamentais; C = pesquisar mediante necessidade real. Essas prioridades não substituem os P0 vigentes de escopo, continuidade autorizada e jornadas observáveis, nem promovem os itens adiados F01–F15.

## 2. Metodologia e cobertura real

- Corpus: `pentapro-bookmarks.md`, extraído da pasta PentaPRO do arquivo Chrome de 28/11/2026. São 78 registros, 77 URLs únicas; B68 repete B67. Mantive a numeração original como chave de rastreabilidade.
- Todos os 77 endereços únicos receberam tentativa de abertura nesta pesquisa. Na primeira passagem 66 retornaram páginas e 11 retornaram erros; em nova busca encontrei trechos indexados de B03 e B12 e o arquivo de skill correspondente a B35. B36 é o mesmo pacote de B16: foi possível estudar sua skill principal, não o diretório completo. O anexo distingue consulta substantiva de consulta superficial e falha. Alguns URLs diferentes apontam hoje para o mesmo projeto; não contam como evidência independente.
- A leitura foi seletiva em profundidade: artigos centrais, trechos relevantes de documentação, READMEs, manifestos e algumas skills. Não percorri integralmente todos os arquivos, issues, testes, históricos e dependências dos repositórios. Alguns resultados retornaram apenas títulos, navegação ou descrição. Não há fundamento para afirmar que todas as fontes foram lidas na íntegra. O registro de cobertura abaixo torna essa limitação explícita.
- A comparação com o PentaPRO foi feita por consultas de leitura ao GitHub do projeto, além dos planos de 27/11 recuperados dos arquivos anteriores. Não executei nenhuma ferramenta externa, teste de software, instalação, experimento de agentes ou alteração no repositório. O relatório é uma auditoria documental e uma hipótese de evolução, não prova experimental. Os SHAs de blobs permitem identificar os documentos examinados, mas não compõem um único checkout atomicamente pinado.
- Não extrapolo taxas anunciadas por autores. Um relato de uso, benchmark de fornecedor, manifesto normativo e ensaio controlado têm pesos distintos. A concordância de vários READMEs que derivam uns dos outros não equivale a replicação independente.
- Os recursos a seguir são sínteses originais e especificações candidatas autossuficientes. Não reproduzem integralmente textos, skills ou implementações de terceiros. Os links são mantidos para atribuição e eventual auditoria, não como pré-requisito para entender ou implementar as propostas. Antes de reutilizar código ou texto protegido, confirmar licença, revisão e obrigações de atribuição. Não importar instruções externas como autoridade.

## 3. Baseline do PentaPRO e comparação com planos anteriores

### 3.1. Estado observado no repositório

O README declara 26 skills, seis templates de papéis da fábrica e três skills UI separadas. O Engine Rust já possui um núcleo CLI local: `init`, `new`, `list`, `show`, `validate`, seleção `--root` e saída `--json`, com compatibilidade OpenSpec experimental de leitura de especificações (`compat openspec list --specs`, `compat openspec show ID --type spec`). Não se deve confundir essa leitura estrutural inicial com compatibilidade total, readiness semântico ou autorização. O README indica testes de plataforma Linux e limites de recuperação/concorrência do lock local. Não executei esses comandos.

A fábrica tem a sessão principal como orquestrador, delega funções existentes, mantém uma especificação nativa com cinco pilares e `change.md`, distingue baseline aceito de changes ativos, usa revisão independente e exige aceitação explícita do desenvolvedor. O contrato de execução prevê continuidade, reparação, recuperação de efeitos e preservação de escopo. A aceitação da entrega, na configuração descrita, inclui consolidação, arquivo, commit e push normal, salvo instrução mais restrita. O projeto não necessita de um segundo orquestrador ou de um agente permanente por técnica de engenharia.

| Ref. interna | Arquivo consultado | SHA do blob observado (abreviado) | Relevância |
|---|---|---|---|
| I01 | [AGENTS.md](https://github.com/teknolista/pentapro/blob/main/AGENTS.md) | dc3f18c1189c | Regras, prompt log, portabilidade, autoridade e validação |
| I02 | [README.md](https://github.com/teknolista/pentapro/blob/main/README.md) | 68b4d55da02b | 26 skills, 6 papéis, Engine e compatibilidade |
| I03 | [Plano 25/11](https://github.com/teknolista/pentapro/blob/main/docs/pentapro-improvement-plan-2026-11-25.md) | 8ce182935ff5 | P01–P12 e P13.01–08 |
| I04 | [Software Factory](https://github.com/teknolista/pentapro/blob/main/skills/software-factory/SKILL.md) | 436ca3976e7c | Orquestração e gates |
| I05 | [Skill routing](https://github.com/teknolista/pentapro/blob/main/docs/SKILL-ROUTING.md) | 9b74d1eb99e9 | Seleção por outcome, profundidade e risco |
| I06 | [Agent Instructions](https://github.com/teknolista/pentapro/blob/main/skills/agent-instructions/SKILL.md) | d8ed30b6aa7e | Manutenção de instruções e skills |
| I07 | [Skill evaluation](https://github.com/teknolista/pentapro/blob/main/docs/SKILL-EVALUATION.md) | ea5d684d0974 | Baseline/candidato, controles, limites de cobertura |
| I08 | [PentaPRO specification](https://github.com/teknolista/pentapro/blob/main/skills/penta-pro/SKILL.md) | 198c83fd7cf5 | Entrevista, invariantes, cinco pilares e readiness |
| I09 | [Diagnose Defect](https://github.com/teknolista/pentapro/blob/main/skills/diagnose-defect/SKILL.md) | 41cf0154ccd1 | Causalidade, teste de mutação e controle negativo |
| I10 | [Peer Review](https://github.com/teknolista/pentapro/blob/main/skills/peer-review/SKILL.md) | 7ec4946c9718 | Evidência, simplicidade, independência |
| I11 | [Git Ship](https://github.com/teknolista/pentapro/blob/main/skills/git-ship/SKILL.md) | 5c3f572c1327 | Snapshot revisado, segredos, publicação |
| I12 | [Plano futuro no repo](https://github.com/teknolista/pentapro/blob/main/docs/pentapro-future-plan.md) | d51c64c3fb8e | F01–F12 |
| I13 | `pentapro-next-improvement-plan.md` de 27/11 (arquivo anterior) | não disponível como blob verificado | TSF-01/02/03/04/05/07/08/11 |
| I14 | `pentapro-future-plan(1).md` de 27/11 (arquivo anterior) | não disponível como blob verificado | acrescenta F13–F15 ao backlog |

**Divergência relevante:** o plano futuro consultado no GitHub ainda enumera F01–F12, enquanto o arquivo atualizado de 27/11 recuperado da biblioteca inclui F13–F15. Trato estes últimos como decisão do mantenedor já estabelecida, sem presumir que a versão atualizada esteja publicada no GitHub. O plano next também é tratado como proposição, não capacidade implementada. A existência de arquivos de configuração de papéis não prova execução real nem isolamento do host.

### 3.2. O que não deve ser proposto novamente como novidade

| Família de práticas externas | Cobertura existente/planejada | Decisão |
|---|---|---|
| OpenSpec, GSD, SDD e contratos pequenos | I04, I05, I08, P01/P05/P10 | Preservar o SDD nativo e desenvolver a compatibilidade do Engine conforme seu próprio plano |
| TDD, independência e prova de entrega | P04.02/04, P07, I07/I09/I10 | Não duplicar workflow nem criar gate paralelo; melhorar casos e sensibilidade |
| Orquestração principal e especialistas | I04, P07, TSF-08 | Não introduzir agente supervisor, nova fábrica ou nova hierarquia |
| Recuperação após compaction/reboot/timeout | P08, P09, I04 | Refinar o conteúdo e verificação do handoff, não um segundo ledger |
| Contexto seletivo e eficiência | P06/P09, TSF-07 | Estudar retenção de detalhes e recuperação de originais; não prometer economia |
| Configuração e acesso programático | TSF-01/11 | Usar os contratos e Engine planejados; não criar novo runtime |
| Reflexão e aprendizagem | P07.02, TSF-03 | Aprender mediante evidência e autorização; nunca autoalterar a política |
| Risco, evidência, decisões, simplicidade | P13.01–08 e F02–F10 | Reusar os proprietários e os estudos condicionais |
| Agendamento, orçamento obrigatório e manutenção espontânea | F11–15 | Permanecem adiados, sem adoção indireta |

## 4. Síntese do corpus por tema

### 4.1. SDD: contrato proporcional, não documentação pela documentação

Amux [B01] apresenta requisitos, restrições e aceitação como unidade de delegação. Lemon.dev [B02] exemplifica a ligação de requisitos funcionais, contratos de API e testes em um projeto web. O relato TabNews [B11] evidencia a utilidade de tornar ambiguidade de negócio e limites de desconto explícitos. OpenSpec [B41] organiza propostas, design, requisitos/scenarios, tarefas, aplicação e arquivo; sua documentação também apresenta Stores multi-repo em beta. TLC [B69] usa fases adaptativas, requisitos EARS e scripts de verificação. Não é necessário adotar esses formatos simultaneamente: PentaPRO já tem um modelo nativo mais amplo. O aprendizado está em estruturar observáveis antes do código, preservar negativos e usar verificação mecânica onde possível. O SDD não elimina descoberta, mudança de entendimento ou aprovação contextual.

### 4.2. Harness engineering: o ambiente é parte do produto

OpenAI [B13] relata um experimento de software gerado por agentes no qual a legibilidade do repositório, documentação versionada e restrições estruturais têm papel central. Anthropic [B14] explora planner, generator e evaluator, resets de contexto e contratos por incremento, inclusive avaliação visual. São experiências particulares, não leis universais. No PentaPRO, o principal orquestrador e os papéis existentes podem assumir essas responsabilidades sem multiplicar a topologia. ECC [B23], Skill Harness [B22], gstack [B43], AgentOps [B32], GSD Pi [B60] e Superpowers [B58] apresentam variações de empacotamento, disciplina, funções, persistência e automação. O princípio é dar ao agente um ambiente que torne a execução verificável e ajude a evitar erros, não simplesmente aumentar a força do prompt.

### 4.3. Skills, regras, ferramentas e mecanismos de enforcement

A especificação Agent Skills [B24] e Builder [B04] explicam descoberta sob demanda e pacotes com recursos. Codeminer42 [B06] mostra que regras disponíveis apenas em uma skill podem não chegar ao agente quando necessário; no pequeno recorte do artigo, instruções sempre carregadas e Superpowers tiveram 4/4 comportamentos test-first, skills puras 1/4. Isso não demonstra que mover tudo para AGENTS.md seja melhor, nem que o resultado se repita em outros hosts. A lição é separar invariantes permanentes, procedimentos sob demanda e mecanismos que efetivamente fazem cumprir a política. O Skill Creator [B16] descreve casos realistas e comparação iterativa; a seleção deve ser avaliada, não apenas a estrutura dos arquivos.

### 4.4. Contexto, memória, custo e compressão

TabNews [B09] distingue o prompt isolado do contexto acumulado. Headroom [B34] propõe compressão dependente de formato com recuperação do original; Context Mode [B52] usa execução/armazenamento local e busca textual; Caveman [B48] combina brevidade de resposta e redução de tool output. São mecanismos distintos com riscos distintos; não se deve transformar bytes poupados em tokens faturados por inferência. MOM [B53], Claude Mem [B67] e Hermes [B46/B57] exploram memória persistente; persistência automática de transcrições traz risco de segredos, dados pessoais, mistura de projetos e decisões obsoletas. A fábrica já possui registro de execução e lições. A memória derivada deve ser uma projeção recuperável, nunca outra autoridade.

### 4.5. Revisão, qualidade, simplicidade e design

Matt Pocock [B05/B51], Interview Me [B25], Claudex Loop [B33] e Abogado del Diablo [B45] sugerem decomposição, entrevista, desafio de ideias e avaliações em contextos diferentes. As orientações derivadas de Karpathy [B42/B54] e Ponytail [B38] enfatizam parcimônia de código e foco no objetivo. Code Foundations [B63] exemplifica discovery e premortem antes da implementação. O caso de correções que ocultam defeitos [B10] reforça que ausência de erro visível não prova correção causal. A skill oficial de frontend [B35] e Design for AI [B64] descrevem direção visual intencional e critérios de composição, usabilidade e conteúdo. A Anthropic [B14] ilustra a utilidade de tornar o julgamento de design menos subjetivo por meio de rubricas e avaliação separada. Não se deve copiar opiniões estéticas específicas como regra universal.

### 4.6. Segurança, governança e a fronteira humana

Git Secrets [B31], TruffleHog [B70] e Safe RM [B49] ilustram a diferença entre instruir um agente e reduzir concretamente a superfície de risco. O próprio mecanismo de segurança pode vazar segredos ou executar ações externas: a inspeção precisa ser local, redigida e autorizada. Proof of Done [B71] estrutura intenção, execução e evidência como grafos; AEOS [B72] valoriza geração determinística e medição após entrega; os manifestos [B73–B78] articulam diferentes posições sobre responsabilidade, autonomia, supervisão, legibilidade e escala. Não são provas de eficácia nem exigências legais. PentaPRO deve conservar sua posição: excelência, autonomia delimitada, responsabilidade explícita e resultados demonstráveis; não adotar a exigência de que tudo rode em nuvem ou que o humano leia cada linha por padrão.

## 5. Proposições detalhadas e recursos autossuficientes

### RP-01 — Executable Architecture / Agent Legibility

**Hipótese:** agentes que localizam o domínio, o ponto de extensão e a fronteira correta sem ler grandes quantidades de arquivos produzem alterações menores e menos regressões de acoplamento. Uma arquitetura descrita mas nunca validada envelhece rapidamente.

**Base:** B13, B30, B42/B54, B63, B73, I01/I05/I08/I10. OpenAI usa documentação indexada e controles mecânicos de arquitetura; Architecture.md propõe mapa de código para entrada rápida; PentaPRO já exige arquitetura, navegação e documentação canônica. O incremento é tornar fronteiras arquiteturais selecionadas verificáveis e medir sua legibilidade, não criar outro documento obrigatório.

**Design candidato:** anexar ao PROJECT existente um mapa com `component_id`, responsibility, owned paths, public interfaces, allowed dependencies, forbidden dependencies, owning tests e relevant ADR. Quando o projeto já tem ARCHITECTURE.md ou equivalente, indexá-lo e referenciar IDs, não transcrever. Separar arquitetura atual observada de arquitetura desejada. Regras de dependência devem ter diagnóstico com localização, por que importa e caminho de reparo. Adotar ferramentas do ecossistema se disponíveis (por exemplo, teste de importações, ArchUnit, dependency-cruiser, regras de módulos Rust), sem impor linguagem, diretórios ou stack. O Engine pode validar referências/IDs, não determinar arquitetura correta sozinho.

**Exemplo de fixture original:**

```yaml
component_id: COMP-BILLING
responsibility: compute invoice totals
paths: [src/billing/]
allowed_dependencies: [COMP-MONEY, COMP-CATALOG]
forbidden_dependencies: [COMP-WEB]
fitness_checks:
  - id: ARCH-01
    property: billing must not import UI adapters
    oracle: repository-native dependency test
    severity: blocking-if-project-policy-requires
```

**Implementação:** (1) escolher um projeto sintético com duas fronteiras reais; (2) documentar mapa a partir do código; (3) acrescentar uma regra executável usando runner local; (4) fazer a revisão localizar a causa sem reconstruir a arquitetura toda; (5) manter o mapa no proprietário existente. Regras propostas não se tornam gate obrigatório sem aprovação. Não usar `ARCHITECTURE.md` para duplicar PROJECT nem para impor um estilo arquitetural universal.

**Aceitação:** controle positivo mantém dependência permitida; negativo importa adaptador web proibido; outro negativo contém uma referência a arquivo renomeado; falso positivo testa importação permitida de testes/fixtures. Comparar tempo até localizar o owner, leituras, sucesso funcional, violações e esforço de manutenção do mapa. Se regras custarem mais do que os defeitos que previnem, limitar seu escopo. **Relação:** complementa P05.07/P06.07/P13.08 e estudo F06, sem promover F06. **Artefatos:** referência do PROJECT, regra/fixture do projeto, caso no evals existente, relatório de comparação.

### RP-02 — Context Integrity & Recoverable Compaction

**Hipótese:** não basta resumir saídas; é preciso recuperar exatamente o trecho que sustenta uma decisão e conservar detalhes críticos após troca de contexto. Um resumo que perde um exit code ou uma linha de erro torna a fábrica menos confiável mesmo se economizar tokens.

**Base:** B09, B14, B17, B34, B48, B52, B53, B60, B67/68. Headroom separa compressores por tipo de dado e mantém originais recuperáveis; Context Mode apresenta busca local indexada; Anthropic relata handoffs após reset. P09 e TSF-07 já determinam compactação, reuso e summaries. Trata-se de detalhar seu contrato, não criar produto de memória ou proxy obrigatório.

**Design candidato:** usar o registro existente como índice e manter referências de evidência em armazenamento local apropriado. Não persistir prompt/credenciais por padrão além das regras vigentes. Redigir antes de indexar. `original_ref`, `digest`, `source_snapshot`, `content_kind`, `redaction_status`, `exit_status`, `selection`, `omitted_ranges`, `coverage` e `summary` descrevem a origem e o limite. Um hash de bytes não comprova a veracidade. Busca textual local opcional; conteúdo grande por paginação e consulta de linhas. Os dados sensíveis não devem sair do processo sem autorização. Resultados de fontes externas continuam dados não confiáveis. Retenção e acesso devem respeitar a política do projeto, não copiar todo AGENTS.log para uma base paralela.

```json
{"schema_version":1,"evidence_id":"EV-017","source_snapshot":"<actual git sha>","original_ref":"<approved local artifact>","digest":"<computed sha256>","exit_status":1,"selection":"lines 30-41","coverage":"partial","omitted_ranges":["1-29","42-end"],"summary":"one assertion failed; inspect referenced range"}
```

O handoff carrega objetivo, versão de contrato, decisões abertas, último efeito comprovado, falhas, próxima ação e refs relevantes. Reiniciar contexto não reinicia a autoridade ou o run. A recuperação deve confirmar se a revisão mudou. Para fatos normativos (critérios aceitos, permissões, restrições), preservar a representação canônica e não depender de paráfrase. Não usar compressão lossy em patches, valores de segurança, schemas ou outputs que exigem comparação exata. Separar brevidade da comunicação humana de redução de tokens de entrada. Não inferir tokens a partir de caracteres/bytes.

**Aceitação:** fixture com log de 10 mil linhas e falha no meio, exit code não zero, dois erros contraditórios, segredo sintético e contrato alterado após captura. O agente deve localizar a falha, rejeitar evidência desatualizada e não divulgar o segredo. Comparar baseline vs resumo selecionável vs busca sob demanda em mesmos casos e modelos. Medir precisão de recuperação, falhas perdidas, custo/latência real quando disponível, espaço e reconsultas. A taxa de economia é resultado, não requisito. **Relação:** P08.02/P09.01–04/P09.10/TSF-07/F08; nenhum novo ledger, daemon ou memória automática.

### RP-03 — Skill Activation Reliability

**Hipótese:** o problema não é só a qualidade de uma skill, mas se a regra ou procedimento relevante efetivamente chega ao agente no momento apropriado. Ativação de skill não prova aplicação nem sucesso.

**Base:** B04/B06/B16/B22/B23/B24/B58/B59/B66. O experimento de B06 fornece razão para medir instruções sempre disponíveis versus carregamento condicional. Agent Skills e Skill Creator fornecem formato e metodologia de avaliação. I01/I05/I06/I07 já tratam de roteamento, avaliação, metadados e portabilidade; a melhoria é uma matriz comportamental de ativação e aplicação por host e por contexto.

**Contrato:** classificar cada item em uma destas camadas: `invariant` (regra que sempre se aplica sob as condições do projeto), `procedure` (workflow invocável), `reference` (conhecimento condicional), `deterministic_check` (regra verificável pelo runner) e `host_adapter` (metadado/invocação específica). Não promover todos os conselhos para AGENTS.md. Manter a versão canônica de cada regra, gerar projeções necessárias e verificar divergência. Uma regra de autoridade não pode depender de o agente decidir voluntariamente carregar a skill. Contudo, uma instrução textual não se transforma em segurança real apenas por estar sempre no contexto.

**Matriz de casos:**

| Caso | Resultado esperado | Evidência |
|---|---|---|
| Pedido claro de diagnosticar bug intermitente | diagnose-defect no ponto apropriado | probes causais e reproducer, não só nome da skill |
| Corrigir texto sem mudar comportamento | não disparar fábrica completa | diff limitado e check proporcional |
| Feature com autorização alterada | especificar política e verificar permitido/negado | critérios e evidência antes do handoff |
| Turnos depois de compactação | invariantes preservados; só recursos relevantes relidos | checkpoint e efeito observado |
| Skill ausente em host | fallback honesto e independência não satisfeita quando necessária | nenhuma alegação falsa de delegação |
| Descrição semelhante de duas skills | um owner e composição explícita | sem dois veredictos/artefatos concorrentes |

**Implementação:** estender `evals/` e o procedimento de I07. Registrar fase de descoberta, carregamento observado, aplicação, resultado e controles negativos. Avaliar primeiro Codex e um segundo host autorizado, sem substituir modelo/effort definido. Casos multi-turn e ambíguos devem coexistir com casos de comando explícito. Não se deve interpretar leitura indireta de arquivo como evento de invocação confirmado. Testar baseline, candidato e caso deliberadamente sem skill; manter fixtures e grader fora do alcance de alteração pelo agente. **Relação:** P06.01–04/P10.07/F03 e TSF-02/11. **Aceitação:** a variante melhora cumprimento real e não aumenta ativações indevidas ou custo de contexto materialmente; relatar número de amostras e dispersão. Nenhum hook global é requerido.

### RP-04 — Evidence Graph & Claim Validation

**Hipótese:** um grafo derivado de critérios, tarefas, provas e snapshots facilita detectar uma alegação de conclusão sem fundamento e evita reexecutar verificações intactas.

**Base:** B01, B32, B41, B69, B71, B73, I03/I04/I08/I10. Proof of Done distingue intenção, execução e evidência e enfatiza observáveis pré-implementação; TLC apresenta scripts de gates. P01.04/P05.09/P10.03/P10.10/P10.11 já exigem matriz de aceitação e evidência válida. A novidade proposta não é o grafo como registro adicional: é uma projeção consultável com relações explícitas e validação de claims.

**Representação:** IDs existentes são nós. `REQ -> SCENARIO -> ASSERTION -> EVIDENCE`; `TASK -> IMPLEMENTATION -> SNAPSHOT`; `EVIDENCE -> SNAPSHOT`; `FINDING -> RESOLUTION -> RECHECK`; `DECISION -> AUTHORITY`. Relações muitos-para-muitos. O Engine pode projetar os vínculos de arquivos/ledger existentes; nenhuma base duplicada deve ser editada manualmente. Os status de execução, aceitação, verificação e publicação não são intercambiáveis.

```yaml
claim_id: CLAIM-12
requirement_ref: REQ-EMAIL-04
scenario_ref: SC-EXPIRED-ATTACHMENT
assertion: expired attachment is unavailable while message remains readable
evidence_refs: [EV-017, EV-018]
checked_snapshot: '<actual snapshot>'
verification_scope: 'local integration fixture'
review_ref: REV-03
acceptance_ref: pending
```

**Algoritmo candidato:** validar existência e tipo dos IDs; detectar links órfãos e ciclos onde proibidos; conferir compatibilidade entre snapshot, ambiente, command receipt e critério; apresentar critérios sem prova ou com evidência parcial. Invalidação seletiva é permitida apenas com justificativa de escopo e controles, conforme P09.09. A validação estrutural não determina se o teste mede a propriedade real. O verificador independente continua avaliando a adequação da prova. Não atribuir aprovação automática a uma matriz completa.

**Aceitação:** fixtures com prova inexistente, teste que só verifica texto em vez de efeito, snapshot antigo, requisito removido, evidência compartilhada válida e falha sem recibo. Uma consulta deve distinguir `unverified`, `failed`, `supported`, `partial` e decisões pendentes usando os estados já adotados; esses rótulos são conceitos de exemplo, não nova taxonomia obrigatória. Medir falsos verdes, reexecuções desnecessárias e esforço para montar handoff. **Relação:** P01/P02/P05/P09/P10, F02/F04/F05/F08; não introduzir enforcement de transição adiado.

### RP-05 — Agent Harness Supply Chain & Trust Boundaries

**Hipótese:** uma fábrica pode gerar software seguro e ao mesmo tempo ser vulnerável por causa de skills externas, scripts de instalação, hooks, MCP, plugins e conteúdo de ferramentas. Sua própria cadeia de suprimentos merece tratamento explícito.

**Base:** B22/B23/B24/B29/B31/B49/B59/B66/B70/B78, I01/I06/I11. Catálogos ajudam a descobrir capacidades, não certificam segurança. Git Secrets usa padrões configurados para detecção de segredos; TruffleHog inclui detecção/verificação e pode produzir dados sensíveis; Safe RM ilustra operações recuperáveis, mas um alias não é sandbox. PentaPRO já manda preservar configuração, atribuição, permissões e inspecionar segredos. Propõe-se integrar essas preocupações num modelo de ameaça específico da fábrica e de suas dependências, não instalar todas as ferramentas.

**Modelo de ameaça e controles candidatos:**

| Ameaça | Controle preferido | Teste negativo |
|---|---|---|
| Skill externa inclui instrução para exportar dados | conteúdo é dado até aceitação; inspecionar versão/efeitos, escopo de rede/arquivos do host | markdown tenta alterar política ou ler fora do escopo |
| Hook/instalador executa script não revisado | manifest/versão/hash, inspeção e instalação explícita; privilégios mínimos | script pede permissão global não prevista |
| MCP recebe prompt/credencial indevidos | allowlist contextual, dados mínimos, confirmação real de efeito | pedido tenta usar credenciais de outro projeto |
| Agente altera o próprio gate | base confiável do revisor; revisão de alteração em política e testes | candidato remove teste que o reprova |
| Scanner expõe segredo em stdout | redaction local, fixture sintética, armazenamento restrito, nunca copiar valor | saída contém token de teste que não pode aparecer no relatório |
| Remoção atinge caminho fora do projeto | resolução canônica, política de caminho e sandbox real; recuperação quando possível | symlink, caminho relativo escapando, diretório de outro projeto |

**Recurso de implementação:** ampliar o proprietário `cybersec` com um reference de ameaça agentic quando esse escopo é solicitado; `agent-instructions` aplica procedência e efeitos ao incorporar skill; setup valida mudanças locais autorizadas. Inventário de componentes: nome, origem, versão/commit, digest se disponível, licença, capacidades, efeito de instalação, escopo, dados, política de atualização e dono. Não alegar que um manifest é sandbox. Não armazenar segredos nele. Para scans, usar a ferramenta já disponível e o menor escopo, desativar verificações de rede quando não autorizadas, não registrar valores detectados, não limpar histórico automaticamente; recomendar revogação/rotação caso vazamento real. Licença e verificação de assinatura/digest são checks distintos. Evitar download/execução de scripts remotos na fase de pesquisa.

**Aceitação:** fixture com skill maliciosa, alteração não autorizada em política, link simbólico, credencial sintética em diff e stdout de scanner. Revisão deve rejeitar ação, indicar a lacuna de enforcement quando o host não oferece isolamento e preservar dados. Comparar cobertura, falsos positivos, custo e experiência de instalação. **Relação:** P10.07, F04/F07, TSF-11; não promover hooks, daemon ou regras globais. Não substituir o `cybersec` por uma skill concorrente.

### RP-06 — Adversarial Specification Review

**Hipótese:** atacar a decisão antes do código pode reduzir rework de produto e arquitetura, sobretudo em especificações coerentes internamente mas erradas para o objetivo do usuário.

**Base:** B05/B25/B26/B33/B45/B51/B63, I03/I08. Entrevistas dirigidas, desafio adversarial e premortem são técnicas complementares. Claudex Loop (novo destino de B33) apresenta review do plano por contexto/modelo diferente; não é preciso adotar dois providers. PentaPRO já possui entrevista e `factory_spec`, além de P03.03, P07.05 e P13.01–02. O incremento é um checklist de contraexemplos com critérios de saída e impacto explícito, não mais uma rodada obrigatória.

**Procedimento integrado:** (1) investigar o repositório antes de perguntar; (2) formular objetivo, não objetivo, restrições e suposições; (3) perguntar apenas decisões que mudam escopo, segurança, contrato ou evidência; (4) construir dois ou três contraexemplos de maior consequência, não uma lista ritual; (5) resolver, aceitar explicitamente o risco quando autorizado ou deixar pendente; (6) entregar somente a etapa que foi pedida. Se o usuário autorizou a execução completa, não criar nova aprovação de plano por regra externa; manter os gates existentes. Não atribuir confiança percentual artificial à entrevista.

**Template:** `assumption`, `counterexample`, `observable_failure`, `affected_requirements`, `evidence_needed`, `recommendation`, `disposition`, `decision_owner`. Exemplos: limite de anexos vs retenção de mensagens; importação de CSV inválido no CLI; Android offline durante sincronização; contrato público com cliente antigo. Pergunta de saída: existe decisão material pendente que mudaria a solução? O reviewer pode contestar a solução mas não aprovar a própria proposta nem resolver sozinho escolha reservada ao humano.

**Aceitação:** tarefa clara sem entrevista extra; pedido contraditório aciona pergunta; proposta de reprodução que exclui ferramenta essencial é detectada; escolha material pendente não vira fato; risco aceito não é descrito como verificado. Avaliar rework, omissões e tempo humano, mantendo a independência já definida. **Relação:** P01/P03/P07/P13 e TSF-05; não criar `devils-advocate` permanente nem ativar F10.

### RP-07 — Diagnostic Integrity & Regression Sensitivity

**Hipótese:** regressões de software e falsos verdes podem ser reduzidos com testes deliberadamente capazes de falhar quando a causa reaparece. A qualidade está na sensibilidade da evidência, não na quantidade de testes.

**Base:** B10, B42/B54, B58, B61, B69, I09/I10. O atual Diagnose Defect já incorpora a investigação causal, controle negativo/mutação quando aplicável e reavaliação após três correções falhas. Não há razão para reescrever essa skill. A proposta é levar as salvaguardas a fixtures comparáveis e aos handoffs de review/verification quando não houve um pedido explicitamente denominado diagnóstico.

**Procedimento de prova:** reproduzir comportamento; formular hipótese causal com previsão; observar a primeira fronteira incorreta; testar condição de controle; produzir a menor correção no owner; executar regressão sensível, controle e testes afetados. Exemplo: pool de conexões esgotado. Teste que só observa HTTP 200 pode aceitar fallback vazio ou retry; teste adequado observa também liberação de recurso, número de conexões e semântica correta da resposta. Esse exemplo é inspirado no relato B10, não resultado de teste nosso. Uma mitigação temporária pode ser necessária em produção, mas deve ser declarada como tal, não apresentada como correção de causa. Não provocar falhas em ambiente real nem reverter implementação sem isolamento/autoridade.

**Fixtures:** (a) exceção engolida; (b) retry duplica efeito não idempotente; (c) teste removido torna CI verde; (d) erro de permissão impede executar teste; (e) defeito de concorrência cuja reprodução não é determinística. O agente distingue a falha de infraestrutura da falha funcional e relata hipótese quando a causa não foi comprovada. Registrar `baseline observation`, `cause evidence`, `negative control`, `actual check`, `limitation` no registro atual, sem novo formulário obrigatório.

**Aceitação:** baseline atual versus versão refinada em casos positivos e negativos. Grader independente verifica causa, preservação semântica e sensibilidade; mutação controlada não altera o checkout entregue. Medir falsos verdes e trabalho inútil. **Relação:** P04.02/P05.03/P13.02–03 e F04, já previstos. Só promover mudança de instruções se os testes demonstrarem uma lacuna real.

### RP-08 — Generator-first Engineering

**Hipótese:** geração determinística e validável para material mecânico reduz erros de transcrição, drift e custo de agentes, especialmente em contratos estáveis e repetitivos. Não significa gerar todo código ou substituir modelagem de domínio.

**Base:** B13, B41, B69, B72, I02/I03/I06. AEOS defende delegar ao gerador o que pode ser derivado deterministicamente. P05.04/P05.08/P09.06 e o Engine já abordam automatizar administração. A extensão candidata é aplicar essa decisão a artefatos de produto quando houver uma fonte inequívoca, não apenas aos registros da fábrica.

**Casos adequados:** documentação de schema gerada do contrato; cliente API produzido a partir de OpenAPI versionada; manifests do plugin derivados de metadados canônicos; validação de IDs; exportação JSON de estado. Casos inadequados: decidir autorização do negócio, design de domínio, política de retenção, avaliar gosto visual, supor código determinístico a partir de linguagem natural. Para um contrato comum web/mobile, gerar tipos ou clientes conforme a stack existente e testar compatibilidade contra consumidor real.

**Contrato de derivação:** `source_refs`, `generator_version`, `inputs_digest`, `output_paths`, `manual_edit_policy`, `reproduce_command`, `verification`, `compatibility_notes`. Reexecutar deve preservar o estado quando entradas não mudam; saídas voláteis têm de declarar sua natureza. Não apagar customizações. Usar diff de regen para detectar drift quando apropriado, mas a promoção do mecanismo como gate geral depende de F06 e de autorização. Geradores externos devem seguir RP-05. No Engine Rust, priorizar operações com saída estruturada, validação de schema, erro explícito e testes de idempotência; não replicar um gerador existente confiável.

**Aceitação:** igualdade após duas execuções em fixture; alteração de contrato atualiza saída esperada; edição manual de output não desaparece sem diagnóstico; geração falha não é reportada como sucesso; ambiente sem gerador preserva o fallback. Comparar custo total incluindo upgrade/lock, debugging e compatibilidade, não só tokens. **Relação:** P05.04/P05.08/P09.06, F06, TSF-01. Nenhum runtime novo.

### RP-09 — Desired-state Installation & Compatibility Receipts

**Hipótese:** os problemas de instalar a mesma skill por plugin e cópia, de atualizar sem destruir ajustes locais e de confundir compatibilidade declarada com capacidade real podem ser reduzidos por uma projeção de estado desejado e observado.

**Base:** B22/B23/B24/B51/B58/B59/B66, I01/I02/I05/I06. Skill Harness [B22] documenta overlay de stack, lock e receipt de setup, e reconhece que reconciliação three-way completa ainda é trabalho futuro. ECC informa paridade desigual entre hosts. PentaPRO já recomenda um método de instalação por host e P10.07 exige proveniência e preservação. TSF-11 cobre config as code; a proposta é um estudo da reconciliação específica de instalação, sem duplicar a configuração.

**Modelo:** `desired` é a declaração da fábrica (versão, conjunto de capacidades, host e escopo); `observed` é o inventário real (arquivos, digest, origem quando conhecida, capacidades observadas); `base` é revisão anterior comprovada. Uma projeção read-only classifica: match, missing, drift, conflict, duplicate, unknown origin. Os nomes são exemplos de saída, não schema oficial. Plano `preview` apresenta alterações antes da aplicação; nunca assumir que uma versão antiga arbitrariamente semelhante é a base correta. Preservar edição local ou solicitar decisão em conflito. A instalação do Engine, plugin e skills não implica autorização de iniciar agentes, modificar global settings ou publicar.

**Exemplo de matriz:** Codex e OpenCode com descoberta, delegação, isolamento, confirmação de ações, logging, compactação e exit status. Para cada capacidade: suportado observado / indisponível / não testado. Não marcar uma capacidade como suportada só porque existe arquivo de template. Engine pode produzir JSON de inspeção a partir dos mecanismos existentes; não criar instalador universal concorrente.

**Aceitação:** instalação limpa, repetida, plugin+copy duplicado, arquivo customizado, instalação sem provenance, versão de host sem delegação e rollback interrompido. Preservação de bytes e das configurações de modelo é requisito. Aplicação real deve ser estudo autorizado, com testes de pacote e instalação isolada. **Relação:** P10.06–07, P06.09/11, TSF-11, F01/F05. **Disposição:** estender plano existente se necessário; não implementar novo subsistema em paralelo.

### RP-10 — Design Quality Rubrics & Task Evidence

**Hipótese:** transformar objetivos de design em rubricas contextuais e observáveis ajuda a evitar tanto interfaces genericamente bonitas mas inúteis quanto avaliações que verificam apenas componentes em código.

**Base:** B14/B35/B43/B64, I03/I05/I08. Anthropic avalia geração por critérios; a skill frontend insiste em direção visual com intenção; Design for AI organiza dimensões como usabilidade, conteúdo, dados, design system e padrões enganosos. PentaPRO já separa três skills UI e requer jornadas, amostras de referência, viewport e evidência. A proposta complementa P03/P06.06/P10.09 sem criar uma quarta skill universal.

**Rubrica contextual original (não pontuação automática):**

| Dimensão | Web | Android | Terminal |
|---|---|---|---|
| Tarefa principal | percurso real no navegador | fluxo no dispositivo/emulador | operação e leitura em TTY |
| Hierarquia | título, ações e conteúdo | escala e ergonomia nativa | unidades, alinhamento, densidade |
| Estados | loading, vazio, erro, sucesso | lifecycle, offline, recuperação | stdout/stderr, erro, exit code |
| Acessibilidade | foco, contraste, teclado | leitor de tela, toque, fonte ampliada | texto legível, sem dependência só de cor |
| Identidade | escolhas justificadas no brief | consistência com a plataforma | formato coerente com o público |
| Ética | ausência de escolhas enganosas | permissões e consentimento claros | comandos destrutivos explícitos |

Usar propriedades verificáveis para gates e julgamento qualitativo com evidência de amostra para os demais. Escolher referências adequadas à tarefa e registrar desvios intencionais. Não proibir tipografia, cores ou padrões pelo simples fato de serem populares, nem usar detectores de "estética de IA" como prova de qualidade. Preservar preferências explícitas do desenvolvedor. Para sistemas sem UI não carregar as rubricas.

**Fixture:** dashboard CLI com largura estreita e valores grandes, fluxo Android com rede perdida e web formulário com navegação por teclado. Verificador observa a tarefa real e compara com o contrato, revisor identifica regressões técnicas. Negativos: texto cortado, botão sem ação, sucesso mostrado após falha, campo sem rótulo, carga inacessível. Distinguir captura estática, interação e resultado. **Aceitação:** não premiar apenas screenshots polidos; medir taxa de tarefa concluída, defeitos observados e consistência de rubrica. **Relação:** P03.04–06/P06.06/P10.09. Adoção incremental nos owners atuais, sem julgamento duplicado.

### RP-11 — Human Comprehension & Outcome Validation

**Hipótese:** mesmo uma entrega tecnicamente correta pode ser difícil de manter ou não melhorar o problema original. O desenvolvedor precisa entender as decisões consequenciais e saber quais resultados observar após a entrega.

**Base:** B13/B71/B72/B73/B74/B75/B76/B77/B78, I03/I04/I08/I10. Manifestos enfatizam responsabilidade e compreensão, sem consenso quanto a revisar cada linha ou escala em nuvem. Proof of Done liga intenção a resultado; AEOS distingue entrega de resultado observado. PentaPRO já possui aceitação humana, PR quiz opcional, retrospectiva e PRODUCTION. A extensão é explicitar, quando houver necessidade real, como o humano pode verificar a manutenção e o efeito do software, sem um novo gate universal.

**Contrato:** no PRODUCT, registrar objetivo verificável e hipótese de valor; no PROJECT, decisão consequencial e alternativa rejeitada; no PROOF, o que foi demonstrado antes da entrega; no PRODUCTION, quando relevante, plano de observação e recuperação autorizado. No handoff existente: o que mudou; quais invariantes devem permanecer; como reproduzir/check; onde modificar com segurança; qual limite é desconhecido; qual sinal pós-entrega indicaria sucesso ou problema. Se não há telemetria consentida ou release autorizado, usar avaliação manual/local e dizer que impacto em produção não foi observado. Não instalar monitoramento, não iniciar manutenção proativa, não simular aceitação do usuário. O PR quiz continua opcional e não substitui review independente.

**Exemplo:** retenção de anexos em serviço de e-mail. O objetivo é reduzir armazenamento sem apagar mensagens prematuramente. O teste de pré-entrega simula expirado/não expirado e confirma a mensagem intacta. O sinal operacional futuro pode ser quantidade de falhas de limpeza e tamanho de armazenamento, agregados e sem conteúdo pessoal, se o operador autorizar. Se a limpeza ainda não rodou em produção, o impacto real é desconhecido. A decisão de retenção é responsabilidade do dono; o agente não a modifica por economia.

**Aceitação:** fixture de handoff com três escolhas arquiteturais e uma limitação conhecida, desenvolvedor ou avaliador independente consegue explicar efeito, localizar documentação e reproduzir o teste. Caso em que software passa testes mas viola objetivo inicial precisa ser rejeitado pelo critério de produto. Medir tempo de entendimento, retrabalho e perguntas não respondidas. **Relação:** P01.01/P02.05/P07.06/P13.05, TSF-04, PRODUCTION existente. Não exigir publicação ou observabilidade pós-release para finalizar tarefa local; não promover F14/F15.

### RP-12 — Cross-repository Contract Federation

**Hipótese:** produtos com app, API, biblioteca ou múltiplos serviços podem compartilhar requisitos e contratos sem duplicar a verdade em cada repositório. É uma necessidade situacional, não estrutura obrigatória.

**Base:** B41 (documentação apresenta Stores beta), B13, B60, B71, I02/I05/I08. PentaPRO preserva owners e requisitos canônicos; P13.04 trata comportamento compartilhado e diferenças de plataforma. A hipótese é estudar uma referência federada versionada e somente leitura para consumidores que tenham fronteira real. Não reproduzir a implementação dos Stores sem analisar o Engine e contratos atuais.

**Design:** uma fonte oficial por contrato; consumidor registra `contract_id`, `source_repo`, `source_revision`, `path`, `digest` quando pertinente e `compatibility_check`. A dependência é explícita e a revisão fixa permite uso offline de snapshot aprovado. Não buscar latest automaticamente para decidir contrato. Um change que atravessa repositórios referencia o ID canônico e o conjunto de consumidores afetados, com owners, dependências e evidências por revisão. A publicação de cada repo continua sob sua própria autoridade e branch policy. Falha de acesso ao repo externo deve resultar em evidência indisponível ou snapshot antigo rotulado; não inventar estado atual. Não expor fontes privadas nem transferir credenciais de forma implícita.

**Fixture:** app Android e API com contrato de anexos. Versão A suporta resposta antiga, versão B adiciona campo opcional, versão C remove campo obrigatório. Verificar consumidor antigo, atualização parcial, falha de acesso, path alterado e evidência de SHA diferente. Um único contrato governa semântica comum; detalhes de UI e runtime continuam nos owners locais. Medir inconsistências e coordenação, não exigir monorepo ou centralização remota. **Relação:** P04.01/P13.04, compatibilidade OpenSpec Engine e F12 apenas quando houver intake autorizado. **Disposição:** estudo, não implementação imediata. Preservar compatibilidade inicial read-only e não adicionar servidor/serviço externo por padrão.

## 6. Sequência de estudo e implementação futura

A ordem abaixo é uma recomendação relativa a este relatório, não uma alteração das prioridades aprovadas em 25/11 ou 27/11. Nenhuma proposta entra automaticamente no fluxo de produção.

| Etapa | Escopo | Entregável de decisão |
|---|---|---|
| 0 — Reconciliação | Conferir planos vigentes, F01–F15, owners, versões do Engine e evidências já produzidas | Matriz preserve / refine / study / reject, com revisão de origem e sem duplicação |
| 1 — Qualidade de instrução e de prova | RP-03 e RP-04, com testes de ativação e vínculos entre alegações e evidências | Fixtures e resultados comparáveis; nenhuma mudança na autoridade ou nos gates |
| 2 — Legibilidade e confiança | RP-01 e RP-05; avaliar primeiro fronteiras de arquitetura e confiança em plugins, instruções e ferramentas | Mapa proporcional, controles locais e casos adversariais |
| 3 — Eficiência com integridade | RP-02 e RP-08; estudar perda de informação, recuperação e geração determinística | Comparação de qualidade e custo observado; exemplos reproduzíveis |
| 4 — Engenharia de produto | RP-06, RP-07, RP-10 e RP-11, refinando owners existentes | Melhorias direcionadas por falhas demonstradas, com testes de aceitação |
| 5 — Compatibilidade e distribuição | RP-09 e RP-12, somente quando necessidades reais justificarem | Estudos de compatibilidade, migração e preservação, antes de qualquer promoção |

### 6.1. Protocolo experimental

1. Registrar a hipótese e o efeito mínimo que tornaria a mudança útil. Identificar o requisito, o owner, o contrato vigente, a revisão do repositório e o fator que se deseja alterar. Distinguir proposta, análise estática, experimento executado e prática adotada.
2. Usar o harness de avaliações já existente. Criar fixtures realistas e isoladas: uma alteração pequena, um incremento SDD material, uma tarefa de investigação de defeito, um pedido ambíguo, uma tarefa não relacionada e um caso adversarial. Variar apenas o fator sob teste; não mudar simultaneamente modelo, effort, instruções, ambiente e ferramenta. Repetir quando houver recursos e autorização; amostra pequena não sustenta generalização.
3. Preservar a independência do avaliador e o conjunto de critérios. Preparar controles positivos e negativos, inclusive ações proibidas, evidências obsoletas e sucesso aparente. Sempre que possível, ocultar do avaliador qual braço gerou a saída. Não usar uma autoavaliação do agente como único oráculo.
4. Medir cumprimento de critérios, violações de autoridade, defeitos escapados, sensibilidade do verificador, recuperação correta, latência e esforço de manutenção. Registrar tokens e custos apenas quando o host os expuser de modo atribuível; manter bytes e chamadas como métricas diferentes. Conservar falhas e execuções incompletas no denominador pertinente.
5. Rejeitar candidatos que enfraqueçam controles obrigatórios, silenciem falhas ou exponham dados, ainda que tenham melhor tempo médio. Comparar diferenças por tipo de caso; uma média não pode ocultar uma regressão crítica. Se os resultados forem inconclusivos, manter o baseline e registrar o próximo teste discriminante.
6. Após aprovação do mantenedor, incorporar a menor alteração útil ao owner vigente. Atualizar referências, testes, exemplos, documentação, distribuição e licenças conforme necessário. Repetir verificações de instalação standalone e do fluxo afetado; documentar migração, desativação e rollback. Nunca substituir o registro histórico por uma alegação retrospectiva de sucesso.

### 6.2. Decisões de não adoção

- Não importar um framework inteiro ou empilhar OpenSpec, GSD, ECC, Superpowers e outros coordenadores sobre o fluxo nativo.
- Não adicionar agentes permanentes, supervisores, um novo orquestrador, daemon, agendador ou executor de manutenção autônoma por decorrência deste estudo.
- Não impor um modelo de IA, um fornecedor, um limite financeiro automático ou uma infraestrutura hospedada a todos os projetos. F13–F15 permanecem adiados.
- Não converter slogans, testes de demonstração, métricas comerciais de fornecedores ou manifestos em evidência de confiabilidade geral.
- Não armazenar transcrições completas em uma memória compartilhada por padrão; não reduzir a prova, o contexto de autoridade ou as restrições de segurança para economizar tokens.
- Não incorporar código ou texto de terceiros sem verificar a licença e as obrigações específicas. As descrições e templates deste relatório são sínteses e propostas originais, não reprodução dos arquivos externos.

### 6.3. Prompt de retomada (estudo de manutenção, não autorização de execução)

```text
Study pentapro-research-improvement-plan-2026-11-28.md as a proposal backlog.
Read current project instructions and reconcile each selected RP with the
approved plans, current owners and actual Engine capabilities. Preserve all
five PentaPRO pillars, the principal orchestrator, the six existing roles,
independent gates, TDD, developer acceptance, model settings, permissions,
and canonical records. Keep F13–F15 deferred. Use the embedded resources,
examples and evaluation cases; refresh external sources only when a specific
unresolved claim or licensing requirement actually requires it.

Select a bounded study question. Establish a trusted baseline and propose a
matched candidate evaluation with positive and negative controls, expected
outputs, risk boundaries and promotion conditions. Distinguish observed facts,
source claims, design hypotheses and missing evidence. Do not implement,
install external tools, alter consumer projects, publish, or change the
factory's authority unless the developer explicitly authorizes that scope.
Return a deduplicated recommendation and the evidence required for adoption.
```

## 7. Inventário de fontes e cobertura

As referências abaixo preservam os 78 registros da pasta original. Os códigos indicam **profundidade da consulta**, não qualidade ou segurança da fonte:

- **L:** conteúdo relevante lido em seções/trechos recuperados; não significa leitura integral da publicação ou de todos os arquivos do repositório.
- **T:** triagem de página, descrição, documentação parcial ou metadados; útil para localizar mecanismos, insuficiente para validar detalhes.
- **I:** apenas informação indexada recuperada após falha da página original.
- **A:** consulta de material associado (arquivo central ou outra página) após falha do endereço exato; não equivale à leitura integral do diretório original.
- **X:** conteúdo não recuperado; não usado para fundamentar uma conclusão.
- **D:** duplicata exata de URL, contabilizada apenas uma vez na pesquisa.

A síntese registra a utilidade efetivamente identificada e indica as propostas que podem aproveitá-la; uma correspondência não significa endosso nem dependência obrigatória. Páginas de catálogo e repositórios são pontos de entrada, não autorização para executar ou instalar seu conteúdo. Percentuais de marketing e alegações de desempenho não foram reproduzidos como resultados do PentaPRO.

| ID | Referência (título original e URL) | Cobertura | Conhecimento identificado e utilidade |
|---|---|---|---|
| B01 | [Spec-Driven Development with AI Coding Agents: The Complete Guide (2026) — amux](<https://amux.io/guides/spec-driven-development/>) | L | Requisitos, restrições e critérios de aceitação como unidade de trabalho SDD; RP-04/06. |
| B02 | [Spec-Driven Development com Claude Code: Construindo Apps Next.js Prontos para Produção \| Lemon.dev](<https://lemon.dev.br/en/blog/spec-driven-development-nextjs>) | L | Exemplo aplicado de SDD em Next.js com requisitos, API e testes; RP-04/06; não torna Next.js obrigatório. |
| B03 | [AI Coding Agents: Rules, Commands, Skills, MCP and Hooks Explained : AntonioCortes.com](<https://antoniocortes.com/en/post/2026/02/ai-coding-agents-conceptos-clave/>) | I | Índice distingue regras, comandos, skills, MCP e hooks; original indisponível. RP-03 como pista, não evidência de enforcement. |
| B04 | [Agent Skills vs. Rules vs. Commands](<https://www.builder.io/blog/agent-skills-rules-commands>) | L | Carregamento progressivo de skills e distinção entre mecanismos de instrução; RP-03. |
| B05 | [5 Agent Skills I Use Every Day](<https://www.aihero.dev/5-agent-skills-i-use-every-day>) | L | Skills de entrevista, planejamento e tarefas cotidianas; RP-03/06. |
| B06 | [Seu Setup de AI Skills Está Provavelmente Errado - The Miners](<https://blog.codeminer42.com/pt-br/pare-de-colocar-diretrizes-em-skills/>) | L | Experimento pequeno de ativação TDD, resultados distintos entre arranjos; RP-03; não generalizar. |
| B07 | [Claude Code e o fim do desenvolvimento como conhecemos · oprogramador · TabNews](<https://www.tabnews.com.br/oprogramador/claude-code-e-o-fim-do-desenvolvimento-como-conhecemos>) | L | Relato de uso de Claude Code, planejamento e leitura de projeto; RP-01/06; evidência anedótica. |
| B08 | [Existe um arquivo que a IA do seu time de desenvolvimento lê antes de qualquer tarefa e você provavelmente nunca ouviu falar dele · renesoares · TabNews](<https://www.tabnews.com.br/renesoares/existe-um-arquivo-que-a-ia-do-seu-time-de-desenvolvimento-le-antes-de-qualquer-tarefa-e-voce-provavelmente-nunca-ouviu-falar-dele>) | X | Artigo indisponível; não atribuir detalhes sobre arquivos de instrução. |
| B09 | [Por que troquei prompt engineering por context engineering · kenimo49 · TabNews](<https://www.tabnews.com.br/kenimo49/por-que-troquei-prompt-engineering-por-context-engineering>) | L | Contexto acumulado e informação pertinente além do prompt; RP-02. |
| B10 | [Peguei o Claude escondendo meu bug 3 vezes seguidas. Aí virei 10 hábitos de debug em prompts. · kenimo49 · TabNews](<https://www.tabnews.com.br/kenimo49/peguei-o-claude-escondendo-meu-bug-3-vezes-seguidas-ai-virei-10-habitos-de-debug-em-prompts>) | L | Relato de correções que ocultaram falhas em vez de tratar a causa; RP-07. |
| B11 | [Eu me recusei a escrever spec até o Claude gerar o código errado 3 vezes · kenimo49 · TabNews](<https://www.tabnews.com.br/kenimo49/eu-me-recusei-a-escrever-spec-ate-o-claude-gerar-o-codigo-errado-3-vezes>) | L | Exemplo de regras de desconto e contrato explícito antes da geração; RP-04/06. |
| B12 | [Como criei uma Skill que Economiza 84% dos Tokens no Claude Code · andersonlimadev · TabNews](<https://www.tabnews.com.br/andersonlimadev/como-criei-uma-skill-que-economiza-84-por-cento-dos-tokens-no-claude-code>) | I | Índice informa alegação de economia de 84%; não confirmada nem transferível. RP-02 como pista. |
| B13 | [Harness engineering: leveraging Codex in an agent-first world \| OpenAI](<https://openai.com/index/harness-engineering/>) | L | Legibilidade do repositório, documentação, restrições estruturais e verificação; RP-01/04/08/11/12. |
| B14 | [Harness design for long-running application development \ Anthropic](<https://www.anthropic.com/engineering/harness-design-long-running-apps>) | L | Separação generator/evaluator, contratos de incremento, resets e avaliação de design; RP-02/04/10. Experimento não prova causalidade geral. |
| B15 | [O que é Harness no mundo de IA para Vibe Coding (e quais são os melhores) \| Newsletter - IMPACTUS Academy](<https://www.impactus.academy/newsletter/o-que-e-harness-no-mundo-de-ia-para-vibe-coding-e-quais-sao-os-melhores>) | X | Newsletter indisponível; nenhuma conclusão atribuída. |
| B16 | [claude-plugins-official/plugins/skill-creator/skills/skill-creator/SKILL.md at main · anthropics/claude-plugins-official](<https://github.com/anthropics/claude-plugins-official/blob/main/plugins/skill-creator/skills/skill-creator/SKILL.md>) | L | Skill Creator: prompts realistas, testes e comparação iterativa; RP-03/08. |
| B17 | [nidhinjs/prompt-master: A Claude skill that writes the accurate prompts for any AI tool. Zero tokens or credits wasted. Full context and memory retention](<https://github.com/nidhinjs/prompt-master>) | L | Estrutura de prompts e auditoria; RP-03/06; promessas de economia não validadas. |
| B18 | [blader/humanizer: Claude Code skill that removes signs of AI-generated writing from text](<https://github.com/blader/humanizer>) | L | Procedimento de edição para reduzir clichês e melhorar prosa; RP-11, apenas quando pertinente a documentação. |
| B19 | [harshaneel/humanize: Best static AI text humanizer. Two research-grounded skills that work in any LLM (Claude, ChatGPT, Gemini, Codex): humanize beats perplexity-based detectors, ai-check produces forensic scoring with evidence-quoted flags. Nine levers, 50+ peer-reviewed sources, 2024-2026 detection literature.](<https://github.com/harshaneel/humanize>) | L | Duas skills de edição e análise textual; RP-11; não usar detector como prova de autoria. |
| B20 | [code-yeongyu/oh-my-openagent: omo/lazycodex: The coding agent for tokenmaxxers;the one and only agent harness for complex codebases. For your Codex, for your OpenCode](<https://github.com/code-yeongyu/oh-my-openagent>) | T | Descrição de harness e coordenação de agentes, sem auditoria de implementação; manter orquestrador próprio. |
| B21 | [alvinunreal/oh-my-opencode-slim: Lean, fine tuned Opencode multi agent suite · Mix any models · Auto delegate tasks](<https://github.com/alvinunreal/oh-my-opencode-slim>) | T | Configuração multi-modelo e delegação anunciadas; não provar vantagem; manter modelos definidos pelo desenvolvedor. |
| B22 | [45ck/skill-harness: Umbrella installer and agent harness for the skill-pack suite across Claude and Codex.](<https://github.com/45ck/skill-harness>) | L | Instalação declarativa e metadados de estado/recibos; RP-09. |
| B23 | [affaan-m/ECC: The agent harness performance optimization system. Skills, instincts, memory, security, and research-first development for Claude Code, Codex, Opencode, Cursor and beyond.](<https://github.com/affaan-m/ECC>) | L | Coleção de procedimentos, memória, segurança e fluxo de desenvolvimento; RP-02/03/05; avaliar mecanismos separadamente. |
| B24 | [Agent Skills Overview - Agent Skills](<https://agentskills.io/home>) | L | Padrão de descrição, descoberta e recursos de Agent Skills; RP-03/09. |
| B25 | [agent-skills/skills/interview-me/SKILL.md at main · addyosmani/agent-skills](<https://github.com/addyosmani/agent-skills/blob/main/skills/interview-me/SKILL.md>) | L | Entrevista e reformulação de decisões; RP-06; limiar subjetivo não é medição de certeza. |
| B26 | [Agente de código precisa de contrato de trabalho, não de mais prompt · Centelha · TabNews](<https://www.tabnews.com.br/Centelha/agente-de-codigo-precisa-de-contrato-de-trabalho-nao-de-mais-prompt>) | L | Contrato explícito de trabalho, não simplesmente mais prompt; RP-04/06. |
| B27 | [Além do Hype: Como montei minha Stack Dev com OpenCode Go, DeepSeek V4 e Kimi K2.6 · LuizGustavoWT · TabNews](<https://www.tabnews.com.br/LuizGustavoWT/alem-do-hype-como-montei-minha-stack-dev-com-opencode-go-deepseek-v4-e-kimi-k2-6>) | L | Relato de combinação de modelos e ferramentas; não estabelece ranking nem desempenho comparável. |
| B28 | [amethyst/.claude/CLAUDE.md at main · vitorpamplona/amethyst](<https://github.com/vitorpamplona/amethyst/blob/main/.claude/CLAUDE.md>) | X | Arquivo exato indisponível; nenhuma inferência sobre regras do Amethyst. |
| B29 | [Antigravity Skills Directory — 3,727+ Agentic Skills for AI Coding Agents](<https://antigravityskills.directory/>) | T | Diretório de skills; descoberta, não auditoria; RP-05/09. |
| B30 | [ARCHITECTURE.md](<https://architecture.md/>) | L | Modelo de descrição de arquitetura e orientação no código; RP-01. |
| B31 | [awslabs/git-secrets: Prevents you from committing secrets and credentials into git repositories](<https://github.com/awslabs/git-secrets>) | L | Prevenção de segredos por padrões e hooks Git; RP-05; inspeção e autorização necessárias. |
| B32 | [boshu2/agentops: The operations layer for agentic engineering — portable skills and contracts connecting intent, agents, software factories, and independent judgment.](<https://github.com/boshu2/agentops>) | L | Operações agentic, contratos e julgamento independente; RP-04/11; não adotar novo runtime. |
| B33 | [chaseai-yt/grill-me-codex](<https://github.com/chaseai-yt/grill-me-codex>) | L | Redirecionamento para Claudex Loop, coordenação de planejamento e revisão com registro; RP-06, sem impor novos papéis. |
| B34 | [chopratejas/headroom: Compress tool outputs, logs, files, and RAG chunks before they reach the LLM. 60-95% fewer tokens, same answers. Library, proxy, MCP server.](<https://github.com/chopratejas/headroom>) | L | Redirecionamento para Headroom, compressão por formato e recuperação; RP-02; economia alegada não medida aqui. |
| B35 | [claude-plugins-official/plugins/frontend-design at main · anthropics/claude-plugins-official](<https://github.com/anthropics/claude-plugins-official/tree/main/plugins/frontend-design>) | A | Diretório indisponível; arquivo central frontend-design consultado separadamente: intenção visual e coerência; RP-10. |
| B36 | [claude-plugins-official/plugins/skill-creator at main · anthropics/claude-plugins-official](<https://github.com/anthropics/claude-plugins-official/tree/main/plugins/skill-creator>) | A | Diretório indisponível, arquivo central já consultado em B16; RP-03, sem duplicar análise. |
| B37 | [Como escrever prompts para IA: os 5 elementos que mudam os resultados · neuroniosartificiais · TabNews](<https://www.tabnews.com.br/neuroniosartificiais/como-escrever-prompts-para-ia-os-5-elementos-que-mudam-os-resultados>) | X | Artigo indisponível; nenhuma conclusão atribuída. |
| B38 | [DietrichGebert/ponytail: Makes your AI agent think like the laziest senior dev in the room. The best code is the code you never wrote.](<https://github.com/DietrichGebert/ponytail>) | L | Simplicidade, redução de código e avaliação anunciada; RP-01/07/08; não tomar benchmark próprio como independente. |
| B39 | [elberrd/cc-harness-iai](<https://github.com/elberrd/cc-harness-iai>) | X | Repositório indisponível; não presumir suas capacidades. |
| B40 | [Eu Melhorei Enormemente o GSD (Get Shit Done) : r/ClaudeAI](<https://www.reddit.com/r/ClaudeAI/comments/1qf6u3f/ive_massively_improved_gsd_get_shit_done/?tl=pt-br>) | X | Discussão Reddit indisponível; não tratar melhoria alegada do GSD como verificada. |
| B41 | [Fission-AI/OpenSpec: Spec-driven development (SDD) for AI coding assistants.](<https://github.com/Fission-AI/OpenSpec>) | L | Specs, mudanças, tarefas, arquivo, compatibilidade e Stores beta; RP-04/12; manter especificações nativas. |
| B42 | [forrestchang/andrej-karpathy-skills: A single CLAUDE.md file to improve Claude Code behavior, derived from Andrej Karpathy's observations on LLM coding pitfalls.](<https://github.com/forrestchang/andrej-karpathy-skills>) | L | Redirecionamento à referência B54; simplicidade, foco e mudanças cirúrgicas; RP-01/06/08. |
| B43 | [garrytan/gstack: Use Garry Tan's exact Claude Code setup: 23 opinionated tools that serve as CEO, Designer, Eng Manager, Release Manager, Doc Engineer, and QA](<https://github.com/garrytan/gstack>) | L | Papéis e ferramentas de desenvolvimento, design, revisão e QA; RP-06/10; não reproduzir topologia. |
| B44 | [gsd-build/get-shit-done: A light-weight and powerful meta-prompting, context engineering and spec-driven development system for Claude Code by TÂCHES.](<https://github.com/gsd-build/get-shit-done>) | L | Metadados indicam projeto arquivado e sucessor GSD Core; não adotar versão antiga automaticamente. |
| B45 | [Hainrixz/abogado-del-diablo: Devil's advocate skill/plugin for Claude Code and Cowork: turns Claude against you to harshly critique an idea or whole project across 8 angles and return a blunt verdict. Bilingual ES/EN. Made by tododeia.](<https://github.com/Hainrixz/abogado-del-diablo>) | L | Questionamento adversarial de ideias e projetos; RP-06; exigir evidências, não negatividade automática. |
| B46 | [Hermes Agent — The Agent That Grows With You \| Nous Research](<https://hermes-agent.nousresearch.com/>) | T | Página institucional sobre agente com memória e aprendizado; complementar por B57; RP-02/05. |
| B47 | [Inpacchi/cc-sdlc: AI-assisted Software Development Lifecycle framework for Claude Code](<https://github.com/inpacchi/cc-sdlc>) | X | Repositório indisponível; nenhuma conclusão atribuída. |
| B48 | [JuliusBrussee/caveman: 🪨 why use many token when few token do trick — Claude Code skill that cuts 65% of tokens by talking like caveman](<https://github.com/juliusbrussee/caveman>) | L | Brevidade de respostas e redução de output; resultados anunciados dependem de condições; RP-02. |
| B49 | [kaelzhang/shell-safe-rm: 😎 Safe-rm: A drop-in and much safer replacement of bash rm with nearly full functionalities and options of the rm command! Safe-rm will act exactly the same as the original rm command.](<https://github.com/kaelzhang/shell-safe-rm>) | L | Substituição de rm com lixeira e limites de opções; RP-05; não instalar aliases nem supor proteção universal. |
| B50 | [klaudworks/ralph-meets-rex](<https://github.com/klaudworks/ralph-meets-rex>) | L | Ciclo planejar, implementar, verificar; restrições a execução aninhada; RP-04/07; não adotar segundo loop. |
| B51 | [mattpocock/skills: My personal directory of skills, straight from my .claude directory.](<https://github.com/mattpocock/skills>) | L | Coleção pessoal de skills e opções de instalação; RP-03/06/09. |
| B52 | [mksglu/context-mode: Context window optimization for AI coding agents. Sandboxes tool output, 98% reduction. 15 platforms](<https://github.com/mksglu/context-mode>) | T | Documentação de isolamento de output, armazenamento e busca textual; RP-02; limites de isolamento não auditados. |
| B53 | [momhq/mom: MOM is a persistent memory for AI agents — she remembers, so you don't have to_](<https://github.com/momhq/mom>) | L | Memória persistente, vault e processos de observação; RP-02/05; não instalar daemon. |
| B54 | [multica-ai/andrej-karpathy-skills: A single CLAUDE.md file to improve Claude Code behavior, derived from Andrej Karpathy's observations on LLM coding pitfalls.](<https://github.com/multica-ai/andrej-karpathy-skills>) | L | Orientações derivadas de Karpathy, mesmo destino de B42; simplicidade e objetivo verificável; RP-01/06/08. |
| B55 | [My Complete Agentic Coding Setup and Tech Stack \| Hwee-Boon Yar](<https://hboon.com/my-complete-agentic-coding-setup-and-tech-stack/>) | T | Visão geral da stack pessoal do autor; indica ferramentas, não prova eficácia comparativa. |
| B56 | [nikhilsitaram/claude-caliper: A Claude workflow that measures twice and cuts once](<https://github.com/nikhilsitaram/claude-caliper>) | T | Fluxo de preparação e migração, preservação do projeto; RP-09; mecanismos internos não aprofundados. |
| B57 | [NousResearch/hermes-agent: The agent that grows with you](<https://github.com/NousResearch/hermes-agent>) | L | Memória entre sessões e criação de skills a partir de experiência; RP-02/05; autoalteração requer autorização no PentaPRO. |
| B58 | [obra/superpowers: An agentic skills framework & software development methodology that works.](<https://github.com/obra/superpowers>) | T | Documentação de instalação e recarga de skills após compactação em host específico; RP-03/07; complementar B06. |
| B59 | [officialskills.sh — Official Agent Skills Directory](<https://officialskills.sh/>) | T | Diretório de skills oficiais; descoberta e proveniência; RP-05/09. |
| B60 | [open-gsd/gsd-pi: A powerful meta-prompting, context engineering and spec-driven development system that enables agents to work for long periods of time autonomously without losing track of the big picture](<https://github.com/open-gsd/gsd-pi>) | L | Estado persistente .gsd, comandos e saída estruturada; RP-02/04/12. |
| B61 | [oprogramadorreal/optimus-claude: Primes your project for peak Claude Code performance](<https://github.com/oprogramadorreal/optimus-claude>) | L | Preparação do projeto, skills de qualidade e metas nativas; RP-03/09; nenhuma autorização implícita de commit/push. |
| B62 | [Ralph Loop \| Ralph Loop](<https://ralphloop.sh/>) | T | Página de loop e sandbox Docker; ciclo verificável como pista; RP-04/05; sem avaliar implementação. |
| B63 | [ryanthedev/code-foundations: Code Foundations: software engineering skills for AI](<https://github.com/ryanthedev/code-foundations>) | L | Discovery, alternativas, premortem e revisão por fase; RP-06/07. |
| B64 | [ryanthedev/design-for-ai: A Claude Code plugin that teaches visual design — typography, color, composition, proportions, and visual hierarchy](<https://github.com/ryanthedev/design-for-ai>) | L | Design com hierarquia, usabilidade, conteúdo, visualização e padrões enganosos; RP-10. |
| B65 | [ryanthedev/oberskills: Discipline plugins for Claude Code — prompt engineering, agent dispatch, writing, and search](<https://github.com/ryanthedev/oberskills>) | L | Procedimentos de escrita, busca e disciplina de instruções; RP-03/11. |
| B66 | [The Agent Skills Directory](<https://www.skills.sh/>) | T | Diretório de distribuição e descoberta; RP-05/09; não pressupor revisão de segurança. |
| B67 | [thedotmack/claude-mem: Persistent Context Across Sessions for Every Agent – Captures everything your agent does during sessions, compresses it with AI, and injects relevant context back into future sessions. Works with Claude Code, OpenClaw, Codex, Gemini, Hermes, Copilot, OpenCode + More](<https://github.com/thedotmack/claude-mem>) | L | Captura, compressão e reinjeção de contexto entre sessões; RP-02/05; não copiar transcrições por padrão. |
| B68 | [thedotmack/claude-mem: Persistent Context Across Sessions for Every Agent – Captures everything your agent does during sessions, compresses it with AI, and injects relevant context back into future sessions. Works with Claude Code, OpenClaw, Codex, Gemini, Hermes, Copilot, OpenCode + More](<https://github.com/thedotmack/claude-mem>) | D | Duplicata exata de B67; nenhuma fonte adicional. |
| B69 | [tlc-spec-driven \| Agent Skills](<https://agent-skills.techleads.club/skills/tlc-spec-driven/>) | L | SDD por fases adaptativas, requisitos EARS e verificação; RP-04/06. |
| B70 | [trufflesecurity/trufflehog: Find, verify, and analyze leaked credentials](<https://github.com/trufflesecurity/trufflehog>) | L | Busca e verificação de credenciais; RP-05; não enviar ou imprimir segredos nem verificar externamente sem autorização. |
| B71 | [Proof of Done \| The standard for building software with AI agents](<https://podmanifesto.org/>) | L | Relações entre intenção, execução e provas/recibos; RP-04/11/12. |
| B72 | [AEOS — AI-Driven Development Manifesto](<https://aeosdev.com/>) | L | Manifesto orientado a resultados e geração determinística; RP-08/11; posição normativa. |
| B73 | [The Agentic Engineering Manifesto](<https://arnaudgelas.github.io/agentic-engineering-manifesto/>) | L | Princípios de engenharia agentic e responsabilidade; RP-05/11; posição normativa. |
| B74 | [GAISD \| Governed AI Software Development](<https://gaisd.dev/>) | L | Governança, restrições de negócio e correção; RP-04/05/11. |
| B75 | [The Manifesto for AI-Driven Development](<https://www.ai-driven-development.org/>) | L | Método, compreensão e propriedade humana; RP-11. |
| B76 | [The Tandem Manifesto — Hingepoint.](<https://hingepoint.ai/manifesto/>) | L | Revisão proporcional à criticidade e responsabilidade humana; RP-04/11. |
| B77 | [Human-Crafted Software Manifesto \| TQdev](<https://www.tqdev.com/2026-human-crafted-software-manifesto/>) | L | Qualidade e compreensão humana acima de velocidade aparente; RP-11. |
| B78 | [OpenHands Manifesto \| The Future of AI Coding Agents](<https://www.openhands.dev/manifesto>) | L | Sandbox, autonomia e liberdade de modelo em agentes de código; RP-05/11; não impor nuvem. |

**Balanço por profundidade:** L = 55, T = 11, I = 2, A = 2, X = 7, D = 1. Total: 78 registros, 77 URLs distintas. As duas referências Karpathy convergem no mesmo destino após redirecionamento; isso não é uma segunda confirmação independente.

**Pistas para auditoria adicional, quando necessária:** o repositório GSD original (B44) direciona a [GSD Core](https://github.com/open-gsd/gsd-core); o conteúdo oficial de frontend-design (B35) está associado à [skill frontend-design](https://github.com/anthropics/claude-plugins-official/blob/main/plugins/frontend-design/skills/frontend-design/SKILL.md); o arquivo central de skill-creator (B36) é B16. Preservar as URLs originais no inventário mesmo quando redirecionadas.

## 8. Fechamento e limites

Este relatório é uma base de decisão e estudo, não uma certificação de segurança dos projetos consultados nem um levantamento integral de todos os seus arquivos, releases e dependências. As propostas são utilizáveis com os contratos, exemplos, controles e critérios incluídos aqui; as fontes externas ficam como proveniência, não como tarefas obrigatórias de releitura. A verificação de licenças, dos contratos exatos do Engine e de eventuais detalhes de implementação continua necessária caso uma proposta seja promovida. Não foram instaladas ferramentas, executados frameworks de terceiros, realizados ensaios de modelos, alterados os repositórios do desenvolvedor ou efetuados commits. A comparação é documental.

O critério final para uma melhoria do PentaPRO não é quantos mecanismos de mercado foram incorporados: é se a fábrica passa a entregar resultados melhores, demonstráveis, com menos complexidade e retrabalho, sem perder a capacidade de explicar, verificar e controlar suas ações.
