---
name: "AGENTFLOW — Apple-Inspired Clean Design System"
description: "Light-first, ultra-clean, Apple-inspired design system for AGENTFLOW, combining pearl-silver surfaces, crisp Inter typography, generous whitespace, and Apple System Blue interaction cues."
---

## Overview

AGENTFLOW is an installable, open-source personal AI agent ecosystem that understands goals, plans multi-step tasks, requests contextual permissions, and executes real operations across authorized devices. Its visual identity draws inspiration from Apple macOS and modern human-interface craft: airy pearl-silver and pure white surfaces, deep charcoal ink, generous editorial whitespace, and Apple System Blue (`#0071E3` / `#0059B5`) reserved strictly for primary actions and active states.

The interface avoids harsh dark boxes, neon glows, and visual clutter. Hierarchy is communicated through tonal surface contrast, soft ambient elevation, and disciplined typographic scale in Brazilian Portuguese (`pt-BR`).

## Colors

The palette uses a light-first Apple-inspired neutral hierarchy: pure white (`#FFFFFF`) elevated cards resting on pearl-silver (`#F5F5F7`) and alabaster (`#FBFBFD`) canvases, paired with deep charcoal (`#1D1D1F`) primary ink and slate (`#6E6E73`) secondary text. Apple Blue (`#0059B5` / `#0071E3`) anchors interactive controls, while restrained indigo (`#4F46E5`) signals AI planning and contextual memory.

```yaml
colors:
  primary: "#0059B5"
  on-primary: "#FFFFFF"
  primary-container: "#0071E3"
  on-primary-container: "#FFFFFF"
  secondary: "#465E8B"
  on-secondary: "#FFFFFF"
  secondary-container: "#E8F0FE"
  on-secondary-container: "#1D4ED8"
  tertiary: "#9B3F00"
  on-tertiary: "#FFFFFF"
  tertiary-container: "#FFF3EB"
  on-tertiary-container: "#9B3F00"
  violet-accent: "#4F46E5"
  on-violet-accent: "#FFFFFF"
  success: "#1D8A4E"
  on-success: "#0A0A0A"
  success-container: "#E6F6EC"
  on-success-container: "#0D5C31"
  warning: "#B45309"
  on-warning: "#FFFFFF"
  warning-container: "#FEF3C7"
  on-warning-container: "#78350F"
  error: "#C92A2A"
  on-error: "#FFFFFF"
  error-container: "#FEE2E2"
  on-error-container: "#991B1B"
  background: "#FBFBFD"
  on-background: "#1D1D1F"
  surface: "#FBFBFD"
  surface-dim: "#EBEBF0"
  surface-bright: "#FFFFFF"
  surface-container-lowest: "#FFFFFF"
  surface-container-low: "#F5F5F7"
  surface-container: "#EFEFF4"
  surface-container-high: "#E5E5EA"
  surface-container-highest: "#D8D8DF"
  on-surface: "#1D1D1F"
  surface-variant: "#E5E5EA"
  on-surface-variant: "#66666B"
  outline: "#86868B"
  outline-variant: "#D2D2D7"
  inverse-surface: "#1D1D1F"
  inverse-on-surface: "#F5F5F7"
  inverse-primary: "#60A5FA"
  shadow: "#000000"
  scrim: "#000000"
```

## Typography

