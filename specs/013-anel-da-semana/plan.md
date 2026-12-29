# Plano de Implementação: Anel da semana

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Resumo

O Rust passa a mandar, no retrato de cada provedor, um `outerRing` com a semana quando o anel principal é a sessão de 5 h (`Reading::outer_window`: `five_hour` ou `primary` com `seven_day` ou `secondary`). O `Ring` do frontend desenha a sessão num raio menor (11,8) e a semana por fora (16,8), com metade da espessura do tema. O traço vem de uma preferência nova, `weekRing` (`solid` ou `dotted`), mandada no estado do notch, que vira a classe `notch-frame--week-dotted` no quadro. O pontilhado é só CSS: pontos redondos com `stroke-dasharray: 0 calc(var(--ring-width) * 1.1)`. A correção do Codex é uma linha: `has_account == Some(false)` vira `Outcome::SignedOut` (spec 012).

## Contexto Técnico

- Rust (Tauri 2) e React 19 + TypeScript. Sem dependência nova.
- Preferência nova em `preferences.json` (`weekRing`), tolerante: valor desconhecido vale contínuo.
- Comando novo `set_week_ring`, com permissão na capacidade da janela de Configurações.

## Verificação da Constituição

| Princípio | Status |
|---|---|
| I. Credenciais | ✅ Não toca em credencial |
| II. Fixtures | ✅ Leituras sintéticas |
| III. Honestidade do dado | ✅ Semana ausente ou reiniciada não vira arco; cada anel com a própria faixa |
| IV. Leveza | ✅ Sem dependência; pontilhado só em CSS |
| V. Qualidade e acessibilidade | ✅ Rótulo com os dois percentuais; cor nunca é o único sinal |
| VII. Personalização | ✅ Cores e espessura do tema; traço escolhido pelo usuário |

## Estrutura

```text
src-tauri/src/provider.rs          # outer_window, outer_ring no retrato
src-tauri/src/preferences.rs       # WeekRing
src-tauri/src/notch_window.rs      # week_ring no estado do notch
src-tauri/src/settings_window.rs   # appearance.weekRing e set_week_ring
src-tauri/src/codex/response.rs    # sem conta → SignedOut
src/notch/Ring.tsx, notch.css      # anel duplo e pontilhado
src/App.tsx                        # classe do quadro
src/settings/                      # rádio "Anel da semana", Cancelar
```
