# Pesquisa técnica: Consumo do Claude no notch

Fatos do provedor (credencial, endpoint, resposta) estão em [pesquisa-provedor.md](pesquisa-provedor.md). Aqui ficam as decisões de implementação.

## R1. Onde mora o token

- **Decisão**: o token é lido, validado e usado só no Rust, dentro de uma única função de leitura, e descartado em seguida. O frontend recebe apenas o retrato (`Snapshot`) do [contrato](contracts/provider-snapshot.md).
- **Motivo**: princípio I. Um WebView pode ter extensões de depuração, logs de console e eventos; manter o token fora dele elimina toda uma classe de vazamento.
- **Alternativas**: `tauri-plugin-http` chamado do frontend (exigiria o token no JavaScript: rejeitado).

## R2. Cliente HTTP

- **Decisão**: `reqwest` 0.13 direto no Rust, com `rustls`, tempo limite de 15 s, sem redirecionamento (`redirect::Policy::none()`) e com o host fixo `api.anthropic.com` (FR-004). Cabeçalhos: `Authorization: Bearer`, `anthropic-beta: oauth-2025-04-20`, `User-Agent: ai-notch/<versão>`.
- **Motivo**: já é dependência do updater (mesma versão), então não aumenta o instalador. Sem redirecionamento, uma resposta 3xx nunca leva o token para outro host.
- **Alternativas**: `ureq` (outra biblioteca no binário: rejeitado); `tauri-plugin-http` (R1).

## R3. Validação do emissor e da validade

- **Decisão**: só envia se `accessToken` começar com `sk-ant-oat` e `expiresAt` estiver pelo menos 60 s no futuro. Sem isso: `needsAuth` e nenhuma requisição.
- **Motivo**: FR-003. O prefixo é o formato do token OAuth da Anthropic usado pelo Claude Code; 60 s de folga evitam mandar um token que vence no caminho.
- **Risco**: se a Anthropic mudar o prefixo, o app passa a mostrar `needsAuth` para todo mundo (falha segura, visível). Fica registrado como hipótese em pesquisa-provedor.md.

## R4. Agendamento, intervalo mínimo e `Retry-After`

- **Decisão**: máquina pura `ProviderMachine` com relógio injetado, como a `UpdateMachine` da spec 001. Regras: tentativa ao abrir (se o `backoff` guardado já venceu e a última tentativa foi há 5 min ou mais); depois a cada 5 min; 429 com `Retry-After` vira `retry_at = max(agora + Retry-After, agora + 5 min)`, gravado em disco; sem `Retry-After`, 15 min. A última tentativa também é gravada, para reabrir o app não furar os 5 min.
- **Motivo**: FR-005, FR-006, SC-005; o mesmo desenho já testado na spec 001.
- **Suspensão do Windows**: o laço usa `tokio::time::sleep` em fatias de 30 s comparando com o relógio de parede, para acordar logo depois que o computador volta (história 1, cenário 4).

## R5. Card de detalhes na mesma janela

- **Decisão**: ao entrar o mouse na pílula, o frontend pede `set_card_open(true)`; o Rust amplia a janela do notch para caber pílula + card (abaixo da pílula, ou acima se não couber; deslocado para dentro da área útil se passar da lateral) e devolve o layout; ao sair da janela, `set_card_open(false)` volta ao tamanho da pílula. Um atraso de 150 ms ao entrar evita abrir o card de passagem.
- **Motivo**: uma segunda janela custaria outro WebView (a tela de Configurações mediu +24 MB aberta) e levaria mais de 300 ms para nascer (SC-003). Ampliar a janela existente é instantâneo e não muda a memória.
- **Cuidados**: com o card aberto, o arraste continua pela pílula; a posição salva continua sendo a da pílula (o card não entra no `settle`); o cálculo do lado do card é função pura em `placement.rs`, testada.
- **Alternativas**: janela do card criada no início e escondida (memória fixa maior: rejeitado); tooltip nativo (sem formatação nem barras: rejeitado).

## R6. Datas

- **Decisão**: `time` 0.3 (já presente) com `parsing` e `formatting` para `resets_at` (RFC 3339) e `Retry-After` em HTTP-date; `Retry-After` em segundos é um inteiro simples. O Rust manda ao frontend horários como milissegundos desde 1970; o frontend formata no horário local com `Intl.DateTimeFormat("pt-BR")`.
- **Motivo**: nenhuma biblioteca nova no binário; formatação local fica no frontend, onde a lógica de apresentação mora (princípio IV).

## R7. Faixas do anel no tema

