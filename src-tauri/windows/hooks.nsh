; Ganchos do instalador NSIS (spec 003, FR-018; research.md R8).
;
; O modelo do Tauri para na tela "Instalação concluída" esperando "Próximo".
; Com SetAutoClose true no fim da cópia, o instalador avança sozinho para a
; tela final. Se a instalação falhar (Abort), o NSIS não avança e a tela de
; detalhes continua aberta para o usuário ver o erro.
!macro NSIS_HOOK_POSTINSTALL
  SetAutoClose true
!macroend
