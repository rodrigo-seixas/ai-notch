// Ícone oficial da IA (spec 010, FR-008), decorativo: o nome vai no rótulo
// acessível de quem o usa. Dá para pôr dentro de outro SVG (x, y, tamanho).
import { useId } from "react";
import type { ProviderId } from "./provider";
import { CODEX_GRADIENT, PROVIDER_LOGOS } from "./providerLogos";

interface ProviderLogoProps {
  provider: ProviderId;
  x?: number;
  y?: number;
  size?: number | string;
  className?: string;
}

export function ProviderLogo({ provider, x, y, size, className }: ProviderLogoProps) {
  // Só letras e números: o id vai dentro de url(#...).
  const gradientId = `logo-grad-${useId().replace(/[^a-zA-Z0-9]/g, "")}`;
  const logo = PROVIDER_LOGOS[provider];
  const fill = logo.fill === "gradient" ? `url(#${gradientId})` : logo.fill;
  return (
    <svg
      className={`provider-logo provider-logo--${provider}${className ? ` ${className}` : ""}`}
      viewBox="0 0 24 24"
      x={x}
      y={y}
      width={size}
      height={size}
      aria-hidden="true"
      focusable="false"
      data-logo={provider}
    >
      {logo.fill === "gradient" && (
        <defs>
          <linearGradient id={gradientId} gradientUnits="userSpaceOnUse" x1="12" x2="12" y1="0" y2="24">
            <stop stopColor={CODEX_GRADIENT[0]} />
            <stop offset=".5" stopColor={CODEX_GRADIENT[1]} />
            <stop offset="1" stopColor={CODEX_GRADIENT[2]} />
          </linearGradient>
        </defs>
      )}
      {logo.paths.map((d) => (
        <path key={d.slice(0, 24)} d={d} fill={fill} fillRule={logo.evenOdd ? "evenodd" : undefined} />
      ))}
    </svg>
  );
}
