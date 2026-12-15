# PentaPRO Engine — roadmap vivo

Status: **ativo**. Este documento é o índice vivo do programa PentaPRO Engine. Não substitui os contratos de change; cada incremento tem sua própria change com os 5 pilares, revisão de especificação, implementação, verificação, revisão independente, aceite do desenvolvedor e fechamento.

## Decisão de execução (2026-12-02, desenvolvedor)

- Concluir o **PentaPRO Engine primeiro** (código Rust + evidência), depois adaptar o processo da fábrica de software para usar a automação determinística do Engine.
- Executar **um incremento por vez**, em sequência: **I4 → I5 → I6 → I7 → I8 → I9 → I10 → I11 → I12 → I13 → I14**.
- Para cada incremento, seguir o fluxo: **abrir change → spec review → implementar em Rust → verificar + revisar → aceite do dev → consolidar/arquivar/publicar**.
- Esse fluxo é compatível com a software-factory: abre/resume change, especifica antes de implementação dependente, usa gates independentes de spec/verify/review, exige aceite explícito do dev, e só então consolida/arquiva/publica com autoridade registrada.

## Baseline concluída

| Inc. | Escopo | Change | Estado |
|---|---|---|---|
| I1 | Fundação Rust nativa: CLI `init/new/list/show/validate`, `--root/--json`, scaffolding seguro, lock, CI, coexistência | [`2026-11-26_engine-foundation`](../changes/archive/2026-11-26_engine-foundation/change.md) | Aceito/arquivado |
| I2 | Compat OpenSpec read-only `list --specs` e `show ID --type spec` | [`2026-11-27_openspec-reading`](../changes/archive/2026-11-27_openspec-reading/change.md) | Aceito/arquivado |
| I3 | Compat OpenSpec `validate ID --type spec [--json] [--strict]` | [`2026-12-02_openspec-validation`](../changes/archive/2026-12-02_openspec-validation/change.md) | Aceito/arquivado |

Referência de base: OpenSpec 2.4.1, commit `288182470c89874d098609396b98ce129ff4d4ab`, MIT (conforme notices do repositório).

## Incrementos (concluídos recentes e planejados)

