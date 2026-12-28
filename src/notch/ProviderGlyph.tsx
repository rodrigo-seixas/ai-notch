// Símbolo do provedor no centro do anel (spec 005, research.md R8).
// Genérico, sem logotipo: um balão de conversa para o Claude e chaves para o
// Codex. O desenho é do provedor (exceção registrada ao princípio VII); a cor
// vem do texto do tema (`currentColor`) e o tamanho acompanha o anel.
import type { ProviderId } from "./provider";

const PATHS: Record<ProviderId, string> = {
  claude: "M11 11.5h14a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7l-4 3.5v-3.5h-3a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2z",
  codex:
    "M15.5 10.5c-2.5 0-2.5 1.5-2.5 3.5s-0.5 3-2.5 4c2 1 2.5 2 2.5 4s0 3.5 2.5 3.5M20.5 10.5c2.5 0 2.5 1.5 2.5 3.5s0.5 3 2.5 4c-2 1-2.5 2-2.5 4s0 3.5-2.5 3.5",
};

export function ProviderGlyph({ provider }: { provider: ProviderId }) {
  return (
    <path
      className={`ring__glyph ring__glyph--${provider}`}
      d={PATHS[provider]}
      aria-hidden="true"
    />
  );
}
