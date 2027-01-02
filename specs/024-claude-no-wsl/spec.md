# Spec 024: Achar o Claude Code instalado no WSL

**Entrada**: issue [#51](https://github.com/rodrigo-seixas/ai-notch/issues/51), da versão 1.1.0. Um amigo do Rodrigo usa o Claude Code no WSL e precisou definir `CLAUDE_CONFIG_DIR` para o app achar o login.

## Pesquisa

- No Linux, o Claude Code guarda o login em `~/.claude/.credentials.json`, com o mesmo formato do Windows ([documentação de autenticação](https://code.claude.com/docs/en/authentication.md)).
- `wsl --list --running --quiet` lista só as distribuições que estão rodando ([comandos do WSL](https://learn.microsoft.com/en-us/windows/wsl/basic-commands)). O `wsl.exe` responde em UTF-16; `WSL_UTF8=1` pede UTF-8 a partir da 0.64.0 ([WSL #4607](https://github.com/microsoft/WSL/issues/4607)).

## Requisitos Funcionais

- **FR-001**: O login do Windows vem sempre primeiro. O app só procura no WSL sem nenhum login no Windows e sem `CLAUDE_CONFIG_DIR` definido.
- **FR-002**: O app NUNCA DEVE ligar uma distribuição parada: só olha as que já estão rodando.
- **FR-003**: O login do WSL é só leitura, com as mesmas regras do Windows (princípio I): token só para o endpoint oficial, nunca em log ou na tela.
- **FR-004**: Com o acesso vencido, o app DEVE pedir ao Claude Code da distribuição que o renove, com o mesmo comando e a mesma espera da spec 020, numa pasta própria dentro do `HOME` (`~/.cache/ai-notch/claude-renew`).
- **FR-005**: Se a distribuição parar depois de lida, a última leitura continua no notch como dado antigo.
- **FR-006**: Sem login encontrado, a procura se repete no máximo a cada 5 minutos. Num computador sem WSL, nenhum programa é aberto.
- **FR-008**: Uma pasta do WSL que não responde em 10 segundos conta como falha e não trava a leitura das outras IAs.
- **FR-007**: O nome da distribuição e o `HOME` são conferidos antes de virar argumento ou caminho.

## Limites conhecidos

- Ao abrir o AI Notch com o WSL desligado, o Claude aparece como não conectado até o WSL ligar (procura a cada 5 minutos).
- Uma pasta trocada dentro do Linux (`CLAUDE_CONFIG_DIR` no `.bashrc`) não é detectada: nesse caso, continua valendo definir a variável no Windows.
- A renovação abre o `bash`. Um `claude` que só está no PATH do zsh não é achado, e o acesso vencido espera o usuário abrir o Claude Code.
- As outras IAs instaladas só no WSL continuam fora.

## Critérios de Sucesso

- **SC-001**: Testes com um `wsl.exe` de mentira cobrem: achar o login, distribuição parada, espera entre procuras e nomes inválidos.
- **SC-002**: Num computador com o Claude Code só no WSL, o anel aparece sem definir `CLAUDE_CONFIG_DIR` (validação do amigo do Rodrigo; o Rodrigo usa o Claude Code no Windows).
