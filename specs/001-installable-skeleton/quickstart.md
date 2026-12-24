# Guia rápido de validação: o esqueleto instalável

Roteiro de validação de ponta a ponta. Os passos manuais rodam numa máquina Windows 10 ou 11 real. Anote o resultado de cada passo no PR da implementação.

## Pré-requisitos (uma vez)

1. Ferramentas no Windows: Node.js LTS, Rust estável (`rustup`), Visual Studio Build Tools com "Desenvolvimento para desktop com C++", WebView2 (já vem no Windows 11).
2. Gerar a chave do updater: `npm run tauri signer generate -- -w ~/.tauri/ai-notch.key`. Guardar o arquivo da chave e a senha num lugar seguro **fora do repositório** (sem eles não dá para atualizar quem já instalou).
3. Cadastrar no repositório (Settings → Secrets and variables → Actions) os segredos `TAURI_SIGNING_PRIVATE_KEY` (conteúdo do arquivo `.key`) e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
4. Colocar a chave pública (conteúdo do `.key.pub`) em `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`.

## Testes automatizados

```text
npm ci
cd src-tauri && cargo test && cd ..
node --test scripts/*.test.mjs .claude/hooks/*.test.mjs
```

Esperado: tudo passa. O mesmo roda no `ci.yml` em todo PR.

## Cenário A: publicar a primeira versão (história 3)

1. Garantir a versão `0.1.0` em `package.json` e `src-tauri/Cargo.toml`.
2. Criar e enviar a tag: `git tag v0.1.0 && git push origin v0.1.0`. Sem git local: aba Actions → Release → Run workflow → versão `0.1.0`.
3. Esperado em até 30 minutos (SC-003): release `AI Notch v0.1.0` publicado (não rascunho) com instalador, `.sig`, `latest.json` e `AI-Notch-Setup.exe`.
4. **Testes negativos num fork** (nunca no repositório real, para não publicar uma "latest" errada para quem já instalou):
   - Tag divergente: no fork, criar a tag `v0.1.9` sem mudar a versão nos arquivos. Esperado: o run falha na checagem de versão e nenhum release é criado.
   - Chave ausente: no fork, sem cadastrar o segredo `TAURI_SIGNING_PRIVATE_KEY`, criar a tag `v0.1.0`. Esperado: o run falha antes de publicar e o log não mostra valor de segredo.

## Cenário B: instalar (histórias 1 e 4)

1. Numa conta Windows sem administrador, abrir o README e conferir que a seção de instalação explica o aviso do SmartScreen e os cliques para prosseguir (história 1, cenário 2). Clicar no link (`releases/latest/download/AI-Notch-Setup.exe`).
2. No SmartScreen: "Mais informações" → "Executar assim mesmo". Esperado: instala sem pedir administrador e abre ao final, **sem abrir nenhuma janela**, só o ícone na bandeja (FR-004). Cronometrar do clique no link ao ícone (SC-001: < 2 min).
3. Passar o mouse no ícone. Esperado: `AI Notch v0.1.0`.
4. Abrir o atalho de novo. Esperado: continua um único ícone e um único processo do app no Gerenciador de Tarefas (o nome do processo é o do binário gerado; anotar qual é) (história 4, cenário 1).
5. Anotar a memória do processo parado (SC-006: < 50 MB) e o tamanho do instalador (SC-002: < 15 MB).
6. "Sair". Esperado: ícone some e nenhum processo fica.
7. Abrir o app pelo **menu Iniciar**. Esperado: o ícone volta (história 1, cenário 5; história 4, cenário 2: o bloqueio de instância única foi liberado).
8. Rodar o mesmo instalador de novo com o app aberto. Esperado: conclui sem erro e o app continua na mesma versão (caso de borda).
9. **WebView2 ausente (FR-003)**: se houver uma máquina ou VM com Windows 10 sem WebView2, instalar nela. Esperado: o instalador baixa o WebView2 e o app abre. Se não houver, anotar no PR que o FR-003 depende do comportamento padrão do instalador do Tauri e não foi exercitado.

## Cenário C: atualizar (história 2)

1. Com a v0.1.0 instalada, subir a versão para `0.1.1` nos arquivos, fazer merge e criar a tag `v0.1.1`.
2. Depois do release publicado, abrir o app. Esperado em até 1 minuto: notificação e item `Atualizar para v0.1.1`.
3. Clicar no item e cronometrar. Esperado: o app fecha, o instalador roda sem pedir administrador e o app reabre mostrando `AI Notch v0.1.1` (SC-005: < 1 min).
4. Abrir o app de novo. Esperado: nenhum aviso de atualização (já está na mais nova).

## Cenário D: casos de erro

1. **Sem internet ao abrir**: desligar a rede e abrir o app. Esperado: abre normalmente, sem aviso de erro. Religar a rede: o aviso de versão nova (se houver) aparece em até 15 minutos.
2. **Assinatura adulterada (FR-011, SC-007)**: gerar um build de teste com `plugins.updater.endpoints` apontando para `http://localhost:<porta>/latest.json` (com `dangerousInsecureTransportProtocol` só nesse build), servir localmente um `latest.json` com versão maior e `signature` alterada, e instalar esse build. Clicar em "Atualizar". Esperado: notificação "Não foi possível atualizar para v…", a versão instalada continua funcionando e o item continua no menu.
3. **Instalador da atualização cancelado**: durante o Cenário C, cancelar ou fechar o instalador que abre depois que o app saiu. Esperado: a versão anterior continua instalada; ao reabrir pelo menu Iniciar, a atualização é oferecida de novo.
4. **Sair durante o download**: com uma atualização disponível, clicar em "Atualizar" e escolher "Sair" logo em seguida. Esperado: o app encerra; na próxima abertura a atualização é oferecida de novo.
5. **Desinstalar**: Configurações do Windows → Aplicativos → AI Notch → Desinstalar. Esperado: atalho e ícone somem.

## Métricas para o case (princípio VI)

Registrar no PR: tamanho do instalador, memória parada, tempo da tag ao release, tempo da atualização e quantos problemas a revisão do `qa-engineer` encontrou.
