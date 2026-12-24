---
description: "Template de lista de tarefas para implementação da feature (pt-BR)"
---

# Tarefas: [NOME DA FEATURE]

**Entrada**: documentos de design em `/specs/[###-feature]/`

**Pré-requisitos**: plan.md (obrigatório), spec.md (obrigatório para as histórias), research.md, data-model.md, contracts/

**Testes**: a constituição do AI Notch exige teste para cada critério de aceitação; inclua as tarefas de teste.

**Organização**: tarefas agrupadas por história de usuário, para implementar e testar cada uma de forma independente.

## Formato: `[ID] [P?] [História] Descrição`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependências pendentes)
- **[História]**: código da história (US1, US2, US3...)
- Inclua caminhos exatos de arquivo nas descrições

## Convenções de Caminho

[Caminhos conforme a estrutura definida no plan.md]

---

## Fase 1: Preparação (infraestrutura compartilhada)

**Objetivo**: inicialização do projeto e estrutura básica

- [ ] T001 [Tarefa com caminho de arquivo]

---

## Fase 2: Fundação (pré-requisitos bloqueantes)

**Objetivo**: infraestrutura que PRECISA estar pronta antes de qualquer história

**⚠️ CRÍTICO**: nenhuma história começa antes desta fase.

- [ ] T00X [Tarefa com caminho de arquivo]

**Ponto de verificação**: fundação pronta.

---

## Fase 3: História de Usuário 1 - [Título] (Prioridade: P1) 🎯 MVP

**Meta**: [o que esta história entrega]

**Teste independente**: [como verificar esta história sozinha]

### Testes da História de Usuário 1

- [ ] T0XX [P] [US1] [Teste com caminho de arquivo]

### Implementação da História de Usuário 1

- [ ] T0XX [US1] [Tarefa com caminho de arquivo]

**Ponto de verificação**: a História 1 funciona e é testável sozinha.

---

[Repita a fase para cada história, em ordem de prioridade]

---

## Fase N: Acabamento e itens transversais

- [ ] TXXX [P] [Documentação, refatoração, métricas]

---

## Dependências e Ordem de Execução

### Dependências entre fases

[Quem depende de quem]

### Dentro de cada história

- Testes escritos e falhando antes da implementação.

### Oportunidades de paralelismo

[Tarefas [P] que podem rodar juntas]

---

## Estratégia de Implementação

### MVP primeiro

1. Fases 1 e 2.
2. História 1.
3. **Parar e validar.**

### Entrega incremental

[Ordem de entrega das histórias]

---

## Notas

- Tarefas [P] = arquivos diferentes, sem dependências.
- Commit por tarefa ou por grupo lógico.
