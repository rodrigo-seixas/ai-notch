// Busca o estado do notch no Rust e aplica o tema como variáveis CSS. O tamanho
// da janela e da pílula chega pronto: o frontend não recalcula medidas.
import { useEffect, useRef, useState } from "react";
import type { PointerEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Notch } from "./notch/Notch";
import { ResizeSession, classifyPress, isDrag } from "./notch/pointer";
import { applyCssVars, themeToCss } from "./notch/themeToCss";
import type { NotchState } from "./notch/types";

const STATE_CHANGED = "notch://state-changed";

interface Press {
  x: number;
  y: number;
}

function App() {
  const [state, setState] = useState<NotchState | null>(null);
  const press = useRef<Press | null>(null);
  const [overEdge, setOverEdge] = useState(false);
  const resize = useRef<ResizeSession | null>(null);

  useEffect(() => {
    const apply = (next: NotchState) => {
      applyCssVars(themeToCss(next));
      setState(next);
    };
    invoke<NotchState>("get_notch_state")
      .then(apply)
      // Sem estado não há como desenhar a pílula: esconde a janela para ela
      // não virar uma área invisível que segura os cliques. A bandeja segue.
      .catch(() => void getCurrentWindow().hide());
    const unlisten = listen<NotchState>(STATE_CHANGED, (event) => apply(event.payload));
    return () => void unlisten.then((stop) => stop());
  }, []);

  if (!state) {
    return null;
  }

  const setScale = (scale: number, commit: boolean) =>
    void invoke("set_scale", { scale, commit });

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    if (classifyPress(event.clientX, state.pill) === "resize") {
      // O centro da janela, em coordenadas de tela, não muda ao redimensionar.
      const center = {
        x: event.screenX - event.clientX + state.windowSize.width / 2,
        y: event.screenY - event.clientY + state.windowSize.height / 2,
      };
      resize.current = new ResizeSession(
        center,
        { x: event.screenX, y: event.screenY },
        state.pill.width / 2,
        state.scale,
        setScale,
      );
      event.currentTarget.setPointerCapture(event.pointerId);
    } else {
      press.current = { x: event.screenX, y: event.screenY };
    }
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (!resize.current && !press.current) {
      // Cursor de redimensionar só nas pontas (FR-023).
      setOverEdge(classifyPress(event.clientX, state.pill) === "resize");
    }
    if (resize.current) {
      resize.current.move({ x: event.screenX, y: event.screenY });
    } else if (press.current) {
      const dx = event.screenX - press.current.x;
      const dy = event.screenY - press.current.y;
      if (isDrag(dx, dy)) {
        press.current = null;
        void getCurrentWindow().startDragging();
      }
    }
  };

  // Soltar, cancelar ou perder a captura (janela escondida, troca de foco)
  // termina o redimensionar com commit, para a escala não ficar provisória.
  const finish = (event: PointerEvent<HTMLDivElement>) => {
    press.current = null;
    if (resize.current) {
      resize.current.end();
      resize.current = null;
      if (event.currentTarget.hasPointerCapture(event.pointerId)) {
        event.currentTarget.releasePointerCapture(event.pointerId);
      }
    }
  };

  return (
    <div
      className={overEdge ? "notch-frame notch-frame--edge" : "notch-frame"}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={finish}
      onPointerCancel={finish}
      onLostPointerCapture={finish}
      onPointerLeave={() => setOverEdge(false)}
    >
      <Notch />
    </div>
  );
}

export default App;
