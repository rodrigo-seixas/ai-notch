# Especificação da Feature: Consumo do Gemini no notch

**Branch da feature**: `claude/project-thread-x2ezdt`

**Criada em**: 2027-01-02

**Status**: Rascunho

**Entrada**: descrição do usuário: "Sobre o Gemini, vamos implementar através do Antigravity. Eu tenho ele instalado aqui." e "Muse fica de fora por enquanto. Vamos voltar para o gemini" (Rodrigo, 01/01/2027). Insumo: [docs/pesquisa-provedor-gemini-muse.md](../../docs/pesquisa-provedor-gemini-muse.md).

## Contexto

O AI Notch mostra o Claude, o Codex, o Grok e o Copilot. Quem usa o Gemini com conta pessoal do Google usa hoje o Antigravity CLI (`agy`), que substituiu o Gemini CLI para essas contas em junho de 2026. A cota só aparece dentro do próprio `agy` (`/usage`).

**Decidido**: ler a cota pelo comando oficial e só de leitura `agy usage --json`, como nos outros provedores de CLI. O AI Notch não lê nem envia o login do Google; quem fala com o Google é o `agy`.

## Esclarecimentos

### Sessão 2027-01-01

- P: Gemini CLI ou Antigravity? → R (Rodrigo): Antigravity.
- P: Qual plano? → R (Rodrigo): Free (Antigravity Starter Quota).
- P: O `agy` está instalado? → R: Sim, Antigravity CLI 1.6.7, instalado pelo `winget install Google.AntigravityCLI`.
- P: Qual o formato? → R: a sonda no Windows do Rodrigo devolveu o grupo "Gemini Models" com um balde `gemini-weekly` (`window: "weekly"`, `remaining_fraction: 0.9692`, `reset_time` ISO). Ver [contracts/agy-usage.md](./contracts/agy-usage.md).
- P: E o Muse? → R (Rodrigo, 02/01/2027): fica de fora por enquanto (a conta dele não tem plano do Muse Code).
- P: Com 5 IAs, como o notch mostra todas? → R (Rodrigo, 02/01/2027): todas, sem "+N"; o notch cresce. O "+N" deixa de existir.

## Cenários de Usuário e Testes *(obrigatório)*

### História de Usuário 1 - Ver o consumo do Gemini (Prioridade: P1)

Com o `agy` instalado e o login feito, o notch mostra o anel do Gemini, com o ícone oficial e o percentual usado. O card mostra cada janela e quando reinicia.

**Teste independente**: com uma resposta sintética de 3% usado na semana, o notch mostra o anel do Gemini com 3% e o card mostra "Semana" com o reinício.

**Cenários de aceitação**:

1. **Dado** o plano Free (só a janela semanal), **Quando** o notch aparece, **Então** o anel mostra o percentual usado da semana, sem anel de fora.
2. **Dado** os planos Pro ou Ultra (janela de 5 horas e semanal), **Quando** o notch aparece, **Então** o anel mostra as 5 horas e o anel fino de fora a semana, como no Claude.
3. **Dado** o mouse sobre o anel, **Quando** o card abre, **Então** mostra cada janela do grupo Gemini com o percentual e o reinício.
4. **Dado** um `reset_time` em 1970 (janela não usada) ou inválido, **Então** o card não mostra data inventada.
5. **Dado** o `agy` não instalado, **Então** não há anel do Gemini.

### História de Usuário 2 - Entender quando o dado do Gemini não é confiável (Prioridade: P1)

1. **Dado** uma leitura de mais de 15 minutos sem outra nova, **Então** o anel fica esmaecido (`stale`).
2. **Dado** o `agy` sem login ("Please sign in to view account usage"), **Então** o Gemini aparece como "!" e some depois do tempo do tema, e o card diz para rodar `agy` e entrar.
3. **Dado** uma resposta de limite ("rate limit", "429"), **Então** o Gemini espera e tenta depois (`backoff`).
4. **Dado** o `agy` que não responde em 20 s, **Então** o processo é encerrado e o estado é `error`.
5. **Dado** nenhum balde do Gemini na resposta, **Então** o estado é "sem medição" (`none`), nunca 0%.
6. **Dado** um `agy` antigo, sem o comando `usage` ("unexpected argument"), **Então** o estado é `error` com motivo curto no log.

### História de Usuário 3 - Gemini nas Configurações (Prioridade: P2)

1. **Dado** a seção Provedores, **Então** o Gemini aparece com ícone, nome, última leitura e estado, e pode ser ligado, desligado e ordenado no notch.

## Casos de Borda

