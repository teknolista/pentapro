# PentaPRO — Plano de melhorias do processo de fábrica de software

> **Status note (2026-12-18):** This is a historical Portuguese proposal preserved as received; it is not current runtime guidance. Its `pentapro` skill name predates the current owners (`penta-pro` and `software-factory`). Current workflow ownership lives in `skills/`, the [unified development plan](../../../../../docs/pentapro-unified-development-plan.md) and the [routing map](../../../../../docs/reference/SKILL-ROUTING.md); some proposals here may already be implemented or superseded.

**Documento:** `pentapro-software-factory-improvements.md`  
**Objetivo:** orientar um agente de IA a auditar e aprimorar o PentaPRO, incorporando práticas de execução autônoma, especificação verificável, testes de aceitação executáveis e controle de qualidade.  
**Princípio central:** uma solicitação do desenvolvedor deve transformar-se em uma entrega completa, verificável e pronta para avaliação humana, sem exigir que o desenvolvedor gerencie tarefas internas da fábrica.

---

## 1. Diretriz estratégica

A PentaPRO deve funcionar como uma fábrica de software orientada a solicitações completas (*request-driven delivery*).

O desenvolvedor apresenta, em um único prompt inicial, a necessidade, o objetivo e todo o detalhamento que já possui. A skill `pentapro` conduz a descoberta, faz as perguntas necessárias e, quando houver entendimento suficiente, inicia uma sprint autônoma.

Depois do início da sprint, a fábrica deve executar o ciclo completo: especificar, planejar, decompor, implementar, testar, revisar, corrigir, validar e preparar a entrega. O desenvolvedor não deve precisar autorizar cada tarefa, etapa, agente ou decisão técnica rotineira.

A fábrica só deve interromper a execução para consultar o desenvolvedor quando existir um impedimento realmente crítico que não possa ser resolvido de maneira segura e coerente pelo próprio agente, usando os requisitos, as restrições, a arquitetura e as políticas do projeto.

O objetivo é maximizar a autonomia operacional sem permitir que o agente altere silenciosamente o objetivo, os critérios de aceitação, as restrições de segurança ou decisões humanas já estabelecidas.

### 1.1 Princípios obrigatórios

1. **Uma solicitação do desenvolvedor = uma sprint de ponta a ponta.**
2. **Descoberta antes da execução:** esclarecer o trabalho antes de iniciar a implementação.
3. **Autonomia depois do início:** não interromper por dúvidas rotineiras ou decisões técnicas solucionáveis.
4. **Decisão autônoma documentada:** quando houver alternativas razoáveis, escolher a melhor conforme os critérios do projeto e registrar a decisão.
5. **Conclusão comprovada:** código implementado não significa trabalho concluído; é necessário demonstrar que os critérios foram satisfeitos.
6. **Entrega para avaliação humana:** a sprint termina quando o resultado está pronto para testes e aceitação pelo desenvolvedor.
7. **Correções humanas geram nova sprint:** solicitações de correção após a avaliação humana iniciam um novo ciclo pela skill `pentapro`.
8. **Continuidade entre sessões:** a execução pode atravessar múltiplas sessões e agentes, mas deve manter o mesmo estado persistente da sprint.
9. **Cinco dimensões preservadas:** todos os artefatos de especificação, planejamento, execução e evidência devem ser organizados dentro de `/pentapro`, nas dimensões PRODUCT, PROJECT, PRODUCTION, PROOF e PROCESS.
10. **Sem burocracia arquitetural antecipada:** criar apenas artefatos e controles que melhorem a execução, rastreabilidade, qualidade ou segurança.

---

## 2. Preservar a estrutura de cinco dimensões do PentaPRO

Novos artefatos podem ser introduzidos, mas não devem criar uma sexta dimensão, uma estrutura paralela ou uma pasta genérica fora do modelo existente.

Antes de adicionar ou mover arquivos, o agente deve inspecionar a estrutura real de `/pentapro` e as convenções já adotadas pelo repositório. Os nomes de arquivos e subpastas abaixo são propostas conceituais: adaptar à estrutura existente, preservando compatibilidade e evitando duplicação.

### 2.1 Mapeamento recomendado

| Dimensão | Responsabilidade no ciclo de entrega | Exemplos de artefatos |
|---|---|---|
| `PRODUCT` | Intenção, usuários, valor, escopo, regras, jornadas e comportamento esperado | solicitação normalizada, especificação funcional, requisitos, critérios de aceitação funcionais |
| `PROJECT` | Solução técnica, arquitetura, restrições, dependências, interfaces, plano e decisões | design técnico, plano de implementação, tarefas, decisões técnicas, análise de impacto |
| `PRODUCTION` | Instalação, configuração, migração, operação, observabilidade, recuperação e release | plano de implantação, migrações, configuração, rollback, readiness operacional |
| `PROOF` | Como comprovar que o resultado atende ao que foi especificado | testes de aceitação executáveis, testes unitários/integrados/E2E, evidências, relatórios de validação |
| `PROCESS` | Papéis, autoridade, sequência de trabalho, coordenação, revisões e encerramento | estado da sprint, progresso, logs de decisão, atribuições, revisões, relatório de entrega |

### 2.2 Regras para novos artefatos

- Não criar uma nova dimensão, como `DELIVERY`, `EXECUTION`, `QUALITY` ou `WORK`.
- Não mover a estrutura existente apenas para acomodar os exemplos deste documento.
- Não duplicar informações entre dimensões. Um artefato deve ter uma responsabilidade primária; outras dimensões podem referenciá-lo.
- Manter referências explícitas entre requisito, critério de aceitação, teste, tarefa, alteração de código e evidência.
- Usar formatos legíveis por humanos e processáveis por agentes. Markdown é adequado para especificações e relatórios; JSON/YAML pode ser usado para estados e estruturas que precisem de atualização automatizada.
- Evitar arquivos monolíticos de estado. Separar responsabilidades sem multiplicar documentos sem necessidade.
- Preservar o histórico e a compatibilidade com skills, agentes, scripts e projetos que já consomem os artefatos atuais.
- Se um artefato equivalente já existir, aprimorá-lo em vez de criar outro.

