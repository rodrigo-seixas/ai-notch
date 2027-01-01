// Desenho de cada forma nos cartões da Aparência (spec 015, FR-005).
// Decorativo: o nome da forma está no texto do cartão.
import type { Shape } from "../notch/types";

export function ShapeIcon({ shape }: { shape: Shape }) {
  const common = { className: "shape-card__icon", viewBox: "0 0 48 20", "aria-hidden": true, focusable: false } as const;
  switch (shape) {
    case "pill":
      return (
        <svg {...common}>
          <rect x="4" y="4" width="40" height="12" rx="6" />
        </svg>
      );
    case "card":
      return (
        <svg {...common}>
          <rect x="4" y="3" width="40" height="14" rx="3" />
        </svg>
      );
    case "drop":
      return (
        <svg {...common}>
          <path d="M2 2 H46 Q40 2 36 8 Q30 17 24 17 Q18 17 12 8 Q8 2 2 2 Z" />
        </svg>
      );
    case "punch":
      return (
        <svg {...common}>
          <circle cx="24" cy="10" r="6" />
        </svg>
      );
    case "split":
      return (
        <svg {...common}>
          <rect x="4" y="5" width="18" height="10" rx="5" />
          <rect x="26" y="5" width="18" height="10" rx="5" />
        </svg>
      );
    case "liquid":
      return (
        <svg {...common}>
          <path d="M6 10 a6 6 0 0 1 11 -3 Q24 9 31 7 a6 6 0 1 1 0 6 Q24 11 17 13 A6 6 0 0 1 6 10 Z" />
        </svg>
      );
  }
}
