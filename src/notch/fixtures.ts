// Estado de exemplo para os testes: o tema padrão de contracts/theme-format.md.
import type { NotchState } from "./types";

export const defaultState: NotchState = {
  theme: {
    formatVersion: 1,
    id: "padrao",
    name: "Padrão",
    shape: "pill",
    size: { width: 200, height: 36 },
    cornerRadius: 18,
    colors: { background: "#111111F2", text: "#F5F5F5", border: "#FFFFFF1A" },
    borderWidth: 1,
    shadow: { x: 0, y: 2, blur: 8, color: "#00000059" },
    font: { family: "Segoe UI Variable", size: 13, weight: 600 },
    opacity: 1,
    showIcon: true,
  },
  scale: 1,
  windowSize: { width: 220, height: 56 },
  pill: { x: 10, y: 10, width: 200, height: 36, radius: 18 },
  margin: 10,
};
