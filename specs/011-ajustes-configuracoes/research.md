# Pesquisa: Ajustes das Configurações e IA não conectada

## R1. Salvar sem fechar

**Decisão**: as mudanças já valem na hora (spec 008). Salvar passa a trocar o retrato da abertura pelo estado atual, que vira a referência do Cancelar, e a limpar a lista do que a tela mexeu. O Salvar fica desabilitado porque não há mais diferença. Cancelar, X e Esc continuam desfazendo até o último Salvar e fecham a tela.

**Alternativa descartada**: guardar as mudanças pendentes e só aplicá-las no Salvar. Mudaria o modelo inteiro da spec 008 e o usuário perderia a prévia ao vivo.

## R2. Atalho por seleção

**Decisão**: o `ShortcutField` passa a ter quatro caixas (Ctrl, Alt, Shift, Win), uma lista de teclas (Nenhuma, A a Z, 0 a 9, F1 a F24 menos F12) e a prévia. A cada mudança, a tela monta o texto canônico ("Ctrl+Alt+N") com as regras de hoje (`capture`): sem modificador ou a combinação do AltGr gera aviso local e não chama o Rust. Uma combinação válida e diferente da salva chama `set_shortcut`; o Rust tenta registrar e devolve `refused` se o Windows recusar (em uso), mantendo o anterior. "Nenhuma" chama `clear_shortcut`.

A tela fica "bloqueada" (Salvar desabilitado) enquanto a escolha não é igual ao atalho que está valendo. Quando o atalho muda por fora (o Cancelar desfazendo), os campos voltam ao atalho salvo.

A pausa do atalho durante a gravação (`pause_shortcut`/`resume_shortcut`) deixa de ser usada pela tela: nenhuma tecla é apertada. Os comandos continuam no Rust até a spec do novo atalho (P03), para não mexer nas permissões agora.

**Mudanças rápidas (revisão de QA)**: cada pedido ao Rust passa pelo `track` da tela, para o Cancelar e o Salvar esperarem. Só a resposta do último pedido vale; enquanto um pedido está a caminho, os campos não são reescritos e a prévia diz "verificando". O aviso de "em uso" vale só para o texto que o Rust recusou. Se o pedido falhar, os campos voltam ao atalho que está valendo, com aviso.

**Limite**: o Windows só recusa atalhos globais (`RegisterHotKey`). Atalhos internos de outros apps não são detectados.

## R3. Provedores

**Decisão**: cada linha tem o `ProviderLogo` (spec 010), o nome, uma linha pequena com a última leitura (o texto de `settingsLine` sem o nome) e, à direita, um ícone do Lucide: `CircleCheck` verde (conectado: ok, dado antigo, aguardando, sem medição), `CircleX` vermelho (sem login, login vencido, não instalado), `Clock` cinza (primeira leitura) e `CircleHelp` cinza ("Sem dados": falhou sem nenhuma leitura, princípio III). O ícone tem `role="img"` e o nome do estado.

## R4. IA não conectada

**Decisão**: a máquina do provedor guarda, só na memória, o momento da primeira tentativa sem login desde a última mudança de estado (`disconnected_since`). O retrato ganha `hidden`, verdadeiro quando o estado é `notConnected` e já passou o tempo do tema. O tempo vem de `usage.disconnectedHideSeconds` (opcional, de 0 a 3600; o tema padrão traz 180 e um tema sem o campo usa a mesma constante, `provider::DEFAULT_HIDE_AFTER_MS`), passado aos provedores ao abrir o app. Um teste do laço (`providers.rs`) confere que o retrato muda para escondido até um ciclo (30 s) depois do tempo.

O laço dos provedores acorda a cada 30 s e já tenta de novo quem está sem login (a tentativa é local e não conta para os 5 minutos). Quando `hidden` muda, o retrato muda e o laço avisa a tela e chama `sync_rows`, que ajusta a janela. Assim o Rust e o frontend usam a mesma decisão (o campo do retrato), e a fixture `notch-rows-cases.json` ganha casos com `hidden`.

O notch mostra a IA sem login só como "!" vermelho (`role="img"`, "Claude: não conectado"). O Codex sem login, que hoje não aparece, passa a aparecer assim pelos mesmos 3 minutos.

**Alternativa descartada**: o frontend contar o tempo sozinho. O tamanho da janela vem do Rust; as duas contas poderiam discordar por até 30 s.
