// Protótipo da fase 2 da spec 002 (gate de memória): uma pílula estática e
// arrastável. Os valores visuais abaixo são provisórios e saem na história 4,
// quando toda a aparência passa a vir do tema (princípio VII).
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./prototype.css";

function App() {
  const onPointerDown = (event: React.PointerEvent) => {
    if (event.button === 0) {
      void getCurrentWindow().startDragging();
    }
  };

  return (
    <main className="prototype-pill" onPointerDown={onPointerDown}>
      AI Notch
    </main>
  );
}

export default App;
