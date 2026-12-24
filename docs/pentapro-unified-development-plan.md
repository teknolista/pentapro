# PentaPRO — Plano Unificado de Desenvolvimento

**Status:** proposta consolidada de trabalho; não é baseline aceita nem autorização de implementação, publicação, release ou adoção em consumidores.

**Data:** 2026-12-12; entregas reconciliadas em 2026-12-19; pendências diferidas de lições aprendidas registradas em 2026-12-21; pendências da proposta de engenharia em escala de agentes registradas em 2026-12-23; correções de revisão e status de release reconciliados em 2026-12-24.

**Baseline de referência:** `29af871895e36ebce7fbda40138c47fc0d2fc5b1` (`main`, PentaPRO Engine `1.0.0` candidato, coleção 3.6.6 com 27 skills) para os links históricos abaixo. Estado reconciliado em 2026-12-18: Engine I1–I19 aceitos e arquivados; o utilitário Rust foi renomeado para Pro5 (comando `pro5`) pela change arquivada [pro5-cli-rename](../pentapro/changes/archive/2026-12-18_pro5-cli-rename/change.md); a coleção vigente e as versões por skill estão em `plugin.json` e no README.

**Substitui** os 13 documentos de planejamento que estavam em `docs/` e foram consolidados aqui. O conteúdo original permanece acessível no histórico Git no commit de referência acima; este plano contém apenas o que ainda não foi entregue, mais o contexto necessário para decidir a ordem de implementação.

### Fontes consolidadas (histórico Git)

Os links abaixo apontam para o commit de referência, imediatamente antes da consolidação. Eles preservam a proveniência sem manter 13 documentos concorrentes em `docs/`.

- [Documento 1 — proposta de evolução de agentes, skills e Engine](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/1-pentapro-evolution-proposal-2026-11-27_artigos-TabNews.md)
- [Documento 2 — plano de melhoria seguinte](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/2-pentapro-next-improvement-plan-2026-11-27_video-Tiny-Software-Factory.md)
- [Documento 3 — plano futuro e estudos F01–F15](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/3-pentapro-future-plan-2026-11-27_mudancas-muito-impactantes.md)
- [Documento 4 — plano de pesquisa RP-01–RP-12](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/4-pentapro-research-improvement-plan-2026-11-28.md)
- [Documento 5 — product discovery PD-01–PD-06](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/5-pentapro-product-discovery-improvement-plan_%28requisitos-de-software%29_2026-11-28.md)
- [Documento 6 — governança GOV-01–GOV-08](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/6-pentapro-governance-improvement-proposals.md)
- [Plano de melhoria de 25/11 — P01–P13](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-improvement-plan-2026-11-25.md)
- [Plano futuro anterior — F01–F12](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-future-plan.md)
- [Revisão da pasta externa software-factory](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-future-plan_software-factory-review.md)
- [Especificação inicial do Engine Rust](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md)
- [Plano de adoção Anthropic](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/ANTHROPIC-ADOPTION-PLAN.md)
- [Adoção das lições do ChuteGo](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/chutego-lessons-adoption-2026-11-26.md)
- [Retrospectiva do piloto da fábrica](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/retrospectiva-piloto-fabrica-2026-11-19.md)

## 1. O que já foi entregue e foi excluído deste plano

A seleção partiu do estado real do repositório, não do texto original dos planos. Foram considerados entregues, absorvidos ou superados:

| Família | Evidência de entrega | Disposição |
| --- | --- | --- |
| Engine I1–I19 | Changes arquivadas em `pentapro/changes/archive/`, run records e roadmap vivo | Excluído; cobre a especificação inicial OS-*/PP-*/ENG-*/W* para OpenSpec 2.4.1 pinado, estado durável, eventos, receipts, TDD, host/setup/bundle/lessons/profile/metrics, paridade, cross-platform, release readiness, as transações I11/I12, o refresh de paridade I13, os presets/checkout dedicado/update asks da I14, a substituição local project-scoped da Opção A da I15 e os blocos da Opção B: presets de repositório (I16), escopo global de skills (I17), administração de rede/telemetria (I18) e editor launch/`config edit` (I19) |
| P01–P13 (111 propostas do plano de 25/11) | `docs/history/reviews/factory-quality-maintenance.md`, disposição completa | Excluído como implementado/refinado ou controle existente; restam apenas lacunas de validação explicitadas neste plano |
| PD-01–PD-06 (product discovery) | `skills/penta-pro` 4.1.2: contrato comportamental, readiness, autoridade, tabelas de comportamento, disputa por fontes e base de estimativa | Absorvido pelo owner atual; excluído |
| TSF-03, TSF-04, TSF-08 | `software-factory` 1.4.2, `agent-instructions`, retrospectiva, role packets e supervisão por exceção | Implementado/coberto; excluído |
| RP-06, RP-07 | `penta-pro`/`factory-spec` para revisão adversarial; `diagnose-defect` e `behavior-testing` para integridade diagnóstica | Coberto pelos owners atuais; excluído |
| ChuteGo lesson adoption | registro histórico preservado no commit `29af871` e lições adotadas | Adotado; excluído |
| Ações da retrospectiva do piloto | Setup, validação pós-archive, lições e guardas adotados | Adotado; excluído; o próximo experimento foi absorvido em PDP-12 |
| Plano futuro antigo F01–F12 | Documento 3 de 27/11 o substitui com F13–F15 | Duplicado; excluído |
| Backlogs A/K do documento 1 | Capacidade-primeiro, delegação proporcional, continuidade, refatoração preservadora e avaliação já estão em `software-factory`/`agent-instructions`; catálogo e sugestões remanescentes foram absorvidos em PDP-04/PDP-07 | Excluído como princípio; remanescente consolidado |
| Backlog E e itens de governança já cobertos | E02/E04/E05/E06/E09/E10 e partes de GOV-01/02/07 estão no Engine, run records, validadores e CI | Excluído; lacunas remanescentes consolidadas nos itens abaixo |

> Este plano não reabre changes arquivadas. Seu objetivo é orientar novas changes nativas, uma por incremento, com spec review, implementação, verificação, revisão independente, aceite explícito e fechamento.

## 2. Critério de ordenação

A ordem abaixo combina:

1. **Risco de autoridade ou de release** antes de autonomia ampliada.
2. **Fundações de evidência, prontidão e configuração** antes de mecanismos que dependem delas.
3. **Ganho operacional demonstrável** antes de experimentos caros ou recorrentes.
4. **Itens que preservam o contrato atual** antes dos que mudam a forma de executar a fábrica.
5. **Dependência explícita**: nenhum item de autonomia recorrente, fila, budget ou evento deve começar antes das fundações correspondentes.

Cada item é uma proposta. A prioridade indica a ordem sugerida de estudo e implementação, não uma autorização automática.

## 3. Roadmap priorizado

### Fase 0 — Fundações de release, governança e configuração

#### PDP-01 — Release 1.0, distribuição verificável e expansão de plataformas

**Origem:** especificação inicial do Engine (8.1, 8.2, 8.4 e 10.1), I10 (candidato histórico 1.0), convergência de runtime 1.1.0, publicação da release Linux `v1.1.0` em 2026-12-22, TSF-01 (paridade de interfaces), matriz de plataformas.

**Objetivo:** consolidar a distribuição verificável da série 1.1.x — `v1.1.0` já está publicada como release Linux x86_64 e a fonte atual `1.1.1` aguarda autoridade separada de tag/release — com artefatos assinados/proveniência, canais adicionais e evidência verificável por alvo.