| Inc. | Nome provisório | Objetivo | Requisitos I1 | Trilha | Dependência | Change | Estado |
|---|---|---|---|---|---|---|---|
| I4 | Stores/worksets/root/env/migration | Portabilidade OpenSpec: stores/worksets, paths, markers, precedência de config, seleção de root, fallback XDG, migração e layout legado preservado | ENG-010 (+ partes ENG-006/012 conforme contrato) | OpenSpec parity | I3 | [`2026-12-04_engine-stores-worksets`](../changes/archive/2026-12-04_engine-stores-worksets/change.md) | Aceito/arquivado (2026-12-04) |
| I5 | Interativo/completions/integrações | View/prompts interativos, completions, version/install/update, matriz de integrações/ferramentas suportadas | ENG-011 (+ ENG-006/012) | OpenSpec parity | I4 | [2026-12-05_engine-extended-parity](../changes/archive/2026-12-05_engine-extended-parity/change.md) | Aceito/arquivado (2026-12-05) |
| I6 | Task DAG/estado/eventos/receipts | Próxima tarefa elegível determinística, DAG/deps/ciclos, checkpoint CAS, eventos append-only, receipts/evidência, TDD evidence | ENG-013–016,029 | Automação determinística da fábrica | I5 aceito/arquivado/publicado | [2026-12-06_engine-task-state](../changes/archive/2026-12-07_engine-task-state/change.md) | Aceito/arquivado (2026-12-07); publicação registrada no run record |
| I7 | Consolidação/arquivo/entrega por aprovação | Consolidação/arquivo/entrega vinculados a aprovação; autoridade negada, snapshot stale, efeito incerto | ENG-017/018 | Automação determinística da fábrica | I6 | [2026-12-08_engine-approved-delivery](../changes/archive/2026-12-08_engine-approved-delivery/change.md) | Aceito/arquivado (2026-12-08) |
| I8 | Automação host/setup/packaging/métricas | Automação de host/setup/packaging/lições/profile/métricas; sem setup global ou invocação de host por padrão | ENG-019–024 | Automação determinística da fábrica | I7/contratos anteriores | [2026-12-09_engine-host-automation](../changes/archive/2026-12-09_engine-host-automation/change.md) | Aceito/arquivado (2026-12-09) |
| I9 | Paridade completa e 1.0 | Matriz completa de paridade, licenciamento, cross-platform, distribuição, performance medida; zero lacunas não contabilizadas | ENG-025/026 | Fechamento/1.0 | I4–I8 | [2026-12-10_engine-full-parity](../changes/archive/2026-12-10_engine-full-parity/change.md) | Aceito/arquivado (2026-12-10); 287 linhas de paridade (92/92 superfícies), 241 linhas de matriz, 3 linhas de prontidão 1.0 abertas; versão 0.1.0 |
| I10 | Fechamento 1.0 | Archive planning medido, revisão de advisories com correção, smoke install/upgrade/remove por alvo, verificação/revisão independentes, versão candidata 1.0.0 | ENG-025/026 | Fechamento/1.0 | I9 | [2026-12-10_engine-release-readiness](../changes/archive/2026-12-10_engine-release-readiness/change.md) | Aceito/arquivado (2026-12-10); versão candidata 1.0.0 |
| I11 | Runtime hardening | Hard links/process tree Windows, strict_json depth, exit class, receipt temp/`--repo`; sem nova superfície | ENG-025/026 | Hardening | I10 | [2026-12-10_engine-runtime-hardening](../changes/archive/2026-12-10_engine-runtime-hardening/change.md) | Aceito/arquivado (2026-12-10); desvio de aceite fechado pela run 48630821476 — journeys Windows 3/3, Linux x86_64 e macOS arm64 verdes |
| I12 | Transaction assurance | Recuperação em cada fronteira do journal, publicação sem clobber, leitura no-follow, durabilidade de diretório; sem nova superfície | ENG-017/018/019 | Hardening | I11 | [engine-transaction-assurance](../changes/archive/2026-12-11_engine-transaction-assurance/change.md) | Aceito e arquivado (2026-12-11); verificação/revisão independentes PASS; gates locais verdes; `i12-ci` fechado pelas runs 48780891534/48780891443 em `e8babd2` |
| I13 | OpenSpec parity refresh | Corrigir lacunas reais do 2.2.0 (`context`/`rules`/`operationGuidance`/`references`) e implementar as superfícies 2.3.0 (`lifecycle`, `instructions create`), atualizando assets e ledger; 2.4.x fica para I14 | ENG-025/026 | OpenSpec parity | I12 | [openspec-parity-refresh](../changes/archive/2026-12-14_openspec-parity-refresh/change.md) | **Aceita, arquivada e publicada em `f30a4e5` (2026-12-14)** — `i13-spec-08` PASS WITH NOTES; verifier final rodada 17 PASS WITH NOTES; reconciliação pós-aceite concluiu a baseline e fechou as notas de YAML exótico/amplitude de teste |
| I14 | OpenSpec 2.4.1 presets/store | Presets locais (`--preset`, add/update/extract), checkout dedicado (`store bind/unbind`, `checkout: dedicated`), `update --dry-run --json.asks` parcial; `init --scope` permanece a divergência de segurança I9-D-04 e não é reaberto pela I14 | ENG-025/026 | OpenSpec parity | I13 aceito/arquivado | [`2026-12-15_openspec-presets-store`](../changes/archive/2026-12-15_openspec-presets-store/change.md) | **Aceita, consolidada e arquivada em 2026-12-15** — `i14-spec-03` PASS WITH NOTES; verificação/revisão finais rodada 13 PASS WITH NOTES; ledger 2.4.1 com 434 linhas; publicação e CI registrados no run record |

## I9 concluído — paridade, cross-platform e prontidão 1.0 (2026-12-10)

A change [engine-full-parity](../changes/archive/2026-12-10_engine-full-parity/change.md) fechou o I9. O contrato dos cinco pilares e a matriz normativa (56 requisitos, 241 linhas efetivas; 268 linhas na matriz com decisões) passaram spec review independente (`spec-i9-01` FAIL → `spec-i9-02` PASS WITH NOTES, sem bloqueantes) e o desenvolvedor aprovou I9-D-01..25 em 2026-12-09. A implementação S1–S13 entregou as superfícies offline/project-scoped restantes, certificação nativa em Linux x86_64, macOS arm64 e Windows x86_64, builds release por alvo, tooling de licença/SBOM e performance medida; o ledger consolidado está em [parity-ledger.json](../../pentapro/proof/parity-ledger.json) e o estado de execução no [run record](../../docs/agents/runs/engine-full-parity/run.json). O gap de prontidão está em [s13-readiness-gap.md](../../docs/agents/runs/engine-full-parity/s13-readiness-gap.md) e o fechamento em [s14-closure.md](../../docs/agents/runs/engine-full-parity/s14-closure.md). Permanecem abertas três linhas de prontidão 1.0 — `I9-PERF-07` (archive planning), `I9-BOUND-12` (revisão de advisories) e `I9-REL-01` (gate de versão) —, portanto a versão permanece 0.1.0 e nenhuma paridade 1.0, certificação além dos três alvos ou release é declarada. Tag, release e deployment continuam autoridade separada.