---

## 3. Relação entre `setup-pentapro`, `pentapro` e a sprint

A inicialização do ambiente e a execução de uma solicitação são processos distintos.

### 3.1 `setup-pentapro`: preparação inicial do ambiente

A skill `setup-pentapro` permanece responsável pela inicialização do ambiente de trabalho, conforme já definido no PentaPRO.

Ela não é uma sprint, não faz parte do ciclo de implementação de uma solicitação e não deve ser repetida como etapa de cada tarefa interna da fábrica, salvo quando houver necessidade real de preparar ou reparar o ambiente.

O trabalho de melhoria deve:

- Inspecionar a skill existente `setup-pentapro`.
- Preservar sua finalidade e seu fluxo.
- Evitar duplicar suas responsabilidades na skill `pentapro`.
- Garantir que a skill `pentapro` saiba verificar se a inicialização necessária já foi realizada e identificar problemas no ambiente.
- Se o ambiente não estiver preparado, seguir a política já definida para chamar ou orientar a execução de `setup-pentapro`, sem misturar setup com sprint.

### 3.2 `pentapro`: entrada e comando da fábrica

A skill `pentapro` é o ponto de entrada de cada solicitação de desenvolvimento, manutenção ou evolução.

O desenvolvedor informa o que deseja e como espera que seja feito, fornecendo o máximo de detalhes disponível. A skill deve:

1. Capturar a solicitação original sem distorção.
2. Identificar o projeto, repositório, workcell e contexto aplicáveis.
3. Ler as instruções, especificações, arquitetura, decisões e estado atual relevantes.
4. Identificar lacunas, ambiguidades, contradições, riscos e dependências.
5. Fazer perguntas objetivas ao desenvolvedor quando a informação for realmente necessária.
6. Consolidar as respostas e confirmar o entendimento.
7. Iniciar a sprint somente quando houver certeza operacional suficiente sobre o que precisa ser entregue.

A skill não deve iniciar a implementação enquanto houver ambiguidade material sobre o objetivo, o comportamento esperado, o escopo ou uma restrição que possa alterar significativamente a solução.

### 3.3 Critério de prontidão para iniciar

“100% de certeza” deve ser tratado como um requisito operacional de entendimento, não como uma promessa de conhecimento absoluto sobre todos os detalhes de implementação.

Antes do início, o agente precisa conseguir responder afirmativamente:

- Qual problema ou necessidade será resolvido?
- Quem ou o que será afetado?
- Qual é o comportamento esperado?
- O que está incluído e excluído do escopo?
- Quais restrições e contratos devem ser respeitados?
- Como será comprovada a conclusão?
- Quais riscos ou dependências podem bloquear a execução?
- O que pode ser decidido autonomamente sem consultar o desenvolvedor?

Se alguma resposta essencial estiver indefinida e não puder ser inferida com segurança do contexto existente, perguntar antes de iniciar.

Não fazer perguntas apenas por preferência pessoal, curiosidade ou busca de confirmação desnecessária. Se houver uma alternativa tecnicamente adequada e compatível com os objetivos, o agente deve escolhê-la e registrar a decisão.

---

## 4. Regra de autonomia: questionar antes; resolver durante

Esta regra deve ser explícita nas instruções da skill `pentapro`, do orquestrador e dos agentes executores.

### 4.1 Antes do início da sprint

O agente deve ser rigoroso na descoberta. Deve fazer todas as perguntas necessárias para compreender o trabalho antes de iniciar a execução.

Deve agrupar perguntas relacionadas para reduzir interações, mas não transformar a descoberta em um formulário excessivo. Perguntar apenas o que for necessário para remover ambiguidades materiais.

### 4.2 Depois do início da sprint

Depois que a sprint for iniciada, a regra padrão é **prosseguir autonomamente até a conclusão**.

O agente deve:

- Resolver detalhes de implementação por análise do código, documentação, testes, padrões existentes e ferramentas disponíveis.
- Escolher a alternativa mais consistente com os cinco pilares, a arquitetura e as políticas do projeto.
- Fazer pequenas escolhas técnicas sem solicitar aprovação.
- Registrar decisões não triviais, alternativas consideradas e justificativas.
- Atualizar a especificação ou o plano apenas quando uma descoberta técnica exigir ajuste coerente, preservando o objetivo aprovado.
- Corrigir falhas encontradas em testes e revisões.
- Replanejar tarefas internas quando necessário, sem transformar isso em nova solicitação ao desenvolvedor.
- Continuar em novas sessões quando o limite de contexto, tempo ou execução exigir.

### 4.3 Quando pode interromper para perguntar

A interrupção para consultar o desenvolvedor deve ser excepcional. Exemplos:

- Requisito aprovado contém contradição insolúvel que muda o comportamento do produto.
- A execução exige uma decisão de negócio, legal, financeira ou de política que não pode ser inferida.
- Há risco significativo de perda irreversível de dados ou impacto em produção sem autorização previamente concedida.
- Credenciais, permissões ou acesso indispensáveis não estão disponíveis.
- A solução exige uma mudança de escopo material ou quebra de contrato que não esteja autorizada.
- Há risco de segurança grave cuja mitigação exige uma decisão do responsável humano.

Não interromper por:

- Escolha entre bibliotecas equivalentes dentro da política técnica.
- Detalhes de nomes, organização interna ou refatoração compatível.
- Erros de compilação, testes ou lint que o agente consiga corrigir.
- Falta de conhecimento que possa ser resolvida consultando o código, documentação ou ferramentas autorizadas.
- Decisões de baixo risco que possam ser registradas e revertidas.