**Escopo remanescente:**
- autorização explícita para novas tags/releases (o plano não a concede; `v1.1.0` é a release publicada atual e a fonte `1.1.1` permanece não publicada até autorização separada);
- binários assinados ou com proveniência verificável, checksums, SBOM, licenças e notas de release por alvo;
- instaladores ou canais para Cargo, Homebrew, Scoop, WinGet e gerenciadores Linux, sem exigir todos de uma vez;
- política de suporte, depreciação, migração, reporte de vulnerabilidades e janela de compatibilidade;
- expansão para Windows arm64, FreeBSD e Android/Termux somente após runners e testes nativos verificáveis;
- documentação de instalação, upgrade, rollback e remoção, preservando dados e configurações locais.

**Aceitação mínima:** release authority registrada; artefatos por alvo com hash e assinatura/proveniência; smoke de instalação/upgrade/rollback; matriz de compatibilidade publicada; nenhuma alegação de suporte além dos alvos executados.

**Dependências:** PDP-18/PDP-19 para os limites de runtime e compatibilidade; autoridade separada para tag/release/deploy.

#### PDP-02 — Governança contínua, prontidão e evidências

**Origem:** GOV-01, GOV-02, GOV-07, F02, F05, RP-04, E03/E05, partes de TSF-05.

**Objetivo:** tornar explícitas e consultáveis as condições objetivas de cada transição, a validade das evidências e a prontidão para um alvo específico, sem criar um segundo ledger.

**Escopo remanescente:**
- condições de entrada/saída por transição (exploração → especificação → implementação → verificação → aceitação → publicação → operação), com caminhos de reparo, pausa e retomada;
- consulta de prontidão por change, incremento, snapshot ou artefato, distinguindo `PASS`, `FAIL`, `PENDING`, `UNKNOWN`, `STALE`, `NOT_APPLICABLE` e `BLOCKED`;
- grafo consultável `requisito → cenário → critério → evidência → snapshot`, com detecção de links órfãos, evidência velha e claim sem prova;
- distinção entre executado agora, herdado válido, apenas inspecionado, alegado e desconhecido;
- distinção entre autorização concedida, capacidade de executar e evidência para avançar; autonomia não é consequência automática de teste verde (GOV-05);
- recusa de promoção automática por arquivo existente, campo `PASS` ou matriz completa;
- validação mecânica pré-spec-review de contratos e provas: SHAs completos contra o Git, fechamento do escopo de escrita contra owners de aceitação/prova/testes e placeholders/relatórios planejados (origem: `LL-063`, diferida na Seção 10); a sincronização de próxima ação/checkboxes com o run record foi mecanizada por `pro5 run check-records` (ver nota na Seção 10).

**Aceitação mínima:** transição válida avança; transição sem precondição mostra bloqueador; evidência de snapshot antigo é rejeitada ou justificada; consulta é somente leitura e não publica; nenhuma evidência desconhecida vira sucesso; a checagem pré-review é somente leitura e falha em SHA/escopo/placeholder inválidos sem substituir a revisão semântica.

**Dependências:** PDP-04 para perfis/política; PDP-03 para integridade dos checks.

#### PDP-03 — Integridade dos checks de aceitação e testes da governança

**Origem:** F04, GOV-08, revisão da pasta externa 4.2, RP-07 (parte de test protection).

**Objetivo:** impedir que a mudança enfraqueça o próprio juiz e provar que os controles de governança falham quando devem falhar.

**Escopo remanescente:**
- identificar, no início da change, os checks que julgam o resultado (testes de aceitação, CI, runner, lint/typecheck, scripts de verificação);
- distinguir alteração legítima de teste, exigida pelo contrato, de remoção/skip/afrouxamento para obter verde;
- verificar a versão fixada do harness quando viável, sem instalar hooks ou alterar permissões do host como efeito colateral;
- cenários negativos: teste removido, assertiva enfraquecida, CI contornada, snapshot alterado, revisão independente ausente, publicação sem autoridade;
- suíte de governança com controles positivos e negativos, incluindo prova de que a proteção detecta a regressão;
- controles negativos derivados da garantia exata e verificação de mutação específica: cada guarda nova deve testar o estado real da fronteira, afirmar a recusa específica e o não vazamento, e falhar quando apenas essa guarda for desativada (origem: `LL-068`, diferida na Seção 10).

**Aceitação mínima:** remoção não autorizada de check protegido bloqueia; alteração autorizada é revisada e aceita; o teste da proteção falha quando a proteção específica é removida; guardas de filesystem/transação têm controle negativo no estado real da fronteira; nenhuma alegação de segurança real baseada apenas em teste offline.

**Dependências:** PDP-02.

#### PDP-04 — Roteamento por risco, perfis de fábrica e configuração como código

**Origem:** F03, TSF-02, TSF-11, GOV-04, GOV-06, revisão externa 4.4, E07/A08.

**Objetivo:** tornar explícita, versionável e validável a configuração efetiva da fábrica e o roteamento proporcional ao risco, preservando as configurações nativas dos hosts.

**Escopo remanescente:**
- perfis declarativos pequenos (por exemplo `android`, `web`, `backend`, `cli`, `library`, `migration`), compostos a partir do catálogo de skills e dos perfis existentes;
- matriz de risco/superfícies (UI, segurança, dados, API, infraestrutura, supply chain, operações destrutivas, pagamentos/autenticação) e lista “sempre humana”;
- schema mínimo de configuração da fábrica, com versão, precedência, proveniência, valores desconhecidos e incompatibilidades;
- `check`/`diff`/dry-run antes de aplicar; preservação de customizações e recusa de migração destrutiva;
- catálogo estruturado de capacidades e sugestões contextuais, sem novo agente permanente nem catálogo canônico concorrente.

**Aceitação mínima:** perfis diferentes produzem orientação relevante sem carregar todas as skills; caso híbrido preserva as especializações; perfil/config inválidos falham explicitamente; nenhum perfil reduz gate obrigatório ou altera modelo/effort implicitamente; projeto antigo continua funcionando.

**Dependências:** PDP-02/PDP-03 para prontidão e integridade.

#### PDP-05 — Readiness de repositório e profundidade de adoção

**Origem:** F01, F02, revisão externa 4.1 e 4.10.

**Objetivo:** evitar habilitar a fábrica em um repositório cujo ambiente ou baseline não é confiável e orientar a profundidade de adoção sem criar modos concorrentes.

**Escopo remanescente:**
- veredito `Ready`, `Blocked` ou `Ready with limitations` para Git, branch/base, worktree, toolchain, dependências, lint, typecheck, testes, build e, quando aplicável, aplicação/rota real;
- registro de falhas herdadas, flakiness e limites, sem “consertar” o baseline enfraquecendo checks;
- guia curto de profundidade: exploração, manutenção direta, SDD e fábrica completa, sem escada de maturidade que implique autonomia superior;
- integração com `setup-pentapro`, `software-factory` e `penta-pro`, sem novo arquivo obrigatório para toda tarefa.

**Aceitação mínima:** ambiente pronto avança; ambiente bloqueado impede apenas a atividade dependente; falha herdada é explicitamente escopada; mudança pequena não dispara fábrica completa; nenhuma prontidão é inferida de arquivo presente.

**Dependências:** PDP-02.

---

### Fase 1 — Qualidade de engenharia, contexto e avaliação

#### PDP-06 — Arquitetura executável e geração determinística

**Origem:** RP-01, RP-08, F06, E10.

**Objetivo:** tornar fronteiras arquiteturais selecionadas verificáveis e reduzir drift/transcrição em artefatos deriváveis, sem impor um estilo arquitetural universal.

**Escopo remanescente:**
- mapa de componentes no PROJECT existente: responsabilidade, paths, interfaces públicas, dependências permitidas/proibidas, testes e ADR;
- fitness checks executáveis para as regras acordadas, com diagnóstico de localização e reparo;
- geração determinística para material mecânico (schemas, clientes, manifests, fixtures), com `source_refs`, `generator_version`, digest, política de edição manual e comando de reprodução;
- detecção de drift e preservação de customizações; falha de geração não é sucesso;
- nenhuma regra vira gate obrigatório sem decisão do projeto.

