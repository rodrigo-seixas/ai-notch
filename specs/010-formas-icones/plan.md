# Plano de Implementação: Formas novas, até 3 IAs e ícones oficiais

**Branch**: `claude/project-thread-x2ezdt` | **Data**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

**Nota**: toda a documentação do projeto é em português (Brasil).

## Resumo

- Três formas novas (Furo, Dividido, Líquido) com partes lado a lado ([research.md](./research.md) R1), região de clique com várias partes (R2) e o Líquido com filtro "goo" e transição de CSS (R3).
- Pílula e Gota crescem para 3 IAs; "+N" só a partir de 4 (R4).
- Ícones oficiais do Claude e do Codex no centro dos anéis e no título do card (R5).
- Ícones do menu das Configurações com cor e relevo (R6).
- Versão 0.10.0.

## Contexto Técnico

**Linguagem/Versão**: TypeScript 5 com React 19; Rust 2024

**Dependências principais**: nenhuma nova; `windows-sys` ganha só o uso de `CombineRgn`, que já está na feature `Win32_Graphics_Gdi`.

**Armazenamento**: `shape` nas preferências aceita `punch`, `split` e `liquid`.

**Testes**: `cargo test` para a geometria das partes, a região em união e a leitura do tema; Vitest para cada forma com 1, 2, 3 e 4 IAs, o ícone no anel, o "+N" e o CSS do Líquido; a fixture comum confere as duas contas.

**Plataforma alvo**: Windows 10/11

## Verificação da Constituição

| Princípio | Como cumpre |
|---|---|
| I. Credenciais | Nada muda. |
| III. Honestidade | O percentual continua escrito em todas as formas. |
| IV. Leveza | Só dois desenhos copiados; Líquido parado sem laço (o Rodrigo confere). |
| V. Qualidade | Ícones decorativos com `aria-hidden`; nome e percentual no rótulo. |
| VII. Personalização | Medidas das formas no tema. O ícone oficial é do provedor (exceção já registrada na spec 005, R8). |

Passa.

## Estrutura do Projeto

```text
src-tauri/src/theme.rs        # Shape::{Punch,Split,Liquid}, medidas novas
src-tauri/src/placement.rs    # parts_geometry, layout das formas novas, Region::Union
src-tauri/src/window_region.rs # CombineRgn
src-tauri/src/settings_window.rs # SHAPES com 6 opções
src/notch/parts.ts            # partsGeometry e quais IAs aparecem (até 3, "+N")
src/notch/Notch.tsx           # PartsContent: Furo, Dividido e Líquido
src/notch/providerLogos.ts    # desenhos oficiais (MIT)
src/notch/Ring.tsx            # logo no centro; percentual dentro (Furo)
src/settings/Settings.tsx, settings.css # ícones com cor e relevo
tests/fixtures/shape-parts-cases.json
```

## Controle de Complexidade

Sem violações.
