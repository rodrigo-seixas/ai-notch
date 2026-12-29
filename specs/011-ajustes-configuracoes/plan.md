# Plano de Implementação: Ajustes das Configurações e IA não conectada

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-29 | **Spec**: [spec.md](spec.md)

## Resumo

Salvar sem fechar, atalho por campos de seleção, seção Provedores com ícone e estado, e a IA sem login que vira "!" e some depois do tempo do tema. Decisões em [research.md](research.md).

## Contexto Técnico

- Tauri 2, Rust (backend fino), React 19 + TypeScript, Vitest.
- Sem dependência nova: os ícones de estado vêm do Lucide, já instalado.

## Verificação da Constituição

- Princípio VII (personalização): o tempo do "!" vem do tema. OK.
- Credenciais: nada muda na leitura dos logins. OK.
- Testes por critério de aceitação: cada história tem teste. OK.

## Estrutura

```text
src-tauri/src/provider.rs      # disconnected_since, hidden, notch_rows
src-tauri/src/providers.rs     # tempo do tema nos provedores
src-tauri/src/theme.rs         # usage.disconnectedHideSeconds
src-tauri/src/lib.rs           # passa o tempo ao abrir
src/notch/Notch.tsx            # "!" vermelho e IA escondida
src/notch/provider.ts          # campo hidden
src/settings/Settings.tsx      # Salvar sem fechar, Provedores
src/settings/ShortcutField.tsx # atalho por seleção
src/settings/settings.css
tests/fixtures/notch-rows-cases.json
```