**Aceitação mínima:** dependência proibida é detectada; dependência permitida não gera falso positivo; regeneração idempotente; edição manual não desaparece sem diagnóstico; custo de manutenção justifica o controle.

**Dependências:** nenhuma; pode começar em paralelo com PDP-02/PDP-03.

#### PDP-07 — Contexto recuperável e resumos operacionais

**Origem:** RP-02, TSF-05, TSF-07, F08.

**Objetivo:** preservar a integridade do contexto após compactação e oferecer visões compactas de trabalho e decisões sem criar um segundo ledger.

**Escopo remanescente:**
- referências de evidência com `original_ref`, digest, snapshot, seleção, intervalos omitidos, cobertura, status de execução e redaction;
- handoff com objetivo, contrato, decisões abertas, último efeito confirmado, falhas e próxima ação;
- resumo de atividade e “Decision Inbox” derivados de `run.json`/`events.jsonl`, com identidade, deduplicação, estados pendente/resolvida/cancelada/obsoleta e links para a evidência original;
- distinção entre fato, interpretação e recomendação; uso/tokens desconhecidos permanecem desconhecidos;
- leitura somente, sem notificação automática, dashboard obrigatório ou duplicação de registros.

**Aceitação mínima:** log longo com falha no meio é recuperável sem perder exit code; segredo sintético não vaza; evidência de snapshot antigo é rejeitada; resumo não altera a fonte; decisão de versão antiga não é aplicada cegamente.

**Dependências:** PDP-02 para estados de evidência.

#### PDP-08 — Confiabilidade de ativação de skills e cadeia de suprimentos do harness

**Origem:** RP-03, RP-05, revisão externa 4.5.

**Objetivo:** verificar se a skill certa chega ao agente no momento certo e tratar skills externas, hooks, MCP, plugins e scripts como parte da superfície de confiança da fábrica.

**Escopo remanescente:**
- matriz de ativação/aplicação por host e contexto: descoberta, carregamento observado, aplicação, resultado e controles negativos;
- camadas `invariant`, `procedure`, `reference`, `deterministic_check` e `host_adapter`, com owner canônico e projeções;
- modelo de ameaça para skill/instalador/hook/MCP/plugin: origem, versão/commit, digest, licença, capacidades, efeito de instalação, escopo de dados e política de atualização;
- fixtures adversariais: instrução para exportar dados, hook não revisado, credencial sintética, alteração de gate, path escape e scanner expondo segredo;
- fallback honesto quando o host não oferece isolamento ou uma skill está ausente.

**Aceitação mínima:** skill correta é aplicada em casos multi-turn e ambíguos; ativação indevida não aumenta; revisão rejeita conteúdo malicioso e preserva dados; limitação de host é declarada, não mascarada.

**Dependências:** PDP-04 para catálogo/perfis; PDP-03 para proteção de gates.

#### PDP-09 — Instalação desejada e recibos de compatibilidade

**Origem:** RP-09, TSF-11, P10.07, revisão externa 4.1.

**Objetivo:** reconciliar estado desejado, observado e base de instalação sem destruir customizações, e separar compatibilidade declarada de capacidade real.

**Escopo remanescente:**
- modelo `desired`/`observed`/`base` com classificação `match`, `missing`, `drift`, `conflict`, `duplicate`, `unknown origin`;
- preview/diff antes de aplicar; conflito exige decisão; nenhuma versão antiga arbitrariamente parecida é assumida como base;
- matriz de capacidades por host (descoberta, delegação, isolamento, confirmação de ação, logging, compactação, exit status) com estados suportado/indisponível/não testado;
- instalação de Engine, plugin e skills separada de iniciar agentes, alterar configurações globais ou publicar;
- rollback interrompido e preservação de bytes/configurações de modelo.

**Aceitação mínima:** instalação limpa, repetida, duplicada, customizada e sem proveniência são classificadas corretamente; preview não escreve; conflito não é silenciado; capacidade não é inferida de template.

**Dependências:** PDP-04/PDP-08.

#### PDP-10 — Rubricas de design, verificação de resultado e compreensão humana

**Origem:** RP-10, RP-11, GOV-03.

**Objetivo:** avaliar se a entrega atende ao problema e ao comportamento prometido, não apenas se compila e passa em testes técnicos.

**Escopo remanescente:**
- rubricas contextuais para web, Android e terminal: tarefa principal, hierarquia, estados, acessibilidade, identidade e ética;
- níveis de evidência: técnica, comportamental, de sistema, de jornada do usuário e de produto, sem hierarquia matemática de confiança;
- handoff de compreensão: o que mudou, invariantes, como reproduzir, onde modificar com segurança, limites desconhecidos e sinais pós-entrega;
- observação pós-entrega somente quando autorizada; caso contrário, declarar impacto desconhecido;
- nenhuma rubrica universal, pontuação automática ou screenshot como prova de tarefa concluída.

**Aceitação mínima:** testes verdes não escondem violação do objetivo; jornada representativa executada quando exigida; captura não substitui interação; rubrica não premia estética sem tarefa; humano consegue explicar e reproduzir a entrega.

**Dependências:** PDP-02/PDP-07.

#### PDP-11 — Federação de contratos entre repositórios

**Origem:** RP-12.

**Objetivo:** permitir que produtos com app, API, biblioteca ou múltiplos serviços compartilhem um contrato canônico sem duplicar a verdade ou exigir monorepo.

**Escopo remanescente:**
- referência federada versionada e somente leitura: `contract_id`, `source_repo`, `source_revision`, path, digest e `compatibility_check`;
- revisão fixa para uso offline; sem buscar `latest` automaticamente para decidir contrato;
- change que atravessa repositórios referencia o ID canônico, consumidores afetados, owners e evidência por revisão;
- falha de acesso vira evidência indisponível ou snapshot antigo rotulado; nunca estado inventado;
- sem servidor, serviço externo ou transferência implícita de credenciais por padrão.

**Aceitação mínima:** consumidor antigo, atualização parcial, contrato removido e path alterado são diagnosticados; um contrato governa semântica comum; detalhes de UI/runtime permanecem locais; nenhuma publicação cruzada é inferida.

**Dependências:** PDP-02/PDP-09.

#### PDP-12 — Avaliação comparativa, replay histórico e diversidade de modelos

**Origem:** F09, F10, revisão externa 4.8/4.9, piloto Anthropic, P10.14 (parte não validada), próximo experimento da retrospectiva do piloto.

**Objetivo:** produzir evidência comparável sobre qualidade, custo e confiabilidade em vez de inferir eficácia de contagem de invocações ou de um único trial.

**Escopo remanescente:**
- isolamento real de avaliação por trial: fixture, skill, credencial, rede e artefatos exportados; probes negativos de leitura/escrita;
- replay de PRs históricos representativos, com tarefa reconstruída sem vazamento da solução, grader independente e ambiente fixo;
- diversidade de modelo/provider em risco alto, registrando modelo observado e declarando quando não disponível;
- comparação baseline × candidato × sem-coleção, com repetições, dispersão, falhas e custos observados;
- avaliação de setup completo em repositório vazio e retomada após mudança de revisão;
- relatório por caso, host, modelo e revisão, sem generalização universal.

**Aceitação mínima:** grader aceita arquitetura correta diferente e rejeita regressão semeada; isolamento é comprovado por probe negativo; custo/tempo desconhecido permanece desconhecido; conclusão é limitada ao caso e ao ambiente testados.

**Dependências:** PDP-08/PDP-09; pode usar PDP-07 para evidência.

---

### Fase 2 — Autonomia operacional e coordenação