Quando a interrupção for indispensável, apresentar: bloqueio concreto, evidência, alternativas consideradas, recomendação e decisão estritamente necessária. Não transferir ao desenvolvedor a investigação que o agente pode fazer.

---

## 5. Ciclo completo de uma sprint da fábrica

Após a skill `pentapro` concluir a descoberta e iniciar a sprint, o orquestrador ativa os agentes e workflows já definidos no PentaPRO, acrescentando ou ajustando papéis somente quando necessário.

O ciclo recomendado é:

1. **Descoberta e especificação:** consolidar a intenção, requisitos, regras, exceções, restrições e critérios.
2. **Preparação e análise técnica:** examinar o projeto, identificar módulos afetados, dependências, contratos, riscos e comandos de validação.
3. **Planejamento:** decompor o trabalho em funcionalidades, fatias de entrega e tarefas técnicas ordenadas.
4. **Preparação da prova:** definir como cada requisito será verificado e quais testes demonstrarão o comportamento.
5. **Execução:** implementar testes antes do código quando aplicável; desenvolver, integrar e refatorar.
6. **Verificação contínua:** executar testes, análise estática, segurança, compilação e verificações arquiteturais.
7. **Revisões independentes:** avaliar comportamento, qualidade, arquitetura, segurança, aderência à especificação e regressões.
8. **Correção e repetição:** corrigir todos os achados válidos e repetir as verificações pertinentes.
9. **Validação de conclusão:** confirmar que todos os requisitos e critérios aplicáveis possuem evidências.
10. **Entrega humana:** apresentar o resultado pronto para testes e aceitação pelo desenvolvedor.

A decomposição em tarefas pequenas é uma estratégia interna da sprint. Não significa exigir que o desenvolvedor envie um prompt por funcionalidade, nem significa encerrar a sprint após uma única tarefa ou sessão.

### 5.1 Uma solicitação, várias tarefas e sessões internas

A fábrica deve preservar a unidade da solicitação original. O trabalho pode ser dividido em muitas tarefas e executado por diferentes agentes, sessões ou modelos, mas todos operam sobre o mesmo plano e estado persistente.

Exemplo:

- Solicitação: implementar um fluxo completo de cadastro e edição de perfil.
- Sprint: uma única sprint iniciada pela skill `pentapro`.
- Tarefas internas: modelo de domínio, migração, API, validação, interface, testes de integração, E2E, revisão e documentação.
- Sessões: quantas forem necessárias para concluir o trabalho.
- Resultado: uma entrega integrada, validada e pronta para o desenvolvedor testar.

Não transformar cada tarefa interna em uma nova sprint independente solicitada pelo usuário.

---

## 6. Especificação rastreável e critérios de aceitação executáveis

Os artigos consultados reforçam que uma especificação em Markdown, por si só, não garante que o código implementado corresponda a ela. A PentaPRO deve ligar requisitos a verificações executáveis.

### 6.1 Rastreabilidade ponta a ponta

Para cada requisito relevante, manter uma relação rastreável entre:

`Requisito → Critério de aceitação → Cenário de teste → Tarefa → Código/alteração → Resultado → Evidência`

A estrutura exata deve respeitar as cinco dimensões. Em termos de responsabilidade:

- PRODUCT define o requisito e o comportamento.
- PROJECT define a solução, contratos e tarefas.
- PROOF define os testes e evidências.
- PROCESS registra a execução e a revisão.
- PRODUCTION registra o que for necessário para implantação, operação e recuperação.

### 6.2 Formato dos critérios

Preferir critérios observáveis, inequívocos e testáveis. Quando adequado, usar Given/When/Then:

```gherkin
Feature: Cadastro de perfil profissional

Scenario: Criar perfil com dados válidos
  Given que o usuário autenticado ainda não possui perfil
  When informa os campos obrigatórios válidos e confirma o cadastro
  Then o sistema cria o perfil
  And apresenta a confirmação
  And permite consultar os dados persistidos
```

Cada critério deve indicar a camada de teste mais apropriada:

- Unitário: regra ou função isolada.
- Integração: fronteira real entre componentes, serviços, API e banco.
- E2E: jornada completa observável pelo usuário.
- Não funcional: desempenho, segurança, resiliência, acessibilidade, compatibilidade ou operação, quando relevantes ao risco.

Não exigir E2E para cada detalhe interno. Usar a camada que realmente comprova o comportamento.

### 6.3 Test-first e TDD

Quando aplicável, adotar o ciclo:

1. Escrever o teste a partir do critério de aceitação.
2. Executar o teste e confirmar que falha pelo motivo esperado.
3. Implementar a menor alteração necessária para satisfazê-lo.
4. Executar novamente e confirmar que passa.
5. Refatorar mantendo os testes verdes.
6. Executar a suíte de regressão pertinente.

O agente não pode alterar, enfraquecer, remover ou contornar um teste apenas para obter aprovação. Se o teste estiver incorreto ou o requisito tiver mudado, registrar a justificativa e corrigir a fonte apropriada sob as regras de alteração de escopo.

### 6.4 Independência da prova

Sempre que o risco justificar, o agente que implementa não deve ser o único responsável por definir e aprovar a prova da própria implementação.

Usar um agente de teste/revisão independente, um segundo modelo ou verificações determinísticas. O revisor deve comparar o teste diretamente com o requisito, não apenas aceitar que o teste passa.

A revisão humana dos critérios de aceitação deve ocorrer na fase de descoberta/especificação quando o requisito for ambíguo, crítico ou de alto impacto. Isso não cria uma aprovação humana por tarefa durante a execução.

### 6.5 Regressão e aprendizado

Quando um defeito real for encontrado durante testes humanos, homologação ou produção:

- Identificar qual requisito, cenário ou pressuposto deixou de cobrir o caso.
- Adicionar um teste de regressão apropriado.
- Atualizar a especificação/critério correspondente se necessário.
- Preservar o histórico do defeito e da correção.
- Não apenas corrigir o código sem impedir a recorrência.

