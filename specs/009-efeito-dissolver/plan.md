# Plano de Implementação: Efeito Dissolver

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Nota**: toda a documentação do projeto é em português (Brasil).

## Resumo

Sexto efeito de entrada e saída. Um filtro SVG de ruído com limiar ([research.md](./research.md) R1) é ligado ao notch só durante a animação, e um animador em TypeScript move o limiar quadro a quadro (R2). No Rust, só o valor novo do enum (R3).

## Contexto Técnico

**Linguagem/Versão**: TypeScript 5 com React 19; Rust 2024

**Dependências principais**: nenhuma nova.

**Armazenamento**: o mesmo campo `visibility.effect` das preferências.

**Testes**: Vitest para o animador (progresso, inversão no meio, duração zero) e para a classe e o filtro no notch; `cargo test` para o valor novo nas preferências e no tema.

**Plataforma alvo**: Windows 10/11 (WebView2)

**Restrições**: princípio IV (leveza): sem custo parado; o filtro só existe durante a animação.

## Verificação da Constituição

| Princípio | Como cumpre |
|---|---|
| I. Credenciais | Nada muda. |
| IV. Leveza | Laço de quadros só durante o efeito; parado, sem filtro. Rodrigo confere CPU (SC-002). |
| V. Qualidade | Respeita reduzir movimento; testes do animador. |
| VII. Personalização | Completa o P04. |

Passa.

## Estrutura do Projeto

```text
src/notch/dissolve.ts         # novo: DissolveAnimator e limiar (funções puras)
src/notch/DissolveFilter.tsx  # novo: <svg><filter> escondido
src/App.tsx                   # classe notch-frame--dissolve e o laço
src/notch/notch.css           # filtro só durante a animação; escondido sem pintura
src/notch/types.ts, src/settings/Settings.tsx  # "dissolve" e o rótulo Dissolver
src-tauri/src/theme.rs        # Effect::Dissolve
```

## Controle de Complexidade

Sem violações.