#### PDP-13 — Isolamento proporcional de recursos paralelos

**Origem:** F07, revisão externa (isolamento de execução paralela).

**Objetivo:** evitar interferência em portas, bancos, fixtures, processos, caches e diretórios temporários quando houver trabalho paralelo.

**Escopo remanescente:** inventário de recursos compartilhados; ownership e recuperação após crash; portas/dados/fixtures isolados; limpeza apenas do que pertence à tarefa; fallback serial quando o host não isola; sem instalador de containers ou segundo orquestrador.

**Aceitação mínima:** conflito de porta/banco/cache é detectado; teardown não atinge recurso alheio; isolamento indisponível é declarado; execução serial preserva evidência.

**Dependências:** PDP-04/PDP-07.

#### PDP-14 — Autoridade recorrente e política permanente para automações

**Origem:** F11, revisão externa 4.7.

**Objetivo:** permitir trabalho recorrente ou agendado somente com autorização explícita, escopo, duração, revogação e auditoria.

**Escopo remanescente:** template de standing policy com propósito, frequência, entradas confiáveis/não confiáveis, ações permitidas/proibidas, gates, stop conditions, destino do resultado, autorização/expiração/revogação; distinção entre template, grant e scheduler real; sem hooks ou jobs globais instalados por padrão.

**Aceitação mínima:** grant expirado/revogado não executa; conteúdo não confiável não vira instrução; efeito incerto é reconciliado; resultado não autoriza merge/deploy; host sem scheduler mantém execução por sessão.

**Dependências:** PDP-02/PDP-03/PDP-13.

#### PDP-15 — Intake por fila de issues

**Origem:** F12, revisão externa 4.6.

**Objetivo:** permitir triagem de trabalho vindo de issue tracker sem transformar label ou PR em autoridade universal.

**Escopo remanescente:** adapter opcional GitHub/GitLab; label só é autorização se o repositório restringir quem aplica; corpo/comentários como dados não confiáveis; disposição `ACCEPT`/`NEEDS-INFO`/`REJECT`; deduplicação, mudança de escopo, comentário stale e retomada; projeto local continua first-class; sem auto-merge.

**Aceitação mínima:** comentarista/label não autorizado não inicia trabalho privilegiado; duplicata não processa duas vezes; escopo alterado exige decisão; merge humano é evidência apenas dentro da política do projeto.

**Dependências:** PDP-14, PDP-02.

#### PDP-16 — Limites de orçamento e manutenção proativa

**Origem:** F13, F14.

**Objetivo:** limitar consumo e executar verificações proativas somente quando o runtime permitir controle real e houver autoridade.

**Escopo remanescente:** limites de tempo, tentativas, chamadas, concorrência, tokens e custo onde observáveis; thresholds de aviso/checkpoint/limite; reserva e concorrência sem dupla contagem; checkpoint útil antes da exaustão; manutenção proativa read-only e deduplicada (dependências, drift, testes flaky, benchmark, compatibilidade), com findings acionáveis e sem auto-modificação da fábrica.

**Aceitação mínima:** limite real não admite trabalho além do bound; overrun é medido e declarado; limite não pula gate; finding proativo não autoriza correção; falso positivo e custo de triagem são medidos.

**Dependências:** PDP-14/PDP-17; limites de token/custo só com suporte real do host.

#### PDP-17 — Execução orientada a eventos

**Origem:** F15.

**Objetivo:** estudar despacho reativo sobre o lifecycle existente sem criar segundo orquestrador, broker obrigatório ou replay de efeitos históricos.

**Escopo remanescente:** eventos confiáveis e acionáveis, schema/versão, identidade, proveniência, causalidade, idempotência, duplicata/atraso/ordem, backpressure, retry e crash; eventos de auditoria separados de trabalho pendente; reações determinísticas versus julgamento do orquestrador; replay sintético antes de efeito externo; sem daemon por padrão.

**Aceitação mínima:** evento duplicado/fora de ordem não duplica efeito; aprovação forjada e snapshot stale são recusados; gate obrigatório permanece; falha após efeito é reconciliada; workflow por sessão continua funcionando sem o componente.

**Dependências:** PDP-02/PDP-03/PDP-14; F13 se limites forem usados.

---

### Fase 3 — Evolução do Engine e compatibilidade

#### PDP-18 — Hardening transacional e de filesystem residual

**Origem:** limites aceitos do I12, especificação inicial (5.5, 8.3), lacunas registradas em `PRODUCTION` e `PROOF`.

**Objetivo:** reduzir as janelas que o I12 explicitamente deixou fora de escopo, sem alegar garantias que o filesystem ou o runtime não oferecem.

**Escopo remanescente:**
- atomicidade multi-arquivo com journal/manifest, precondições, staging, commit marker e recuperação;
- teste empírico de power-loss e durabilidade de diretório no Windows;
- envelhecimento/diagnóstico de stale lock e retomada de journal pré-I12 não terminal;
- janelas TOCTOU entre check e `rename`/`remove`/restore;
- eliminação da janela check→open em seletores de leitura como `pro5 audit report` por abertura relativa a descritor/handle e no-follow, com identidade do registro e testes nativos Windows/macOS de contenção, symlink/junction, mismatch e não vazamento (origem: `LL-066`, diferida na Seção 10);
- `F_FULLFSYNC` no macOS e comportamento em filesystems sem hard link;
- clareza de qual garantia é por arquivo, por transação e por diretório.

**Aceitação mínima:** crash em cada fronteira converge para `complete` ou `rollback`; power-loss não produz estado ambíguo não diagnosticável; lock órfão tem procedimento seguro; aberturas de `audit report` não dependem de caminho revalidado e a contenção é comprovada nas plataformas declaradas; garantia declarada corresponde ao teste executado.

**Dependências:** PDP-01; nova change com spec review, pois altera o contrato transacional aceito.

#### PDP-19 — Compatibilidade OpenSpec além da versão pinada, escala e segurança

**Origem:** especificação inicial (3, 8.3, 9, 10), I9/I10, limites de paridade.

**Objetivo:** manter a compatibilidade honesta quando o upstream evoluir e elevar a evidência de escala e segurança.

**Escopo remanescente:**
- matriz de versões OpenSpec suportadas, com política de bump, depreciação e migração; não presumir paridade de versões futuras;
- benchmark com corpus maior (por exemplo 10 mil requisitos, 100 changes), p95, RSS e paralelismo, separando overhead do Engine de subprocessos;
- suíte adversarial de segurança: path traversal, symlink/hardlink/junction, YAML/Markdown malicioso, JSON profundo, estado/evidência manipulado, ações externas repetidas;
- revisão de dependências, licenças, SBOM e advisories por release;
- `doctor`/diagnóstico reproduzível e runbooks para corrupção de ledger, conflito de writers, lock órfão, store indisponível e archive/push/deploy incerto.

**Aceitação mínima:** versão não suportada falha de forma explícita; benchmark é reproduzível e não manipulado; controles adversariais têm caso positivo e negativo; advisories e licenças são registrados por release.

**Dependências:** PDP-01/PDP-18.

#### PDP-20 — Paridade opcional de interfaces: API, MCP e TUI

**Origem:** TSF-01, especificação inicial (7, 8), E01.

**Objetivo:** expor as operações do Engine por mais de uma interface sem duplicar semântica, autoridade ou validação.

**Escopo remanescente:**
- contratos de operação com identidade de alvo, permissões, códigos de saída, JSON estável e erros acionáveis;
- CLI como interface canônica inicial; biblioteca/API, MCP read-only e TUI somente após estabilização;
- paridade de comportamento entre interfaces, com testes de equivalência;
- MCP read-only por padrão; ações mutáveis com autorização explícita e sem bypass de gate;
- ausência do Engine preserva o fallback atual, sem alegar equivalência.

