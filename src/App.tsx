// Busca o estado do notch no Rust e aplica o tema como variáveis CSS. O tamanho
// da janela e da pílula chega pronto: o frontend não recalcula medidas.
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Notch } from "./notch/Notch";
import { applyCssVars, themeToCss } from "./notch/themeToCss";
import type { NotchState } from "./notch/types";

function App() {
  const [ready, setReady] = useState(false);

  useEffect(() => {
    invoke<NotchState>("get_notch_state")
      .then((state) => {
        applyCssVars(themeToCss(state));
        setReady(true);
      })
      // Sem estado não há como desenhar a pílula: esconde a janela para ela
      // não virar uma área invisível que segura os cliques. A bandeja segue.
      .catch(() => void getCurrentWindow().hide());
  }, []);

  if (!ready) {
    return null;
  }
  return <Notch onDragStart={() => void getCurrentWindow().startDragging()} />;
}

export default App;