- **Decisão**: seção opcional `usage` no tema (formato continua versão 1, porque é aditivo): cores `normal`, `warning`, `critical`, `track` (fundo do anel) e `stale` (opacidade do anel esmaecido); limites `warningAt` (70) e `criticalAt` (90); aparência do card. Tema sem a seção usa os valores do tema padrão. Contraste: cores das faixas contra o fundo do notch pelo menos 3:1 (objeto gráfico, WCAG 1.4.11); texto do card 4,5:1. Abaixo disso, aviso de contraste baixo como na spec 002.
- **Motivo**: princípio VII; temas da spec 002 continuam válidos sem mudança.

## R8. Instalador avançando sozinho

- **Decisão**: `src-tauri/windows/hooks.nsh` com a macro `NSIS_HOOK_POSTINSTALL` chamando `SetAutoClose true`, ligado em `bundle.windows.nsis.installerHooks`. O modelo do Tauri define `MUI_FINISHPAGE_NOAUTOCLOSE`, que só impede o avanço automático padrão; `SetAutoClose true` na seção vale no fim da cópia. Se a instalação falhar (Abort), o NSIS não avança sozinho e mantém a página de detalhes (história 4, cenário 2); a confirmar no Windows.
- **Motivo**: FR-018 com uma linha, sem copiar o modelo inteiro do instalador.
- **Validação**: só no Windows, pelo instalador do CI (quickstart, Cenário D).

## R9. Interpretação da resposta

- **Decisão**: `response.rs` desserializa com `serde` campos opcionais e ignora desconhecidos; janelas conhecidas ganham nome em português ("Sessão atual (5 h)", "Semana", "Semana (Opus)", "Semana (Sonnet)"); qualquer outra chave `seven_day_*` com `utilization` vira "Semana ({nome})". Janela com `utilization` ausente ou `null` é descartada. Nenhuma janela: estado `none` ("Sem medição").
- **Motivo**: FR-007, FR-009, caso de borda "formato mudou".

## R10. Ajustes da revisão de QA (26/12/2026)

- O texto do percentual não esmaece em `stale` e `backoff`: só o traço do anel e as barras (contraste do texto preservado).
- Antes da primeira tentativa, o retrato é `null` e o notch mostra "AI Notch", em vez de um `error` que não aconteceu.
- O estado é guardado junto com a leitura, para reabrir no mesmo estado (por exemplo, `needsAuth` não volta como `ok`).
- Em `needsAuth`, `error` e `none`, o card mostra só a mensagem, sem janelas antigas.
- `Retry-After` limitado a 24 h; uma última tentativa "no futuro" (relógio corrigido para trás) libera a próxima na hora.
- Resposta sem nenhuma janela reconhecível é falha de formato, não "sem medição".
- Sem login, o arquivo é relido a cada 30 s, mas só grava e registra quando o resultado muda.
- O card é medido de novo quando o conteúdo muda com ele aberto, e fecha quando o mouse vai para a área transparente da janela ampliada.
- **Limitação conhecida**: um card mais alto que o espaço livre acima e abaixo da pílula abre embaixo e pode passar da borda. Com no máximo 4 ou 5 janelas, o card tem cerca de 300 px, então só acontece em telas muito baixas.

## R11. Teste no Windows do v0.3.0 (27/12/2026)

- **Resultado do Rodrigo**: o instalador avança sozinho (ok) e o percentual do anel bate com o `/usage` (ok). O teste de dado antigo (Cenário C) fica para 27/12.
- **Quadro fantasma ao abrir o card**: a gravação de tela mostra, num único quadro, a pílula deslocada uns 40 px para a esquerda antes de o card aparecer. A causa é que, para centralizar o card de 280 px sob a pílula de 200 px, a janela andava para a esquerda e para cima, e o Windows mostra a janela no lugar novo um quadro antes de a página redesenhar a pílula na posição nova. **Decisão**: a janela só cresce para baixo. O canto de cima e a esquerda não mudam, e o card nunca é mais largo que a janela fechada (no tema padrão, 220 px), centralizado sob a pílula. A largura do tema passa a ser um máximo. **Limitação conhecida**: quando o card abre acima (pílula perto da borda de baixo), a janela ainda precisa subir. Isso fica para a spec 004, junto com o notch em qualquer borda.
- **Memória**: o Rodrigo mediu 64 MB, acima da meta de 50 MB. **Mitigação aplicada**: ao fechar o card, o nível de memória do WebView2 volta ao normal e desce de novo para o baixo, porque ele só libera memória nessa passagem. A medição com o card fechado, com o card aberto e 30 s depois de fechar diz se isso basta.