**Aceitação mínima:** operação em duas interfaces produz semântica e referências compatíveis; chamada não autorizada é recusada sem efeito; erro é interpretável por agente e humano; nenhuma interface contorna gate.

**Dependências:** PDP-01/PDP-02/PDP-04.

## 4. Ordem recomendada

| Ordem | Item | Por que agora |
| --- | --- | --- |
| 1 | PDP-01 | Fecha o candidato 1.0 e evita release sem proveniência/suporte |
| 2 | PDP-02 | Fundação para prontidão, evidência e transições |
| 3 | PDP-03 | Protege o juiz antes de ampliar autonomia |
| 4 | PDP-04 | Torna perfis/risco/configuração explícitos e validáveis |
| 5 | PDP-05 | Evita habilitar a fábrica em ambiente não confiável |
| 6 | PDP-06 | Ganho de legibilidade/geração com risco controlado |
| 7 | PDP-07 | Reduz perda de contexto e dispersão de decisões |
| 8 | PDP-08 | Protege a cadeia de suprimentos e a ativação de skills |
| 9 | PDP-09 | Torna instalação/upgrade reconciliável |
| 10 | PDP-10 | Conecta entrega a resultado e compreensão humana |
| 11 | PDP-11 | Federação somente quando houver fronteira real entre repos |
| 12 | PDP-12 | Mede o que foi adotado antes de ampliar autonomia |
| 13 | PDP-13 | Isolamento necessário para paralelismo seguro |
| 14 | PDP-14 | Autoridade recorrente precede automação permanente |
| 15 | PDP-15 | Fila de issues só depois de autoridade/verificação |
| 16 | PDP-16 | Orçamento/manutenção proativa dependem de controle real |
| 17 | PDP-17 | Eventos por último entre os mecanismos de autonomia |
| 18 | PDP-18 | Hardening transacional residual do Engine |
| 19 | PDP-19 | Compatibilidade futura, escala e segurança |
| 20 | PDP-20 | Interfaces adicionais após o núcleo estabilizado |

As pendências diferidas de `LL-063`, `LL-066` e `LL-068` não criam itens novos nem prioridade autônoma: entram no escopo de `PDP-02`, `PDP-03` e `PDP-18`/`PDP-19`, conforme a Seção 10.

## 5. Rastreabilidade das proposições

| Origem | Itens remanescentes | Destino |
| --- | --- | --- |
| Documento 1 — A/K/E/V | A08/A09, E01/E03/E07/E08, parte de K03–K10 | PDP-04, PDP-02, PDP-07, PDP-08 |
| Documento 2 — TSF | TSF-01, TSF-02, TSF-05, TSF-07, TSF-11 | PDP-20, PDP-04, PDP-07, PDP-09 |
| Documento 3 — F01–F15 | F01–F15 (exceto duplicações já cobertas) | PDP-05, PDP-02, PDP-03, PDP-04, PDP-06, PDP-07, PDP-13, PDP-14, PDP-15, PDP-16, PDP-17, PDP-12 |
| Documento 4 — RP-01–RP-12 | RP-01–RP-05, RP-08–RP-12 | PDP-06, PDP-07, PDP-08, PDP-09, PDP-10, PDP-11 |
| Documento 5 — PD-01–PD-06 | Nenhum (absorvido pelo `penta-pro`) | — |
| Documento 6 — GOV-01–GOV-08 | GOV-01–GOV-08 (consolidados) | PDP-02, PDP-03, PDP-04, PDP-10 |
| Plano de 25/11 — P01–P13 | Nenhum item de contrato; permanece apenas validação comparativa | PDP-12 |
| Plano futuro antigo F01–F12 | Duplicado pelo documento 3 | — |
| Revisão da pasta externa | Readiness, integridade de checks, risco, auditoria, fila, standing policy, diversidade, replay, maturidade | PDP-05, PDP-03, PDP-04, PDP-08, PDP-15, PDP-14, PDP-12 |
| Especificação inicial do Engine | Release/distribuição, plataformas, interfaces, hardening residual, escala/segurança | PDP-01, PDP-18, PDP-19, PDP-20 |
| Anthropic adoption | Isolamento de grading, piloto real, revisão comparativa | PDP-12 |
| ChuteGo adoption | Nenhum (adotado) | — |
| Retrospectiva do piloto | Próximo experimento de setup real/agente | PDP-12 |
| Lições aprendidas (2026-12-21) | `LL-063`, `LL-066`, `LL-068` diferidas na Seção 10 | PDP-02, PDP-03, PDP-18/PDP-19 |
| Proposta de engenharia em escala de agentes (avaliada em 2026-12-23) | Itens não desenvolvidos de §5–§7 (§11): isolamento/integração de escrita paralela, métricas comparativas contínuas, seleção conservadora de testes/CI, quarentena controlada de flaky, colisões de migrations em consumidores, promoção/proveniência | PDP-13, PDP-02, PDP-03, PDP-12, PDP-16, PDP-07, PDP-06, PDP-01, PDP-04 |

## 6. Regras de execução

1. Este plano não autoriza implementação. Cada item exige uma change nativa em `pentapro/changes/<name>/`, cinco pilares, spec review independente, implementação, verificação, revisão, aceite explícito e fechamento.
2. Não iniciar autonomia recorrente, fila, budget ou evento sem as fundações PDP-02/PDP-03/PDP-14 e sem host que ofereça o mecanismo real.
3. Não converter hipótese em promessa: custo, qualidade, economia de tokens, independência de modelo e isolamento exigem medição; valores desconhecidos permanecem desconhecidos.
4. Não criar segundo ledger, segundo orquestrador, memória paralela, catálogo concorrente ou gate que contorne o existente.
5. Preservar configurações de modelo/effort, customizações, históricos, IDs estáveis, autoridade e trabalho não relacionado.
6. Release, tag, deploy, merge, publicação em registry e adoção em consumidores continuam autoridade separada.
7. Se um item for rejeitado por evidência, registrar a decisão e retirá-lo do plano ativo; não reabrir automaticamente o que já foi entregue.

## 7. Limites deste plano

- É uma consolidação de propostas, não uma especificação técnica completa de cada item.
- A ordem é uma recomendação; dependências reais, risco e capacidade do host podem justificar outra sequência.
- Itens marcados como “implementado” referem-se ao contrato e à evidência registrados no repositório, não a garantia universal de comportamento em todos os modelos, hosts ou projetos.
- O conteúdo original dos 13 documentos permanece no histórico Git; este plano não reescreve os fatos históricos, apenas decide o que segue aberto.

## 8. Convergência dos scripts de runtime ao Pro5 (Tarefas 1–6)

**Status (reconciliado em 2026-12-19):** implementado e aceito como Tarefas 1–6 pela change arquivada [factory-pro5-convergence](../pentapro/changes/archive/2026-12-19_factory-pro5-convergence/change.md), com execução consolidada registrada no [proof arquivado](../pentapro/changes/archive/2026-12-19_factory-pro5-convergence/proof.md), no [run record](agents/runs/factory-pro5-convergence/run.json) e na [avaliação das respostas externas](agents/runs/factory-review-reconciliation/external-review-evaluation.md). Esta seção permanece como registro histórico de escopo e critérios originais, não como pendência aberta nem autorização de implementação adicional. A entrega consolidada em uma única change sucessora e os desvios divulgados de workflows/links históricos estão registrados no contrato e no proof arquivados.