---

## 7. Planejamento técnico antes do código

Antes de iniciar alterações de produção, o agente de preparação deve analisar o repositório e gerar um plano técnico suficientemente detalhado para permitir execução confiável.

O nível de detalhe deve ser proporcional à complexidade. Não produzir documentação extensa para uma mudança trivial.

O planejamento deve considerar:

- Estado atual do repositório, estrutura, módulos e padrões existentes.
- Fronteiras de domínio e dependências entre módulos.
- Interfaces públicas, APIs, eventos e contratos.
- Modelos de dados e migrações.
- Compatibilidade com versões e plataformas suportadas.
- Segurança, privacidade e tratamento de dados.
- Tratamento de erros, retries, timeout e concorrência.
- Observabilidade, logs e métricas necessárias.
- Estratégia de testes por critério.
- Configuração, instalação, migração, rollback e operação, quando aplicáveis.
- Impacto em documentação, agentes, skills e automações.

O plano deve listar tarefas discretas, ordenadas, com dependências e definição de conclusão. O objetivo é revelar omissões e pressupostos antes de o código se espalhar.

### 7.1 Decisões técnicas

Para decisões não triviais, registrar em PROJECT:

- Identificador.
- Contexto e problema.
- Restrições relevantes.
- Alternativas consideradas.
- Escolha adotada.
- Justificativa.
- Consequências e riscos.
- Requisitos ou componentes afetados.

Não criar um registro formal para cada detalhe trivial. Registrar decisões que afetem contratos, arquitetura, segurança, dados, dependências, compatibilidade ou manutenção futura.

O agente deve poder tomar decisões durante a sprint sem pedir autorização para cada uma. O registro existe para transparência, continuidade e revisão posterior.

---

## 8. Agentes, papéis e coordenação

A PentaPRO deve reutilizar os agentes já existentes. O trabalho de melhoria deve primeiro auditar o catálogo atual e mapear responsabilidades, evitando duplicar agentes com nomes diferentes.

Papéis funcionais recomendados no ciclo:

| Papel | Responsabilidade |
|---|---|
| Orquestrador da sprint | Controla o ciclo completo, estado, dependências e conclusão |
| Descoberta/especificação | Consolida requisitos, resolve ambiguidades antes do início |
| Preparação/arquitetura | Analisa o projeto e prepara o plano técnico |
| Planejamento | Decompõe o escopo em tarefas executáveis e ordenadas |
| Executor | Implementa tarefas e testes |
| Testes/QA | Cria e executa provas independentes dos critérios |
| Revisor de código | Examina correção, legibilidade, regressões e padrões |
| Revisor de arquitetura | Verifica contratos, fronteiras e aderência arquitetural |
| Revisor de segurança | Avalia riscos, entradas, autorização, segredos e dependências |
| Validação/entrega | Consolida evidências e prepara o pacote de entrega |

### 8.1 Paralelismo

Delegar tarefas em paralelo apenas quando forem suficientemente independentes.

Antes de paralelizar, identificar:

- Arquivos e módulos compartilhados.
- Dependências entre tarefas.
- Contratos que precisam ser acordados.
- Risco de conflitos de edição.
- Estratégia de integração.

Não paralelizar por padrão. Paralelismo mal planejado pode gerar conflitos, duplicação e mais trabalho de integração.

O orquestrador é responsável por integrar o resultado e executar novamente as verificações no conjunto integrado.

### 8.2 Revisões por etapa e ao final

Para trabalhos complexos, estabelecer gates internos por fase ou marco de integração. Ao final de cada fase relevante, revisores independentes podem verificar:

- Correção em relação à especificação.
- Design e contratos públicos.
- Comportamento e testes.
- Segurança e qualidade.
- Ausência de regressões.

Os gates são internos à sprint e não devem exigir interação humana para cada etapa, exceto nos casos críticos definidos na seção 4.

---

## 9. Estado persistente, sessões duráveis e retomada

A execução não pode depender da memória de uma conversa ou de uma única janela de contexto.

O estado deve ser recuperável a partir dos artefatos em `/pentapro`, do repositório, do histórico Git e dos registros de execução.

### 9.1 Estado mínimo a preservar

- Identificador e solicitação original.
- Especificação vigente e versão aprovada.
- Critérios de aceitação.
- Plano e dependências.
- Tarefas concluídas, em andamento, bloqueadas e pendentes.
- Agente/sessão responsável por cada atividade, quando relevante.
- Decisões técnicas e desvios justificados em relação ao plano.
- Arquivos e módulos afetados.
- Testes executados e resultados reais.
- Revisões, achados e correções.
- Próxima ação recomendada.
- Riscos e bloqueios reais.
- Estado de conclusão da sprint.

### 9.2 Protocolo de retomada

Toda nova sessão interna deve:

1. Identificar a sprint ativa.
2. Ler as instruções e skills aplicáveis.
3. Ler os artefatos relevantes das cinco dimensões.
4. Consultar o estado atual do repositório e os commits recentes.
5. Verificar alterações não commitadas e possíveis conflitos.
6. Verificar ambiente e ferramentas necessárias.
7. Executar testes de sanidade apropriados.
8. Confirmar o último estado comprovado.
9. Retomar da próxima tarefa válida, sem repetir trabalho concluído.
10. Atualizar o estado persistente antes de encerrar.

A nova sessão não deve confiar cegamente no resumo da sessão anterior: deve confrontá-lo com o repositório e os resultados verificáveis.

### 9.3 Encerramento de sessão interna

Quando uma sessão terminar por limite de contexto, tempo ou recurso, ela deve deixar:

- Repositório em estado consistente.
- Alterações salvas e rastreáveis.
- Testes pertinentes executados ou explicitamente pendentes.
- Estado da sprint atualizado.
- Decisões e pendências registradas.
- Instruções objetivas para retomada.

Uma sessão interna encerrada não significa que a sprint terminou.

