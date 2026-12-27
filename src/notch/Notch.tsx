// A pílula do notch. Toda a aparência vem das variáveis CSS do tema.
import type { PointerEvent } from "react";
import icon from "../../src-tauri/icons/32x32.png";
import "./notch.css";

interface NotchProps {
  label?: string;
  onDragStart?: () => void;
}

export function Notch({ label = "AI Notch", onDragStart }: NotchProps) {
  const onPointerDown = (event: PointerEvent) => {
    if (event.button === 0) {
      onDragStart?.();
    }
  };

  return (
    <main className="notch" onPointerDown={onPointerDown}>
      <img className="notch__icon" src={icon} alt="" aria-hidden="true" draggable={false} />
      <span>{label}</span>
    </main>
  );
}