**Relação com PDP-01–PDP-20:** estas seis tarefas detalham o caminho para tornar o Pro5 a ferramenta determinística principal dos fluxos de runtime do PentaPRO. Elas complementam os itens PDP já priorizados (especialmente PDP-02, PDP-04, PDP-08, PDP-10, PDP-18 e PDP-19) sem criar um roadmap concorrente nem reabrir entregas aceitas. No momento original da proposta, a rota com helpers Python permanecia válida até a change de cutover; após a convergência aceita, os nove helpers de runtime foram removidos e restam apenas as exceções justificadas documentadas na [matriz de paridade de runtime](reference/pro5-runtime-parity.md), não como promessa retroativa sobre scripts de manutenção, avaliação ou hosts.

**Exceções justificadas ao port:** adaptadores específicos do host (`plugin/opencode.mjs`), workflows/ações de host (`skills/pr-quiz/assets/pr-quiz.yml`), infraestrutura de avaliação e fixtures (`evals/`), ferramentas de manutenção/CI da coleção (`scripts/`) e tooling de release/paridade do Engine (`scripts/engine/`) não são scripts de runtime do PentaPRO e permanecem fora da substituição, salvo decisão futura específica. Cada tarefa abaixo exige change nativa própria com spec review, verificação, revisão independente, aceite e evidência; a ordem é sequencial e as dependências indicadas bloqueiam a tarefa seguinte.

#### Tarefa 1 — Primitivas nativas ausentes do Pro5

- **Escopo:** completar as operações nativas que faltam para cobrir os helpers de runtime: expor `run scope` com hashes `all`/`source`/`change` e hashes de change ativa; validar recibos de fechamento em índice/commit (classificação de diff, schema, identidade, histórico append-only, gates/fingerprints preservados e publicação primária); comparar corpo de perfil de agente com template e reportar `metadata_customized`; mesclar templates Git (`.gitignore`/`.gitattributes`) preservando regras existentes; e oferecer diagnóstico equivalente para perfis de agente.
- **Dependências:** nenhuma tarefa anterior; contratos aceitos I6–I8 e formatos v1 preservados.
- **Aceitação/evidência:** comandos Pro5 com saída humana/JSON estável, códigos de saída documentados, testes de unidade e integração cobrindo equivalência com os helpers atuais (incluindo casos negativos e round-trip do fingerprint), e evidência registrada na change da tarefa.
- **Exclusões:** alterar schemas v1 de `run.json`/`events.jsonl`/recibos, adicionar rede, daemon ou escrita global, ou remover os helpers Python nesta etapa.

#### Tarefa 2 — Robustez e contrato de erro da CLI

- **Escopo:** corrigir o panic de `pro5 task` sem argumentos (`parse_common(&args[1..])` em `src/plan.rs`) e auditar caminhos análogos de fatiamento/índice, argumentos ausentes, flags desconhecidas, entradas vazias/malformadas, ajuda e código de saída; garantir erros claros em stderr e JSON consistente quando `--json` se aplica.
- **Dependências:** Tarefa 1 concluída; nenhuma mudança incompatível de superfície já aceita.
- **Aceitação/evidência:** testes de regressão para cada caso encontrado (começando por `pro5 task` sem argumentos), suíte completa `cargo test --locked`, fmt/clippy e verificação de que nenhum pânico de slice/índice permanece nos parsers cobertos.
- **Exclusões:** mudar a semântica de comandos compatíveis com OpenSpec 2.4.1, criar novos comandos além dos necessários à correção ou alterar dependências sem aprovação.

#### Tarefa 3 — Migração dos helpers de runtime para comandos Pro5

- **Escopo:** portar para o Pro5 a semântica dos helpers de runtime PentaPRO — `run_state.py`, `run_events.py`, `command_evidence.py`, `check_delivery_receipts.py`, `check_agent_profiles.py`, `merge_git_templates.py`, `init_pentapro.py`, `publish_quiz.py` e `prototype_tools.py` — reutilizando as famílias existentes (`run`, `events`, `receipt`, `task`, `tdd`, `delivery`, `host`, `setup`, `bundle`, `lessons`, `profile`, `metrics`) quando já cobrirem o comportamento, ou adicionando subcomandos/opções documentados quando houver lacuna real.
- **Dependências:** Tarefas 1 e 2 concluídas; decisões de interface e compatibilidade documentadas em change própria.
- **Aceitação/evidência:** matriz de paridade helper→comando com casos positivos/negativos, testes diferenciais contra os helpers atuais enquanto existirem, preservação dos formatos de arquivo e saída, e comandos exercitados pela entrada real em projetos descartáveis.
- **Exclusões:** portar `plugin/opencode.mjs`, `assets/pr-quiz.yml`, `evals/` ou tooling de manutenção/CI/Engine; remover os scripts Python antes da aceitação da Tarefa 6.

#### Tarefa 4 — Fiação das skills, templates e agentes ao Pro5

- **Escopo:** substituir nas instruções vigentes das skills e templates as invocações obrigatórias a helpers Python pelos comandos Pro5 correspondentes (incluindo instalação, perfis, merge Git, recibos/fechamento, quiz e protótipos), mantendo contratos de fallback honestos quando o binário não estiver disponível e atualizando referências de papéis/agentes sem alterar preferências de modelo/esforço.
- **Dependências:** Tarefa 3 concluída e comandos equivalentes aceitos; catálogo de skills/templates mapeado.
- **Aceitação/evidência:** nenhuma instrução de runtime das skills exige Python quando o Pro5 cobre a operação; casos autorais de avaliação para uso normal, binário ausente e falha de operação; links/versões/empacotamento validados; perfis instalados preservados com metadados customizados.
- **Exclusões:** mudar comportamento de skills fora do escopo, alterar configuração global/host, remover rotas opcionais antes da cutover ou editar registros históricos/arquivados.

#### Tarefa 5 — Documentação, versões, inventário e empacotamento

- **Escopo:** atualizar README, guias atuais, referências de skills, versões de skill/plugin, histórico de bundle, manifesto de inventário de scripts, casos de avaliação e metadados gerados para refletir os comandos Pro5 e a lista de exceções justificadas.
- **Dependências:** Tarefas 3 e 4 concluídas; inventário de scripts e referências cruzadas mapeados.
- **Aceitação/evidência:** `scripts/verify.sh`, validador de coleção, testes de empacotamento/perfis e checagens de links/versões/whitespace verdes; inventário sem entradas obsoletas; documentação atual sem instruções concorrentes.
- **Exclusões:** alterar código Rust, dependências, workflows de CI ou conteúdo histórico; criar documentação além da necessária para ownership e operação.

#### Tarefa 6 — Substituição final dos scripts de runtime e medição

- **Escopo:** após paridade e fiação aceitas, remover do repositório os scripts de runtime PentaPRO substituídos (incluindo `run_state.py`, `run_events.py`, `command_evidence.py`, `check_delivery_receipts.py`, `check_agent_profiles.py`, `merge_git_templates.py`, `init_pentapro.py`, `publish_quiz.py` e `prototype_tools.py`, onde aplicável), manter apenas as exceções justificadas documentadas com dono e motivo, e medir a cutover com testes diferenciais, contagem de falhas/regressões e desempenho observado quando disponível.
- **Dependências:** Tarefas 3, 4 e 5 concluídas e aceitas; nenhuma referência ativa restante aos scripts removidos.
- **Aceitação/evidência:** busca no repositório confirma ausência de scripts de runtime PentaPRO substituídos e de referências ativas a eles; exceções listadas com justificativa; `bash scripts/verify.sh`, gates Cargo aplicáveis e testes de contrato/paridade aprovados; relatório de medição registra apenas métricas realmente observadas, com lacunas explícitas e sem promessa universal.
- **Exclusões:** remover exceções justificadas (`plugin/opencode.mjs`, `assets/pr-quiz.yml`, `evals/`, `scripts/`, `scripts/engine/`), ferramentas de release/paridade, fixtures ou registros históricos; apagar helpers antes da aceitação da mudança de cutover; declarar ganhos sem medição.