---

## 10. Verificação independente e qualidade baseada em evidências

A PentaPRO deve distinguir quatro coisas:

1. O agente afirma que implementou.
2. O código existe.
3. Os testes foram executados e passaram.
4. A evidência demonstra que o requisito foi satisfeito.

Somente as duas últimas, combinadas com a rastreabilidade e as revisões necessárias, podem sustentar a declaração de conclusão.

### 10.1 Fontes de verdade

Relatórios devem ser construídos a partir de resultados reais de ferramentas, não de inferências do modelo.

Sempre que possível, obter evidências diretamente de:

- Compiladores e comandos de build.
- Test runners.
- Linters e formatters.
- Analisadores estáticos.
- Scanners de dependências e vulnerabilidades.
- Ferramentas de SAST/DAST aplicáveis.
- CI/CD.
- Testes de navegador e dispositivos.
- Logs e métricas de execução.
- Resultados de migrações e verificações operacionais.

Se uma ferramenta não foi executada, o relatório deve dizer isso explicitamente. Nunca declarar um teste como aprovado com base apenas na leitura do código.

### 10.2 Verificação comportamental

Revisões devem testar comportamento, não apenas ler diffs.

Quando houver suspeita de regressão, comparar o comportamento da versão base e da versão alterada com o mesmo cenário, dados e condições. Isso ajuda a confirmar se a mudança introduziu o problema.

Para interfaces, preferir testes em aplicação real. Ferramentas como Playwright Codegen podem registrar interações reais para criar uma base de testes, mas o agente deve revisar seletores, asserções e robustez do teste gerado.

### 10.3 Critérios de conclusão

A sprint não pode ser entregue como concluída se:

- Há requisito obrigatório sem implementação.
- Há critério de aceitação obrigatório sem prova.
- Teste relevante está falhando.
- Revisão encontrou defeito válido não corrigido.
- Há regressão conhecida não resolvida.
- Há alteração de escopo não autorizada.
- A documentação operacional necessária está ausente.
- O relatório afirma verificações que não foram executadas.

Exceções só podem ser classificadas como limitações conhecidas e explicitadas na entrega quando não contradisserem requisitos obrigatórios nem políticas de segurança. Não mascarar falhas como limitações.

---

## 11. Revisão adversarial e proteção contra testes frágeis

Incorporar uma revisão que tente encontrar maneiras pelas quais a implementação pode estar errada, e não apenas confirmar o caminho feliz.

O agente adversarial deve examinar:

- Casos-limite e valores de fronteira.
- Dados vazios, inválidos, grandes ou malformados.
- Retries, timeouts, cancelamento e operações parcialmente concluídas.
- Concorrência e duplicidade.
- Falhas de rede e indisponibilidade de dependências.
- Autenticação, autorização e isolamento entre usuários/organizações.
- Exposição de dados sensíveis.
- Compatibilidade e migração.
- Possibilidade de um teste passar mesmo sem exercitar o comportamento que deveria proteger.
- Alterações que removam, ignorem ou enfraqueçam testes.

Para alterações críticas, considerar um segundo agente/modelo para criar cenários de teste a partir da especificação, independentemente do agente executor.

O agente executor não deve poder declarar inválida uma falha de teste sem demonstrar, com evidência, que o teste contradiz o requisito ou está tecnicamente incorreto.

---

## 12. Segurança operacional e isolamento dos agentes

A fábrica executará código, scripts de build, testes e dependências que podem ser não confiáveis. A arquitetura operacional deve reduzir o impacto de uma falha ou comportamento indevido do agente.

### 12.1 Separação de credenciais e ambiente de execução

Sempre que a infraestrutura permitir:

- Separar o runtime/orquestrador do ambiente que executa comandos.
- Não disponibilizar tokens administrativos ou segredos do orquestrador dentro do sandbox.
- Executar comandos e código gerado em sandbox isolado.
- Usar credenciais de curta duração e privilégio mínimo.
- Restringir acesso a repositórios, branches, ambientes e serviços.
- Evitar que o sandbox tenha acesso a credenciais de produção.
- Registrar ações relevantes e resultados.
- Definir limites de CPU, memória, disco, duração e rede conforme o trabalho.
- Preservar artefatos e estado necessários à retomada sem expor segredos.

### 12.2 Proteção do repositório

- Proteger branches principais.
- Preferir branches de trabalho e commits rastreáveis.
- Impedir que agentes removam ou desativem gates de qualidade.
- Exigir verificações antes de integrar alterações.
- Aplicar permissões específicas por agente e função.
- Tratar alterações em CI, dependências, políticas, skills e instruções como mudanças de risco elevado.

A política de integração pode ser automatizada para mudanças comprovadamente de baixo risco, mas a autonomia deve crescer gradualmente e com base em resultados observados. A aprovação humana final da entrega da sprint permanece conforme a política do desenvolvedor.

---

## 13. Classificação de risco e autonomia proporcional

A autonomia não deve ser controlada por perguntas frequentes ao desenvolvedor. Deve ser controlada por políticas, verificações e classificação de risco.

Criar uma classificação interna para mudanças, considerando pelo menos:

- Tipo de arquivo ou componente alterado.
- Tamanho e alcance do diff.
- Alteração de dependências.
- Alteração de CI/CD ou infraestrutura.
- Alteração de autenticação, autorização, criptografia ou dados.
- Alteração de migrations e operações destrutivas.
- Alteração de instruções, skills ou agentes.
- Remoção, enfraquecimento ou bypass de testes.
- Impacto em contratos públicos ou compatibilidade.
- Destino da alteração: ambiente local, homologação ou produção.

### 13.1 Regras

- Mudanças rotineiras e de baixo risco: o agente pode decidir, executar e validar autonomamente.
- Mudanças de risco moderado: exigir verificações adicionais e revisão independente dentro da sprint.
- Mudanças de alto risco: aplicar controles técnicos e, quando a decisão for humana ou irreversível, solicitar autorização específica.
- Alterações críticas em produção, perda irreversível de dados ou exposição de segredos: nunca presumir autorização.