- O `winget` põe o atalho `agy.exe` em `%LOCALAPPDATA%\Microsoft\WinGet\Links`, e o instalador oficial em `%LOCALAPPDATA%\agy\bin`. Com o app aberto durante a instalação, o PATH novo só vale numa leitura seguinte; as duas pastas são procuradas também.
- Os baldes de terceiros (`3p-*`, Claude e GPT dentro do Antigravity) ficam fora do anel.
- A saída vem embrulhada (`{"command": {"name": "usage", "data": {...}}}`); `{"description", "groups"}` direto na raiz também vale.
- Cinco IAs no notch: todas aparecem e o notch cresce (FR-010).

## Requisitos *(obrigatório)*

### Requisitos Funcionais

- **FR-001**: O app DEVE ler a cota do Gemini rodando o `agy` instalado com os argumentos fixos `usage --json`, sem ler nem enviar token.
- **FR-002**: O processo DEVE rodar escondido e ser encerrado em 20 s. A saída é limitada a 1 MiB.
- **FR-003**: O anel DEVE mostrar a janela de 5 horas do Gemini quando houver, com a semana no anel de fora; sem ela, a semana.
- **FR-004**: Percentual usado = 100 × (1 − `remaining_fraction`), limitado a 0–100. Fração fora de 0–1 ou que não é número é formato inválido (`error`), nunca 0%.
- **FR-005**: Os seis estados (`ok`, `stale`, `needsAuth`, `backoff`, `error`, `none`) DEVEM valer para o Gemini.
- **FR-006**: Nenhum e-mail, nome da conta ou texto do CLI DEVE ir para o log; só um motivo curto e fixo.
- **FR-007**: A leitura do Gemini NÃO DEVE atrasar a dos outros provedores em mais que o tempo limite (20 s): as IAs são lidas uma de cada vez, como desde a spec 005, e um `agy` travado é encerrado no tempo limite.
- **FR-008**: O Gemini DEVE entrar na lista do notch e em Provedores, ligado e no fim, como toda IA nova; como as outras IAs de CLI, só aparece no notch quando tem algo a mostrar.
- **FR-009**: A versão do app DEVE passar para 1.0.0, a primeira versão oficial (decisão do Rodrigo, 01/01/2027; seria 0.18.0).
- **FR-010**: O notch DEVE mostrar todas as IAs ligadas e conectadas, sem "+N", crescendo para caber (escolha do Rodrigo, 02/01/2027). Quem achar largo desliga IAs em Provedores.
- **FR-011**: O card de detalhes (ao passar o mouse) DEVE ficar 20% menor que antes em largura, fonte, espaços, barras e cantos, sem mudar o tamanho do notch (pedido do Rodrigo, 01/01/2027). O card continua acompanhando a escala escolhida em Aparência, mas em 80% dela. Captura: `card-20-menor.png`.
- **FR-012**: O tamanho padrão do notch (o mesmo da 0.17.0, escala 1,15) DEVE aparecer como 100% em Aparência, sem mudar o tamanho na tela (pedido do Rodrigo, 01/01/2027). A faixa vai de 50% a 175% do padrão, em passos de 5 no slider e de 10 nos botões. O card de detalhes não teve relação com o 115%: ele vinha da 0.17.0.
- **FR-013**: A seção Geral DEVE seguir o layout da imagem do Rodrigo (01/01/2027): cartões com título e explicação à esquerda e chave liga/desliga à direita; o atalho em chips à direita, com um botão Alterar que abre as caixas de seleção e um × que remove o atalho. O atalho continua por seleção (FR-003 da spec 011), e não gravado pelo teclado como o "Gravar" da imagem. Captura: `geral-novo.png`.

## Critérios de Sucesso *(obrigatório)*

- **SC-001**: No Windows do Rodrigo (Free), o anel do Gemini bate com o `/usage` do `agy` (validação do Rodrigo).
- **SC-002**: Cada um dos seis estados tem um teste com uma resposta sintética.
- **SC-003**: Uma leitura do Gemini termina em até 20 s, mesmo se o `agy` deixar um processo filho com a saída aberta; as outras IAs são lidas em seguida.

## Premissas

- O formato de `agy usage --json` foi conferido pelo Rodrigo no PowerShell (02/01/2027); só há amostra do Free, e a janela de 5 horas dos planos pagos segue a pesquisa (PR do t3code).

## Fora de Escopo

- Gemini CLI (contas de empresa e chave de API): não tem comando de leitura da cota.
- Baldes de modelos de terceiros do Antigravity e créditos de IA (`/credits`).
- Muse Code (decisão do Rodrigo, 02/01/2027).