## 9. Pendências do anexo para a fábrica orientada a sprints

Esta seção mapeia explicitamente o que ainda está pendente no anexo histórico arquivado [pentapro-software-factory-improvements.md](../pentapro/changes/archive/2026-12-19_sprint-delivery/inputs/pentapro-software-factory-improvements.md), para a evolução do processo da fábrica de software em direção à operação **sprint-oriented** já adotada por `software-factory`/`penta-pro`/`software-delivery`. Ela é um índice de rastreabilidade, não um roadmap concorrente: cada pendência remanescente aponta para o item `PDP-*` que é dono do planejamento. A convergência de runtime (Tarefas 1–6) foi entregue, aceita e arquivada em 2026-12-19 e não é mais pendência; permanece apenas como registro histórico na Seção 8 e na [matriz de paridade de runtime](reference/pro5-runtime-parity.md). Nenhum item desta seção autoriza implementação por si só; cada um exige change nativa própria com spec review, verificação, revisão independente e aceite.

| Tema do anexo ainda não desenvolvido | Pendência para a fábrica sprint-oriented | Destino/organização |
| --- | --- | --- |
| Classificação de risco e autonomia proporcional (§13) | Classificação explícita de risco/superfícies e roteamento proporcional para decisões e gates da sprint, sem interromper tarefas rotineiras. | `PDP-04` (com `PDP-02`/`PDP-03` como fundações). |
| Isolamento operacional, sandbox, credenciais e limites (§12) | Separação runtime×sandbox, credenciais de curta duração, isolamento de recursos e fallback honesto quando o host não isola. | `PDP-08` (superfície de confiança/host), `PDP-09` (matriz de capacidades por host), `PDP-12` (isolamento de avaliação) e `PDP-13` (recursos paralelos). |
| Revisão adversarial e validação comportamental (§10.2, §11) | A lente adversarial, a proteção contra testes enfraquecidos e a comparação base×alterada já foram incorporadas como dever de revisão em `sprint-followup`; falta evidência comparativa/replay e isolamento de avaliação em escala. | `PDP-12` (avaliação comparativa, replay histórico, diversidade de modelos e isolamento por trial); `PDP-03` para integridade dos checks. |
| Métricas, melhoria contínua e revisão periódica (§16) | Coleta formal de métricas observáveis por sprint/run e revisão periódica de padrões de falha, retrabalho e intervenções humanas, sem auto-modificação não autorizada; o [piloto de métricas aceito](../pentapro/changes/archive/2026-12-23_factory-metrics-pilot/change.md) (ver §11) e [LL-081](agents/lessons-learned.md) já usam o ledger local existente antes de controles estruturais. | `PDP-12` (medição comparável) e `PDP-16` (orçamento/manutenção proativa); retrospectiva por run já existe em `software-factory`. |
| Limites de orçamento, operação recorrente e eventos (§16.1, §14) | Limites reais de tempo/tentativas/tokens/custo e política permanente para execução recorrente ou orientada a eventos, quando o host oferecer controle. | `PDP-14` (autoridade recorrente/standing policy), `PDP-16` (limites/manutenção proativa) e `PDP-17` (execução orientada a eventos). |
| Proteção dos checks de aceitação e testes da governança (§6.3, §11) | Mecanismos determinísticos para impedir remoção/afrouxamento de testes e provar que os próprios controles de governança falham quando devem falhar. | `PDP-03` (`PDP-02` para prontidão/evidências). |
| Integridade de ativação de skills e cadeia de suprimentos (§14) | Matriz de ativação por host, proveniência/digests e fixtures adversariais para skills, hooks, plugins e scripts externos. | `PDP-08`; `PDP-09` para instalação/recapacidades reconciliáveis. |

### Decisões de escopo já tomadas (não são pendências)

- **Papéis dedicados adicionais de arquitetura/segurança/QA:** a adaptação optou por reutilizar os owners existentes e acionar `peer-review`, `cybersec` e skills especializadas quando aplicável, em vez de criar novos agentes permanentes. Uma proposta futura nesse sentido exigiria justificativa e change próprios.
- **Gherkin/TDD obrigatórios em todos os casos:** permanecem opcionais/condicionais; `penta-pro` aceita Given/When/Then ou exemplos estruturados equivalentes e `software-delivery` exige test-first quando solicitado, requerido ou justificado pelo risco, com registro do check falho esperado e proibição de enfraquecer testes.
- **Registro de validação executada:** a primeira execução real do fluxo de sprint (change `sprint-delivery`) foi registrada em `skills/software-factory/evals/scenarios.md`, com limites explícitos; trials comparativos multi-modelo/host continuam em `PDP-12`, não nesta seção.

Itens já entregues ou absorvidos pelas changes arquivadas `sprint-delivery`, `sprint-followup`, `factory-pro5-convergence` e `factory-review-reconciliation` estão registrados em [PRODUCT](../pentapro/product/features.md), [PROJECT](../pentapro/project/architecture.md), [PROOF](../pentapro/proof/verification.md) e [PROCESS](../pentapro/process/index.md). A primeira linha de convergência das Tarefas 1–6 foi entregue e arquivada; seu registro histórico permanece na Seção 8, e os critérios de paridade/limites atuais estão na [matriz de paridade de runtime](reference/pro5-runtime-parity.md).

## 10. Pendências diferidas das lições aprendidas (2026-12-21)

As lições `LL-063`, `LL-066` e `LL-068` foram avaliadas em 2026-12-21 e deixaram pendências residuais não implementadas naquele momento (as correções já validadas naquelas lições permanecem registradas no arquivo histórico; apenas os itens abaixo ficam diferidos); ficam aqui registradas para changes futuras, sem autorizar execução. Os enunciados completos e as evidências permanecem no arquivo histórico [lessons-learned-archive-2026-12-21.md](agents/lessons-learned-archive-2026-12-21.md). Cada linha aponta para o item `PDP-*` dono do planejamento; não há roadmap concorrente.

| Lição diferida | Pendência futura | Motivo do deferimento | Dono no roadmap | Critério mínimo futuro |
| --- | --- | --- | --- | --- |
| `LL-063` | Mecanizar a validação pré-spec-review de contratos e provas: SHAs completos contra o Git, fechamento do escopo de escrita contra owners de aceitação/prova/testes, detecção de placeholders/relatórios planejados e sincronização de próxima ação/checkboxes com o run record. | A regra já é aplicada manualmente nas revisões; automatizá-la exige change e contrato próprios, com parser confiável e sem substituir a revisão semântica. | `PDP-02`, com `PDP-03` para integridade do gate. | Check somente leitura falha em SHA inválido, owner fora do escopo e placeholder, sem modificar arquivos nem declarar aprovação. |
| `LL-068` | Transformar em controle reutilizável a exigência de fixtures no estado exato da fronteira, assertiva da recusa específica/sem vazamento e prova de que desativar apenas a guarda faz o teste falhar. | As guardas atuais já seguem os controles negativos e a exigência está na orientação de revisão; uma suíte/framework de mutação de guardas exige desenho e escopo próprios. | `PDP-03`, com `PDP-18` para guardas de filesystem/transação. | Cada guarda nova tem controle negativo sensível à própria remoção; mutações rodam isoladas e não alteram o produto entregue nem o gate original. |
| `LL-066` | Eliminar a janela check→open no `pro5 audit report` por abertura relativa a descritor/handle e no-follow, preservar a identidade do registro e adicionar testes nativos Windows/macOS de contenção, symlink/junction, mismatch de ID e não vazamento. | A contenção estática atual cobre o alvo POSIX/compat e não havia runtime Windows exercitado; o hardening nativo e a evidência por plataforma exigem change própria no Engine. | `PDP-18`, com `PDP-19` para casos adversariais. | Aberturas de `run.json`/`events.jsonl`/`metrics.jsonl` não dependem de caminho revalidado; testes nativos comprovam recusa e ausência de vazamento nas plataformas declaradas, sem alegar universalidade. |