A classificação deve combinar regras determinísticas com avaliação do modelo quando necessário. A decisão e seus motivos devem ser registrados.

Não usar a classificação de risco como desculpa para interromper tarefas comuns. Seu objetivo é direcionar verificações e controles.

---

## 14. Políticas técnicas, versões, dependências e arquitetura

As instruções e skills do projeto devem incorporar as políticas que não podem depender da memória do modelo.

Verificar e manter:

- Versões de linguagens, runtimes, frameworks e toolchains.
- Compatibilidade entre versões.
- Ciclo de suporte e manutenção das dependências.
- Política para adicionar, atualizar ou remover dependências.
- Convenções de arquitetura e organização.
- Padrões de erros, logs e observabilidade.
- Segurança e privacidade.
- Estratégia de testes.
- Compatibilidade entre plataformas.
- Regras de documentação e contratos.

Antes de introduzir uma dependência, o agente deve verificar manutenção, suporte, compatibilidade, licença, vulnerabilidades e adequação ao projeto. Não adicionar dependências sem necessidade.

Não criar abstrações novas sem justificativa técnica. A arquitetura deve evoluir com o produto, sem burocracia e sem comprometer a velocidade de entrega.

---

## 15. Entrega ao desenvolvedor e ciclo de correção

A sprint termina quando a fábrica conclui o escopo, executa as verificações e prepara uma entrega pronta para avaliação humana.

O desenvolvedor fará a verificação final do resultado. Essa avaliação humana não precisa ser reproduzida pelo agente como uma aprovação fictícia.

### 15.1 Conteúdo da entrega

O relatório deve apresentar, de forma objetiva:

- Solicitação original e escopo atendido.
- Resumo do que foi implementado.
- Principais decisões técnicas.
- Módulos, aplicações e arquivos relevantes afetados.
- Critérios de aceitação e status de cada um.
- Testes executados, comandos, resultados e evidências.
- Revisões realizadas e achados corrigidos.
- Verificações não executadas e respectivos motivos.
- Limitações conhecidas.
- Migrações, configuração ou passos necessários para testar.
- Riscos ou decisões que realmente dependem do desenvolvedor.

Não declarar “pronto” se houver critérios obrigatórios pendentes.

### 15.2 Correções solicitadas pelo humano

Se, durante a avaliação final, o desenvolvedor identificar correções:

1. O desenvolvedor descreve o que precisa mudar.
2. A skill `pentapro` recebe a nova solicitação.
3. O agente consulta o contexto e o resultado da sprint anterior.
4. Faz perguntas apenas se houver ambiguidade material.
5. Registra a nova solicitação e inicia uma nova sprint.
6. Executa o novo ciclo completo, incluindo testes de regressão e revisões pertinentes.
7. Entrega novamente para avaliação humana.

Não reabrir silenciosamente uma sprint encerrada. Preservar o histórico e relacionar a nova sprint à anterior.

---

## 16. Aprimoramento contínuo da fábrica

A fábrica deve aprender com os resultados de suas próprias execuções, sem modificar suas próprias regras de forma não autorizada.

### 16.1 Métricas úteis

Coletar dados que ajudem a identificar gargalos e melhorar o processo:

- Taxa de conclusão de sprints.
- Percentual de critérios aprovados na primeira execução.
- Quantidade e severidade de achados nas revisões.
- Quantidade de regressões.
- Retrabalho por sprint.
- Tempo por fase.
- Falhas de testes e causas recorrentes.
- Intervenções humanas necessárias.
- Decisões revertidas.
- Consumo de tokens/modelos e custo por sprint, quando disponível.
- Frequência de retomadas e falhas de sessão.
- Percentual de tarefas executadas em paralelo sem conflito.

As métricas devem servir para melhorar o sistema, não para incentivar o agente a reduzir testes, ocultar falhas ou otimizar apenas velocidade.

### 16.2 Revisão periódica

Um workflow periódico pode analisar execuções recentes, falhas de CI, revisões, correções humanas e tarefas paradas, identificando padrões e oportunidades de melhoria.

Exemplos:

- Uma regra de segurança esquecida repetidamente.
- Um teste E2E instável.
- Uma instrução ambígua em uma skill.
- Uma etapa de setup redundante.
- Um tipo de decisão que gera perguntas desnecessárias.
- Um padrão de regressão que precisa de um teste permanente.

### 16.3 Autoaperfeiçoamento com autorização

Agentes podem propor melhorias para prompts, skills, agentes, scripts, políticas e workflows. Devem:

1. Apresentar o problema observado e evidências.
2. Propor alteração específica.
3. Criar testes/evals para medir o comportamento antes e depois.
4. Executar experimentos controlados quando possível.
5. Preparar diff ou pull request.
6. Aguardar autorização humana para alterar instruções, políticas, skills ou agentes que governam seu próprio comportamento.

É proibido que um agente altere silenciosamente suas próprias regras, remova controles ou amplie suas permissões.

---

## 17. Integração com os cinco pilares PentaPRO

As melhorias deste documento devem fortalecer os cinco pilares existentes, não substituí-los.

### PRODUCT

- Captura da intenção original.
- Usuários, valor, jornadas e regras.
- Escopo, não objetivos e permissões.
- Requisitos funcionais e não funcionais.
- Critérios de aceitação observáveis.
- Controle de alterações de escopo.

### PROJECT

- Leitura e compreensão do repositório.
- Arquitetura e fronteiras.
- Interfaces, dados e contratos.
- Dependências e restrições.
- Plano detalhado e tarefas.
- Decisões técnicas registradas.
- Estratégia de integração e compatibilidade.

### PRODUCTION

- Instalação e configuração.
- Migrações e compatibilidade de dados.
- Ambientes e implantação.
- Observabilidade e operação.
- Recuperação, rollback e suporte.
- Segurança operacional e readiness de release.