## R12. Login vencido e a fonte do dado do Claude (27/12/2026)

- **O que aconteceu**: em 27/12 o AI Notch mostrou "Login do Claude expirado" e o CodeNotch também ficou sem o dado do Claude. Os dois voltaram depois de o Rodrigo abrir o Claude Code. Causa: o token do arquivo do Claude Code vale poucas horas e só o próprio Claude Code o renova quando roda. O AI Notch só lê o arquivo (FR-002).
- **Premissa corrigida**: o esclarecimento de 26/12 ("uso o CLI") não vale. O Rodrigo usa o Claude 90% do tempo no app de desktop e um pouco no celular. Com esse uso, o login vencido é o caso comum.
- **Decisão (v0.3.1)**: com o login vencido, o retrato traz a última leitura. O anel mostra o percentual esmaecido com um "!", e cada janela cujo reinício já passou mostra "—" (campo `expired`, calculado no Rust a cada retrato, que também avisa o frontend nessa passagem). O card diz "Lido há X h. Abra o Claude Code para atualizar."
- **Login próprio no AI Notch: descartado.** Os [termos do Claude Code](https://code.claude.com/docs/en/legal-and-compliance) dizem que a Anthropic não permite que desenvolvedores terceiros ofereçam login do Claude.ai em seus apps, nem que "coletem, armazenem ou intermediem" credenciais ou tokens de sessão do Claude.ai; o login precisa passar pelo fluxo da Anthropic.
- **Token de longa duração (`claude setup-token`): descartado.** Há vários relatos públicos de que esse token não tem a permissão `user:profile` que a leitura do consumo exige.
- **Perguntar ao `claude` instalado: descartado.** Teste do Rodrigo no Windows: `claude -p "/usage"` respondeu `Unknown skill: usage` em 3,05 s.
- **Linha de status do Claude Code**: é uma fonte oficial e documentada ([statusline](https://code.claude.com/docs/en/statusline), campos `rate_limits.five_hour` e `seven_day`), mas só atualiza com uma sessão do CLI aberta. Com o uso do Rodrigo, quase nunca atualizaria.
- **Risco em aberto**: a fonte atual (ler o token do Claude Code e consultar o consumo com ele) fica numa zona cinzenta da mesma regra dos termos. A pesquisa seguinte avalia se o Claude Desktop no Windows guarda localmente a resposta de consumo, como o CodeNotch lê no Mac, sem tocar em token, cookie ou conversa.
- **Revisão de QA da v0.3.1**: sem bloqueios. Foram aplicados os testes do aviso ao frontend quando uma janela reinicia, da reabertura em `needsAuth`, do estado salvo pela v0.3.0 e do contrato com `expired`. Também entraram a idade em dias a partir de 48 h e o anel e a barra sem cor de faixa quando a janela venceu. Ficam em aberto, como decisão de produto: o anel poderia cair para a próxima janela ainda válida (hoje mostra "—" quando a de 5 h reinicia); o card poderia escrever "login expirado" além do "!" do notch; e a largura da pílula com o alerta e o anel precisa ser conferida no Windows (T034).
- **Cache do Claude Desktop no Windows: não encontrado nas pastas testadas.** O README do CodeNotch para Windows diz que ele lê "a resposta de consumo que o Claude Desktop já guardou" (com menos de 30 min) antes de usar o token. No Windows do Rodrigo, em 27/12, a única pasta `Cache_Data` dentro de `%APPDATA%\Claude` tinha 5 arquivos. Nenhum continha a resposta de consumo, nem depois de abrir Configurações → Uso no Desktop. Também não havia instalação pela Microsoft Store. Isso mostra que o consumo não está nessas pastas. Não mostra que ele não exista em outro lugar do computador: o Desktop pode guardá-lo num formato ou numa pasta que o teste não cobriu. Não foi verificado se é por isso que o CodeNotch ficou sem dado. Sem uma fonte local confirmada, a v0.3.1 (último dado esmaecido) é a resposta para o login vencido.
- **Medição proposta (27/12)**: usar a v0.3.1 por 3 dias e estimar pelo `claude-tentativas.log` a fração do tempo com dado atual. O log registra cada tentativa com o servidor, inclusive as que dão certo (`ok http=200`), e as de login vencido (`login-expirado http=-`), uma a cada 5 min com o app aberto. São uns 10 KB por dia. O limite de 64 KB cobre cerca de 6 dias, e ao passar dele o arquivo é apagado e recomeça. Com o computador desligado ou o app fechado, não há linhas: essas horas não entram na conta.
