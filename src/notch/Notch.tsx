// A pílula do notch. Toda a aparência vem das variáveis CSS do tema.
import icon from "../../src-tauri/icons/32x32.png";
import "./notch.css";

interface NotchProps {
  label?: string;
}

// Arrastar e redimensionar ficam no App, que conhece a margem (pointer.ts).
export function Notch({ label = "AI Notch" }: NotchProps) {
  return (
    <main className="notch">
      <img className="notch__icon" src={icon} alt="" aria-hidden="true" draggable={false} />
      <span>{label}</span>
    </main>
  );
}