### PROOF

- Critérios executáveis.
- Testes antes da implementação quando aplicável.
- Testes unitários, integração e E2E.
- Cenários positivos, negativos e de borda.
- Revisão adversarial.
- Regressão.
- Evidências reais de execução.
- Matriz requisito–teste–resultado.

### PROCESS

- Skill `pentapro` como entrada da sprint.
- `setup-pentapro` como inicialização separada.
- Descoberta e questionamentos prévios.
- Autonomia após o início.
- Orquestração e agentes especializados.
- Sessões persistentes e retomada.
- Estado e progresso.
- Gates internos e revisões.
- Classificação de risco.
- Encerramento e entrega humana.
- Nova sprint para correções solicitadas.
- Métricas e melhoria contínua.

---

## 18. Plano de implementação das melhorias no próprio PentaPRO

O agente encarregado de modificar o PentaPRO deve trabalhar de maneira incremental, mas tratar esta solicitação como um trabalho integrado. Não deve parar depois de apenas produzir um relatório de recomendações.

### Fase A — Auditoria do estado atual

1. Inspecionar a estrutura completa de `/pentapro`.
2. Ler os cinco pilares e suas regras.
3. Ler a skill `setup-pentapro` e a skill `pentapro`.
4. Inventariar agentes, skills, scripts, templates, workflows e artefatos já existentes.
5. Mapear o processo atual de uma solicitação até a entrega.
6. Identificar redundâncias, lacunas e conflitos com as diretrizes deste documento.
7. Criar uma matriz de rastreabilidade entre recomendações e arquivos atuais.

**Saída:** diagnóstico e plano de alterações, sem criar uma estrutura paralela.

### Fase B — Atualização da skill de entrada e do ciclo

1. Atualizar `pentapro` para conduzir descoberta, questionamentos e prontidão.
2. Explicitar que a sprint começa somente após entendimento suficiente.
3. Formalizar a regra de autonomia depois do início.
4. Integrar o orquestrador com os agentes existentes.
5. Preservar `setup-pentapro` como etapa inicial separada.
6. Definir a conclusão da sprint e a entrega ao humano.
7. Definir como uma correção humana inicia nova sprint.

### Fase C — Especificação, planejamento e estado persistente

1. Mapear artefatos existentes nas cinco dimensões.
2. Adicionar ou aprimorar rastreabilidade de requisitos e critérios.
3. Adicionar critérios executáveis e ligação com testes.
4. Formalizar plano de tarefas e dependências.
5. Formalizar estado persistente, progresso e retomada.
6. Registrar decisões técnicas relevantes.
7. Garantir que nenhum artefato introduza uma sexta dimensão.

### Fase D — Testes, revisão e evidências

1. Integrar o fluxo test-first/TDD quando aplicável.
2. Definir a camada de teste para cada critério.
3. Adicionar revisão independente/adversarial.
4. Exigir evidências reais de build, testes, lint e scans.
5. Impedir que o agente enfraqueça testes para obter aprovação.
6. Formalizar os critérios de conclusão.
7. Garantir testes de regressão para defeitos corrigidos.

### Fase E — Segurança, risco e autonomia

1. Auditar permissões e ferramentas dos agentes.
2. Definir isolamento de execução e proteção de credenciais.
3. Criar classificação de risco para alterações.
4. Definir quais operações exigem autorização humana.
5. Garantir que decisões rotineiras não interrompam a sprint.
6. Proteger instruções, skills, políticas e gates de qualidade contra autoalteração não autorizada.

### Fase F — Validação integrada

1. Executar testes de todas as skills, scripts e workflows alterados.
2. Simular uma solicitação simples, uma solicitação complexa e uma solicitação com ambiguidade crítica.
3. Simular retomada após interrupção de sessão.
4. Simular falha de teste, revisão adversarial e correção automática.
5. Simular entrega e pedido humano de correção, confirmando a criação de nova sprint.
6. Verificar compatibilidade com a estrutura de cinco dimensões.
7. Atualizar documentação e exemplos.
8. Entregar relatório com arquivos alterados, testes executados, evidências e limitações.

### Regras para o agente que executará a melhoria

- Não reescrever todo o PentaPRO sem necessidade.
- Não remover funcionalidades, skills ou agentes existentes sem análise de impacto e justificativa.
- Não presumir que os nomes e caminhos exemplificados neste documento já existem.
- Não criar artefatos duplicados.
- Não criar a sexta dimensão.
- Não modificar o comportamento de `setup-pentapro` para incorporá-lo à sprint.
- Não transformar cada tarefa interna em uma solicitação ou sprint humana separada.
- Não introduzir aprovações humanas rotineiras depois que a sprint começou.
- Não alterar automaticamente as próprias instruções ou políticas.
- Preservar compatibilidade e atualizar referências cruzadas.
- Executar validações reais e relatar resultados com evidências.

---

## 19. Critérios de aceitação para esta evolução do PentaPRO

A melhoria será considerada concluída quando:

- [ ] A skill `setup-pentapro` continuar separada do ciclo de sprint.
- [ ] A skill `pentapro` for o ponto de entrada de cada solicitação.
- [ ] O agente fizer perguntas antes de iniciar quando houver ambiguidades materiais.
- [ ] O agente não fizer perguntas desnecessárias quando puder decidir com segurança.
- [ ] Após iniciar a sprint, a fábrica trabalhar autonomamente até a entrega, salvo impedimento crítico.
- [ ] Uma solicitação completa puder gerar várias tarefas, agentes e sessões internas sem exigir novos prompts do desenvolvedor.
- [ ] Os artefatos permanecerem organizados nas cinco dimensões de `/pentapro`.
- [ ] Requisitos e critérios de aceitação tiverem rastreabilidade para testes e evidências.
- [ ] Testes forem escritos antes da implementação quando aplicável.
- [ ] O agente demonstrar que os testes falham pelo motivo esperado antes de implementar, quando o fluxo TDD for aplicável.
- [ ] Testes não puderem ser enfraquecidos ou removidos apenas para obter aprovação.
- [ ] Houver revisão independente proporcional à complexidade e ao risco.
- [ ] Sessões novas conseguirem retomar o trabalho a partir do estado persistente e do repositório.
- [ ] Resultados de ferramentas forem usados como fonte de verdade nos relatórios.
- [ ] A sprint não for declarada concluída com critérios obrigatórios pendentes.
- [ ] A entrega final apresentar resumo, critérios, testes, evidências, limitações e instruções de avaliação.
- [ ] Um pedido de correção humana iniciar nova sprint pela skill `pentapro`.
- [ ] Alterações em skills, agentes e políticas exigirem autorização humana.
- [ ] A validação integrada demonstrar o ciclo completo, da solicitação à entrega.

---

## 20. Referências e ideias incorporadas

Este plano foi elaborado a partir das diretrizes já estabelecidas para o PentaPRO e das ideias dos quatro artigos abaixo. As referências servem como inspiração técnica; não devem ser copiadas literalmente quando entrarem em conflito com a arquitetura, os cinco pilares ou o fluxo operacional definido pelo proprietário do PentaPRO.

### 20.1 Anthropic — Effective harnesses for long-running agents

https://www.anthropic.com/research/effective-harnesses-for-long-running-agents

Ideias incorporadas:

- Separar preparação inicial do ambiente e execução contínua.
- Lista explícita e verificável de funcionalidades.
- Trabalho incremental em tarefas internas pequenas.
- Estado persistente entre sessões.
- Verificação do ambiente antes de retomar.
- Encerramento de sessão em estado consistente.
- Testes de ponta a ponta e validação comportamental.

Adaptação essencial: a separação de inicialização não substitui `setup-pentapro`; essa skill já cumpre a função de setup. A sprint da fábrica começa pela skill `pentapro` e só termina após a entrega completa.

### 20.2 HackerNoon — AI Coding Tip 044: Turn Each Requirement Into an Executable Acceptance Test

https://hackernoon.com/ai-coding-tip-044-turn-each-requirement-into-an-executable-acceptance-test

Ideias incorporadas:

- Transformar requisitos relevantes em testes de aceitação executáveis.
- Escrever e executar o teste antes do código, verificando a falha esperada.
- Usar nomes de testes que expressem o comportamento requerido.
- Impedir que o agente altere o teste apenas para fazê-lo passar.
- Manter especificação e testes sincronizados quando o requisito mudar.
- Adicionar regressão quando produção revelar um cenário não previsto.
- Usar um agente adversarial ou segundo modelo para desafiar a qualidade dos testes.

Limitação reconhecida: testes só cobrem aquilo que foi pensado; requisitos subjetivos, como aparência e sensação de uso, ainda podem exigir avaliação humana.

### 20.3 Loiane Groner — Vibe Coding, But Production-Ready: A Specs-Driven Feedback Loop for AI-Assisted Development

https://loiane.com/2026/03/vibe-coding-with-specs-driven-feedback-loops/

Ideias incorporadas:

- Guardrails persistentes em instruções e skills versionadas no repositório.
- Verificação do código existente antes de propor mudanças.
- Especificação de alto e baixo nível conforme a complexidade.
- Cenários positivos, negativos, limites, retries, timeout e concorrência.
- Plano técnico detalhado antes da implementação.
- Test-first/TDD em camadas unitária, integração e E2E.
- Verificação de versões, dependências, segurança e arquitetura.
- Uso de resultados reais de CI, scanners e ferramentas via integrações/MCP.
- Relatório de entrega baseado em evidências.
- Uso de automação de navegador e Codegen como auxílio para testes E2E.

Adaptação essencial: os gates de design e as revisões são internos à sprint. Não devem criar aprovações humanas rotineiras depois do início do trabalho.

### 20.4 Strands Agents — Strands Factory: how we build software with autonomous agents

https://strandsagents.com/blog/introducing-strands-factory/

Ideias incorporadas:

- Sessões duráveis e retomada de trabalhos longos.
- Sandbox separado do runtime que guarda credenciais e estado do agente.
- Permissões mínimas e isolamento de credenciais.
- Agentes especializados para implementação, revisão e verificação.
- Revisões independentes por fase.
- Decisões técnicas registradas com contexto, alternativas e escolha.
- Execução por fases com gates de qualidade.
- Classificação de risco para determinar o nível de controle.
- Avaliação periódica da própria fábrica com base em falhas, revisões e intervenções humanas.
- Agentes podem propor melhorias para suas próprias skills e prompts, mas as alterações devem passar por testes e aprovação humana.

Observação importante do artigo: a equipe relata que a baixa ambiguidade sobre o que significa “correto” foi decisiva para o sucesso do desenvolvimento autônomo. A PentaPRO deve, portanto, investir na descoberta e na definição de critérios antes de iniciar a sprint.

---

## 21. Diretriz final

A PentaPRO não deve ser apenas um conjunto de agentes que recebe tarefas de programação. Deve ser um processo integrado que recebe uma intenção humana, transforma essa intenção em uma especificação verificável, executa autonomamente o trabalho necessário e entrega um resultado acompanhado de evidências.

**O desenvolvedor define o que precisa ser feito e responde às dúvidas realmente necessárias. A fábrica assume a responsabilidade operacional de descobrir, especificar, planejar, executar, testar, revisar, corrigir e preparar a entrega.**

A autonomia deve ser alta depois do início da sprint. O controle deve vir principalmente de especificações claras, testes executáveis, políticas, isolamento, revisões independentes e evidências — não de interrupções constantes para pedir autorização.

A avaliação humana final permanece como o momento em que o desenvolvedor testa o resultado e decide se precisa solicitar uma nova sprint de correção.
