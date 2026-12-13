/**
 * Tokens do design system AGENTFLOW em TypeScript.
 * A fonte visual é o conceito aprovado na Fase 0 (Stitch); os valores de
 * runtime vivem em tokens.css e são espelhados aqui para uso programático.
 */
export const tokens = {
  color: {
    primary: "#0059b5",
    primaryContainer: "#0071e3",
    violet: "#4f46e5",
    success: "#1d8a4e",
    warning: "#b45309",
    error: "#c92a2a",
    background: "#fbfbfd",
    surface: "#ffffff",
    surfaceMuted: "#f5f5f7",
    text: "#1d1d1f",
    textMuted: "#6e6e73",
    border: "#d2d2d7",
  },
  radius: { sm: 6, base: 10, md: 14, lg: 18, full: 9999 },
  space: { xs: 4, sm: 8, md: 16, lg: 24, xl: 32 },
  font: {
    sans: "Inter, -apple-system, 'Segoe UI', sans-serif",
    mono: "'JetBrains Mono', ui-monospace, monospace",
  },
} as const;

export type Tokens = typeof tokens;