AGENTFLOW uses **Inter** (the Google Fonts counterpart to Apple's SF Pro Display and SF Pro Text) for clean, authoritative headlines and effortless UI legibility, paired with **JetBrains Mono** for file paths, tool identifiers, and `tabular-nums` timestamps.

```yaml
typography:
  display-lg:
    fontFamily: "Inter"
    fontSize: 56px
    fontWeight: 700
    lineHeight: 62px
    letterSpacing: -1.5px
  display-lg-mobile:
    fontFamily: "Inter"
    fontSize: 32px
    fontWeight: 700
    lineHeight: 38px
    letterSpacing: -0.75px
  display-md:
    fontFamily: "Inter"
    fontSize: 40px
    fontWeight: 600
    lineHeight: 46px
    letterSpacing: -1px
  display-md-mobile:
    fontFamily: "Inter"
    fontSize: 28px
    fontWeight: 600
    lineHeight: 34px
    letterSpacing: -0.5px
  headline-lg:
    fontFamily: "Inter"
    fontSize: 32px
    fontWeight: 600
    lineHeight: 38px
    letterSpacing: -0.6px
  headline-md:
    fontFamily: "Inter"
    fontSize: 24px
    fontWeight: 600
    lineHeight: 30px
    letterSpacing: -0.35px
  headline-sm:
    fontFamily: "Inter"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 26px
    letterSpacing: -0.2px
  title-lg:
    fontFamily: "Inter"
    fontSize: 18px
    fontWeight: 600
    lineHeight: 24px
    letterSpacing: -0.15px
  title-md:
    fontFamily: "Inter"
    fontSize: 16px
    fontWeight: 500
    lineHeight: 22px
    letterSpacing: -0.1px
  title-sm:
    fontFamily: "Inter"
    fontSize: 14px
    fontWeight: 500
    lineHeight: 20px
    letterSpacing: 0px
  body-lg:
    fontFamily: "Inter"
    fontSize: 17px
    fontWeight: 400
    lineHeight: 26px
    letterSpacing: -0.1px
  body-md:
    fontFamily: "Inter"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 21px
    letterSpacing: 0px
  body-sm:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0px
  label-lg:
    fontFamily: "Inter"
    fontSize: 14px
    fontWeight: 500
    lineHeight: 20px
    letterSpacing: 0px
  label-md:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0.1px
  label-sm:
    fontFamily: "Inter"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0.15px
  mono-md:
    fontFamily: "JetBrains Mono"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 20px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "JetBrains Mono"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    letterSpacing: 0px
```

## Layout & Spacing

Desktop screens follow a clean, airy 12-column grid with generous whitespace. The public landing page uses a 1120px–1200px editorial container with `64px` vertical section breathing room. The desktop app pairs a `240px` pearl-silver sidebar (`#F5F5F7`) with a pure white (`#FFFFFF`) main canvas and a `28px` native status bar.

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 16px
  gutter-lg: 24px
  gutter-xl: 32px
  section: 56px
  page-margin: 24px
```

## Elevation & Depth

Depth is conveyed through **soft tonal layering** (`#F5F5F7` canvas behind `#FFFFFF` cards), ultra-subtle `1px` hairline dividers (`#D2D2D7` at low opacity), and diffused ambient shadows on floating macOS-style preview windows and modals. Avoid heavy borders and dark boxes.

## Shapes

Smooth, Apple-inspired continuous-feel radii: `6px` (`sm`) for badges and tags, `10px` (`DEFAULT`) for buttons and inputs, `14px` (`md`) for bento cards, `18px` (`lg`) for desktop window frames and modals, and `9999px` (`full`) for pill CTAs on the landing page.

```yaml
rounded:
  sm: 6px
  DEFAULT: 10px
  md: 14px
  lg: 18px
  xl: 24px
  full: 9999px
```

## Motion & Micro-interaction

Motion is fluid, natural, and understated. Interactive controls respond in `120ms`, while panels and sheets enter in `240ms` with a smooth Apple-style ease-out curve.

```yaml
motion:
  state-change:
    duration: 120ms
    delay: 0ms
    timingFunction: ease-out
  surface-enter:
    duration: 240ms
    delay: 0ms
    timingFunction: cubic-bezier(0.22, 1, 0.36, 1)
  surface-exit:
    duration: 160ms
    delay: 0ms
    timingFunction: cubic-bezier(0.4, 0, 1, 1)
```

## Voice & Content Strategy

- **Tone of voice:** Calm, clear, human, and trustworthy—explaining every action in plain Brazilian Portuguese (`pt-BR`).
- **Capitalisation:** Sentence case across all headings, menus, and buttons.
- **Action labels:** Clear verb + outcome ("Baixar AGENTFLOW", "Aprovar ação", "Executar agora").
- **Numbers & dates:** `tabular-nums`, 24-hour time (`14:32:08`), and Brazilian date format (`12/12/2026`).

## Components

- `components/button.html` — `button-primary`, `button-secondary`, `button-tertiary`, `button-destructive`, `button-primary-disabled`, `button-icon`, `button-with-icon`
- `components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- `components/badge.html` — `badge-numeric`, `badge-status`, `badge-success`, `badge-warning`, `badge-error`, `badge-dot`
- `components/input-field.html` — `input-field-text`, `input-field-icon`
- `components/table.html` — `table-standard`
