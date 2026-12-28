# Plano de Implementação: Nova tela de Configurações

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Nota**: toda a documentação do projeto é em português (Brasil).

## Resumo

A tela de Configurações passa a ter 720×520, um menu lateral com quatro seções e um rodapé com Cancelar e Salvar.

- **Layout:** menu à esquerda no padrão de abas verticais (`tablist` com `aria-orientation="vertical"`), painel à direita, rodapé fixo. Cada seção é um componente próprio (`GeneralPanel`, `AppearancePanel`, `ProvidersPanel`, `AboutPanel`), com as opções que já existem, só reorganizadas.
- **Prévia e Cancelar (research.md R1):** cada mudança continua chamando o comando de hoje, que aplica e salva. Ao abrir, a tela guarda o retrato das 9 preferências editáveis. Cancelar (e o X) compara o retrato com a visão atual e chama os comandos para voltar só o que mudou; depois fecha. Salvar só fecha.
- **Tamanho exato:** a visão ganha `scale` (número exato) e um comando novo `set_scale_exact`, para Cancelar devolver também um tamanho feito arrastando a borda.
- **X da janela:** `onCloseRequested` do Tauri, com `preventDefault`, faz o Cancelar e depois `destroy`.
- **Links do Sobre:** comando `open_policy_link(kind)` no Rust, com as duas URLs fixas no código e o `tauri-plugin-opener` para abrir no navegador padrão. A tela nunca passa URL.
- **Ícones:** `lucide-react` (ISC), quatro ícones (`Settings`, `Palette`, `Plug`, `Info`), com `aria-hidden`.

## Contexto Técnico

**Linguagem/Versão**: TypeScript 5 com React 19; Rust 2024

**Dependências principais**: entram `lucide-react` (npm, ISC) e `tauri-plugin-opener` (crate oficial do Tauri). Nada mais.

**Armazenamento**: nenhum novo; o retrato vive só na memória da tela.

**Testes**: Vitest (jsdom) para menu, teclado, retrato, Cancelar, Salvar e X; `cargo test` para `set_scale_exact` e `open_policy_link` (URL escolhida pela chave, nunca vinda de fora).

**Plataforma alvo**: Windows 10/11

**Restrições**: princípio IV (leveza): o pacote de ícones é importado ícone a ícone, sem carregar o conjunto inteiro.

## Verificação da Constituição

| Princípio | Como cumpre |
|---|---|
| I. Credenciais | Nada muda. |
| III. Honestidade | Cancelar só desfaz o que a tela mudou; falha ao desfazer aparece. |
| IV. Leveza | Só quatro ícones entram no pacote final. |
| V. Qualidade | Teclado, leitor de tela e contraste testados. |
| VII. Personalização | Todas as opções de hoje continuam, organizadas. |

Passa.

## Estrutura do Projeto

```text
src/settings/
├── Settings.tsx          # casca: menu, painel, rodapé, retrato, Cancelar e Salvar
├── panels/               # novo: GeneralPanel, AppearancePanel, ProvidersPanel, AboutPanel
├── snapshot.ts           # novo: retrato e passos para desfazer (função pura)
├── settings.css          # layout em grade
└── main.tsx              # comandos novos e fechar a janela
src-tauri/src/settings_window.rs  # 720×520, set_scale_exact, open_policy_link, scale na visão
```

## Controle de Complexidade

Sem violações.