## I10 concluído — fechamento da prontidão 1.0 (2026-12-10)

A change [engine-release-readiness](../changes/archive/2026-12-10_engine-release-readiness/change.md) foi autorizada pelo desenvolvedor para resolver os três itens de prontidão que o I9 deixou abertos e a verificação/revisão independentes ausentes. Entregas: medição da fase de planejamento do archive sem nova superfície de CLI, revisão de advisories contra o RustSec fixado (com upgrade de `serde_json`), smoke de install/upgrade/remove/rollback em cada runner certificado, verificação e revisão independentes e versão candidata `1.0.0`. A versão `1.0.0` é candidata, não release: tag, release e deployment continuam autoridade separada.

## I12 aceito e arquivado — transaction assurance (2026-12-11)

A change [engine-transaction-assurance](../changes/archive/2026-12-11_engine-transaction-assurance/change.md) entregou o I12, sucessor declarado do I11 para `TX-09`, TOCTOU e durabilidade: o contrato dos cinco pilares e a matriz de comportamento/oracle passaram spec review independente (`i12-spec-04` PASS WITH NOTES, sem bloqueantes), a implementação fechou com os gates locais verdes e a verificação/revisão independentes retornaram PASS (`i12-verify-07` com notas não bloqueantes, `i12-review-07` PASS) sobre `source 7826e4d4`; a rodada 6, sobre `94c2b965`, foi anterior. O desenvolvedor aceitou o resultado em 2026-12-11 e autorizou consolidação, arquivamento e push normal; o CI nos três alvos era desvio declarado (`i12-ci`) no aceite e foi fechado no commit publicado `e8babd2` pelas runs 48780891534 (Linux x86_64, macOS arm64, Windows Server 2022) e 48780891443 (collection). Escopo entregue: convergência de recuperação em cada fronteira do journal de closeout e setup, conclusão de moves, publicação sem clobber, leitura no-follow e sincronização de diretório no Unix, sem nova CLI, schema ou dependência. Multi-file atomicity, power-loss empírico, stale-lock e a transação do arquivo compat OpenSpec permanecem fora de escopo.

## I13 aceita, arquivada e publicada — OpenSpec parity refresh (2026-12-14)

A change [openspec-parity-refresh](../changes/archive/2026-12-14_openspec-parity-refresh/change.md) corrigiu as lacunas verificadas contra o OpenSpec 2.2.0 (`context`, `rules`, `operationGuidance`, `references`) e implementou as superfícies do 2.3.0 (`lifecycle actions`, `instructions create`, validação de lifecycle e assets/ledger 2.3.0). O alvo de compatibilidade é **OpenSpec 2.3.0** (`1cd87c4…`); presets, checkout dedicado e comportamentos 2.4.x permanecem na I14 e não são reivindicados. O contrato de cinco pilares e a matriz de comportamento/oracle passaram oito rodadas de spec review independente (sete FAIL e a rodada 8 PASS WITH NOTES, sem bloqueantes). A implementação, os assets 2.3.0, o ledger consolidado (363 linhas) e os testes de paridade foram concluídos; a verificação final independente (rodada 17) retornou PASS WITH NOTES, sem defeito funcional/segurança bloqueante. O desenvolvedor deu aceite explícito em 2026-12-14 e autorizou a publicação normal; a change foi consolidada, arquivada e publicada em `f30a4e5`. A reconciliação pós-aceite [engine-i13-reconciliation](../../docs/agents/runs/engine-i13-reconciliation/run.json) completou a atualização dos pilares/README/skill, corrigiu a detecção de duplicata na grafia YAML de propriedade isolada e adicionou as asserções de duplicatas em root regular. Tag, release, deployment e merge permanecem autoridade separada.

## I14 aceita, consolidada e arquivada — OpenSpec 2.4.1 presets/store (2026-12-15)

