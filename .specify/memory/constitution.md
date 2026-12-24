<!--
Relatório de Impacto de Sincronização:
- Versão: (template) → 0.1.0 (rascunho inicial, aguardando revisão do Rodrigo)
- Princípios criados: I a VI
- Seções adicionadas: Restrições de stack e plataforma; Fluxo de desenvolvimento e gates de qualidade
- TODOs de acompanhamento: revisar e ratificar com /speckit-constitution
-->

# Constituição do AI Notch

## Princípios Fundamentais

### I. Credenciais de terceiros são só leitura (INEGOCIÁVEL)
O AI Notch lê credenciais que outras ferramentas (Claude Code, Codex, GitHub CLI, Grok CLI) já guardaram no computador do usuário. Isso exige regras que nenhuma feature pode relaxar:
- O app NUNCA grava, move ou apaga um arquivo de credencial de outra ferramenta.
- Um token só é enviado ao endpoint oficial do próprio provedor que o emitiu. O emissor DEVE ser validado quando o arquivo puder conter tokens de outra origem.
- Tokens, chaves e e-mails NUNCA aparecem em logs, mensagens de erro, telemetria ou na interface.
- Segredos do próprio usuário (por exemplo, uma chave digitada em Configurações) ficam no Gerenciador de Credenciais do Windows, nunca em JSON ou texto puro.
- Durante o desenvolvimento, agentes de IA trabalham só com fixtures. A leitura dos arquivos reais de credencial é bloqueada por hook.

### II. Fixtures antes da integração real
Todo leitor de provedor DEVE ser escrito e testado primeiro contra respostas gravadas (fixtures sintéticas, nunca dados reais de conta), cobrindo no mínimo: resposta válida, 401/403, 429 com Retry-After, falha de rede, token expirado e resposta sem nada medido. A integração com a conta real vem depois dos testes passarem.

### III. Honestidade do dado
O notch mostra o que sabe e diz quando não sabe.
- Dado ausente NÃO é zero. Leitura antiga é mostrada como antiga, com a idade.
- Cada provedor expõe um estado explícito: `ok`, `stale`, `needsAuth`, `backoff`, `error` ou `none`.
- Polling respeita um intervalo mínimo de 5 minutos por provedor e o `Retry-After` de cada resposta 429.

### IV. Leveza e simplicidade
O app fica aberto o dia todo, então consumo de recursos é requisito de produto.
- Preferir os plugins oficiais do Tauri a código próprio. A camada Rust é fina; a lógica de apresentação fica no frontend.
- Toda dependência nova DEVE ser justificada no plan da feature.
- YAGNI: nada entra antes de uma spec que precise dele.

### V. Qualidade como diferencial (herança de QA)
- Toda spec tem critérios de aceitação verificáveis, e toda task de implementação aponta para o critério que satisfaz.
- Estados de erro são cidadãos de primeira classe nos testes, não um caso extra.
- A interface atende WCAG 2.1 AA no que se aplica a um app desktop: contraste, cor nunca como único sinal (o percentual sempre aparece em texto), navegação por teclado nas Configurações.

### VI. Rastreabilidade para o portfólio
Este projeto também é um case de portfólio.
- Cada spec entregue registra decisões, trade-offs e métricas (tempo de spec até release, tamanho do instalador, uso de memória, bugs pegos antes do merge).
- Decisão de produto ou arquitetura relevante vira um registro curto no plan ou em `docs/`.

## Restrições de stack e plataforma

- **Plataforma alvo:** Windows 10/11. Outras plataformas ficam fora do escopo até uma spec dizer o contrário.
- **Stack:** Tauri 2, frontend em React + TypeScript, backend em Rust.
- **Distribuição:** instalador NSIS por usuário (sem administrador), auto-update pelo plugin oficial do Tauri, releases no GitHub Releases gerados por GitHub Actions.
- **Assinatura de código:** fora do MVP. O README explica o aviso do SmartScreen.
- **Endpoints internos:** leitores que dependem de endpoints não documentados DEVEM isolar o formato da resposta num único módulo por provedor, para que uma mudança do provedor quebre um lugar só.

## Fluxo de desenvolvimento e gates de qualidade

- Toda feature começa em `specs/NNN-nome/` (spec → plan → tasks) pelo Spec Kit.
- Nada entra na `main` sem pull request. A branch `main` é protegida.
- Antes do merge: build, lint e testes passando; revisão do subagente `qa-engineer` sobre os critérios de aceitação; e `/security-review` em qualquer mudança que toque credenciais.
- Uma task de implementação não é concluída se deixou um critério de aceitação sem teste.

## Governança

Esta constituição prevalece sobre preferências de implementação. Uma mudança exige: o motivo, o impacto nas specs abertas e o aumento de versão (MAJOR para remover ou redefinir princípio, MINOR para adicionar, PATCH para redação). O `CLAUDE.md` é o guia operacional do dia a dia e não pode contradizer esta constituição.

**Version**: 0.1.0 | **Ratified**: TODO(RATIFICATION_DATE): aguardando revisão do Rodrigo | **Last Amended**: 2026-12-24