Nota (2026-12-22): o subitem de `LL-063` "sincronização de próxima ação/checkboxes com o run record" foi mecanizado pelo check somente leitura `pro5 run check-records` (change `factory-sync-release`, arquivada em `pentapro/changes/archive/2026-12-22_factory-sync-release/`); os demais subitens (SHAs completos contra o Git, fechamento do escopo de escrita e detecção de placeholders/relatórios planejados) permanecem diferidos em `PDP-02`, sem alterar a priorização deste plano.

## 11. Pendências da proposta de engenharia em escala de agentes (2026-12-23)

A [proposta de evolução para engenharia em escala de agentes](../pentapro/changes/archive/2026-12-23_factory-metrics-pilot/inputs/pentapro-agent-scale-engineering-proposal.md), motivada pelo [post de referência](../pentapro/changes/archive/2026-12-23_factory-metrics-pilot/inputs/tvykruta-i-spent-years-writing-c-and-c-at-microsoft-and-google-the-so.md), foi avaliada contra o fluxo atual do PentaPRO (intake pela skill `pentapro`, sem tickets/PRs, orquestração `software-factory`, publicação direta em `main` por `factory-shipper`). A change arquivada [factory-metrics-pilot](../pentapro/changes/archive/2026-12-23_factory-metrics-pilot/change.md) implementou apenas o incremento seguro recomendado: piloto leve de métricas usando o ledger Pro5 existente (`LL-081`) e clareza de ownership de recursos compartilhados/regra de integração em `execution.md`/`roles.md`. Os itens abaixo permanecem não desenvolvidos, foram considerados dignos de evolução futura e são mapeados aos donos `PDP-*` existentes; esta seção não cria PDPs novos, não constitui roadmap concorrente e não autoriza implementação.

| Tema ainda não desenvolvido | O que falta e valor futuro | Gatilho e limites | Dono no roadmap | Critério mínimo futuro |
| --- | --- | --- | --- | --- |
| Isolamento e integração de escrita paralela | Sondar capacidade real do host para worktree/sandbox isolado; detectar automaticamente sobreposição de paths e recursos exclusivos (fixtures, portas, caches, artefatos gerados); validar o conjunto combinado contra a base atual; invalidar evidência antiga após avanço da base; cair para execução serial quando isolamento não existir. | Só quando houver escritores concorrentes/PRs reais; o fluxo atual serializa escrita e paraleliza apenas revisão/verificação read-only. Instrução `read-only` não é fronteira de segurança; nenhum isolamento pode ser presumido. | `PDP-13` (principal), com `PDP-02`, `PDP-03` e `PDP-04`/`PDP-05` para prontidão/perfil. | Dois agentes com path sobreposto são detectados e serializados; arquivos diferentes que quebram o mesmo contrato são detectados na revisão integrada; base que avança invalida evidência antiga; host sem isolamento força serial; controles negativos provam bloqueio. |
| Medição contínua, comparação e retrospective baseada em evidência | Acumular o piloto em amostra de runs comparáveis; comparar tempo/espera/retrabalho/retries/CI/uso observado entre baseline e candidato; revisão periódica de padrões de falha e intervenções humanas; custo/tokens somente quando o host reportar. | Expandir o piloto existente sem novo ledger/dashboard; dados desconhecidos permanecem `null`/unknown; não inferir ganho de um único run nem comparar tarefas desiguais. | `PDP-12` (principal), com `PDP-16` e `PDP-07`. | Relatório por caso/host/modelo/revisão; comparação reproduzível baseline×candidato com dispersão/falhas; nenhuma conclusão universal; critérios de sucesso/falha e limites registrados. |
| Otimização de CI e seleção conservadora de testes em escala | Mapear impacto de testes e dependências; seleção conservadora com fallback amplo para infraestrutura/configuração/contratos/schema; lane rápida sem substituir a suíte completa no estado integrado; medir duração/custo/cancelamentos; distinguir cancelamento obsoleto de falha real. | Condicionado a baseline mostrar gargalo de CI/custo/volume; a suíte atual é modesta e o fluxo publica direto em `main`. Nunca remover check obrigatório para reduzir tempo nem tornar cancelado/skip/flaky invisível como sucesso. | `PDP-03` (principal), com `PDP-05`, `PDP-06` e `PDP-16`. | Suíte completa no estado integrado; mudanças de infraestrutura/configuração/schema/contrato ampliam para a suíte relevante/completa; cancelamento recebe classificação honesta; mutação mostra que a proteção falha quando removida. |
| Quarentena controlada de testes flaky | Política com owner, motivo, evidência de instabilidade, data de entrada, prazo/expiração, condição de retorno e execução não bloqueante quando viável, mantendo o teste visível. | Só após evidência real de flaky; não criar mecanismo para esconder regressão; gates críticos de segurança/dados/migração/release não podem sair sem decisão explícita documentada. | `PDP-03`, com `PDP-16`. | Teste quarentenado continua visível; owner/prazo/cobertura removida declarados; expiração exige corrigir, restaurar, substituir por evidência equivalente ou renovar com justificativa; remoção de gate crítico exige autoridade e risco documentado. |
| Colisões de migrations e recursos globais em projetos consumidores | Orientação/check reutilizável para projetos que tenham migrations/IDs/ordenação de revisões ou recursos globais compartilhados (manifests, locks, código gerado, schemas): detectar colisões, validar heads/upgrade/rollback e definir política de merge. | PentaPRO não tem banco nem migrations; não impor ferramenta (Alembic etc.) ou dependência ao repositório. Aplicar somente quando um projeto consumidor real tiver o domínio. | `PDP-06` (principal), com `PDP-13` e `PDP-04`/`PDP-05`. | Colisão de ID/ordenação detectada antes da integração; heads múltiplos bloqueados quando aplicável; upgrade a partir de estado suportado e rollback/forward-fix testados; mecanismo compatível com a stack real sem dependência universal. |
| Proteção de promoção a produção e artefatos de release | Ampliar proveniência/assinatura de artefatos e, para produtos implantados, smoke/health, rollback e — apenas em superfícies web — comparação DEV×PROD; promoção de artefato imutável e autoridade de deploy separada do CI. | PentaPRO CLI já publica checksums/SBOM licenças e mantém release/tag separados; assinatura/proveniência e proteção de promoção valem para distribuições futuras e produtos consumidores. Não criar branch/deploy fixos no PentaPRO nem promoção automática por CI verde. | `PDP-01` (artefatos/assinatura/proveniência), com `PDP-04` para risco/autoridade e `production-operations` como owner operacional. | Artefato promovido é imutável e verificável por hash/assinatura/proveniência; smoke/health/rollback ensaiados; nenhuma promoção automática por CI verde; nenhuma alegação além dos alvos efetivamente executados. |

**Condicionais/rejeitados para o fluxo atual (não são itens ativos):** merge queue e auto-merge só fariam sentido se o projeto migrasse para um fluxo de PRs com alto volume e espera medida, com autoridade própria de governança; não se aplicam ao intake por `pentapro` sem tickets nem à publicação direta em `main`. Também não entram como itens ativos: branches `develop`/`release/*` obrigatórios, ferramentas de migrations/containers/Bazel no PentaPRO, remoção da suíte completa em `main`, quarentena sem prazo/ocultação de falhas ou novos agentes permanentes de integração. Itens já previstos nos donos existentes (por exemplo `PDP-07` para handoff/contexto e `PDP-14`/`PDP-15`/`PDP-17` para autonomia recorrente, fila de issues — não adotada — e execução orientada a eventos) permanecem em seus respectivos donos sem duplicação nesta seção.