A change [openspec-presets-store](../changes/archive/2026-12-15_openspec-presets-store/change.md) entregou as superfícies offline e project-scoped do OpenSpec 2.4.1 (`28818247…`): presets locais (`preset add|update|extract`, `--preset`, resolução/merge e consumidores), checkout dedicado (`store: {id, checkout}`, `store bind|unbind`, binding e resolução de root/doctor) e `update --dry-run --json.asks` parcial. O contrato passou três rodadas de spec review (`i14-spec-03` PASS WITH NOTES mais confirmação do contrato reconciliado) antes da implementação; a verificação e a revisão independentes passaram com notas na rodada 13 (`i14-verify-13`, `i14-review-13`), sem bloqueantes, após um lote consolidado de correções autorizado pelo desenvolvedor. O desenvolvedor aceitou o resultado em 2026-12-15 e autorizou consolidação, arquivamento, commit normal e push normal; o ledger consolidado ficou em 2.4.1 com 434 linhas (290 I9 + 73 I13 + 71 I14) e 344 linhas de matriz, sem linhas abertas ou referências não resolvidas, preservando os snapshots 2.2.0 e 2.3.0. Limites e divergências registrados: presets de repositório recusados offline (`I14-D-02`), `asks` parcial (`I14-D-11`), hardening de symlink em caminhos gerenciados (`I14-D-09`), `init --scope`/prompts globais inalterados (`I14-D-14`) e as divergências herdadas I13-D-13/D-17/D-19; 2.5.x/2.6.x não é reivindicado. O harness diferencial completo não terminou (timeout), e runtime nativo Windows/macOS, CI e trials de host/modelo permanecem observações separadas. Tag, release, deployment e merge continuam autoridade separada.

## Regras de governança

- **Não desarquivar** changes concluídas; abrir nova change por incremento.
- **Sem implementação dependente antes de spec review** do incremento ativo.
- **Evidência antes de alegação:** testes/checks executados são registrados; limites permanecem explícitos.
- **Aceite do dev é explícito**; silêncio, tempo decorrido ou “passou nos testes” não são aceite.
- **Escopo sequencial:** só iniciar I(n+1) após I(n) aceito/consolidado/arquivado/publicado, salvo decisão explícita do desenvolvedor.
- Mudanças de roadmap exigem atualização deste doc e, quando aplicável, do `process/index.md`.

## Conformidade e rastreabilidade

- Ver [tabela de conformidade I1–I3](../../docs/history/audits/engine-conformance-i1-i3.md) (distingue evidência registrada em archive/run de reexecução nesta revisão).
- Ver [matriz de capacidades da fábrica por host/tooling](../../docs/reference/factory-capability-matrix.md) e [checklist de prontidão por host](../../docs/reference/host-readiness-checklist.md).

## Política de versão do Engine

- `Cargo.toml` declara `pentapro-engine` **1.0.0** como candidato (I10); a publicação de 1.0 depende do aceite e da autoridade de release. A fachada de compatibilidade reporta o OpenSpec fixado `2.4.1` desde a I14.
- Bumps de versão devem ser deliberados, alinhados a marcos aceitos/fechados e documentados em roadmap/change/release notes. A versão candidata `1.0.0` só se torna release com aceite explícito e autoridade separada.

## Reconciliação pós-I10 (2026-12-10)

A revisão read-only do fechamento I10 encontrou uma regressão no CLI de advisories e relatórios independentes presos a `b91ba57`. A reconciliação [engine-i10-reconciliation](../../docs/agents/runs/engine-i10-reconciliation/run.json) corrige o CLI, adiciona testes de `main()`, reexecuta a revisão de advisories fixada, refaz a verificação/revisão no snapshot corrigido, sincroniza os registros I10/coleção, amplia o inventário de scripts e atualiza a skill `pentapro-engine` instalada. Não altera comportamento do Engine nem decisões aceitas do I10. O estado de execução e a publicação estão no [run record](../../docs/agents/runs/engine-i10-reconciliation/run.json).

## Reconciliação pós-I13 (2026-12-14)

A revisão de fechamento da I13 encontrou a baseline documental ainda em 2.2.0, o README com o oráculo antigo e o lane de receipts do HEAD falhando porque um commit de evidência alterou gates governantes. A reconciliação [engine-i13-reconciliation](../../docs/agents/runs/engine-i13-reconciliation/run.json) atualiza os cinco pilares, README, roadmap, skill `pentapro-engine` e coleção instalada para o estado 2.3.0; corrige a detecção de duplicata na grafia YAML com propriedade em linha isolada; adiciona asserções de duplicatas em root regular; e publica o fechamento por commit primário + closeout receipts-only. Não altera o contrato aceito nem reabre a change arquivada.
