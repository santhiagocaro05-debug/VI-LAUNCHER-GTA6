---
name: VI LAUNCHER
description: Instalador y lanzador de VIctory xmem, con el lenguaje amable del instalador del recompilador en los colores de VIctory.
colors:
  ground: "#0a0610"
  glass: "rgba(255,255,255,0.08)"
  glass-stroke: "rgba(255,255,255,0.15)"
  glass-top-edge: "rgba(255,255,255,0.18)"
  hairline: "rgba(255,255,255,0.09)"
  popup: "#1a1222"
  text: "#f7f0f4"
  text-dim: "#ccbfcc"
  text-faint: "#ab9fb0"
  glow-ocean: "#4c5fca"
  glow-violet: "#813dbb"
  glow-magenta: "#cc46a0"
  glow-sunset: "#ff885f"
  accent-coral: "#f76685"
  accent-coral-hover: "#ff86a0"
  accent-coral-down: "#e05270"
  on-accent: "#2a0812"
  ok: "#7fe3c4"
  warn: "#ffa948"
  fail: "#ff5a4e"
typography:
  display:
    fontFamily: "Geist SemiBold"
    fontSize: "28px"
    fontWeight: 600
  headline:
    fontFamily: "Geist SemiBold"
    fontSize: "26px"
    fontWeight: 600
  title:
    fontFamily: "Geist Medium"
    fontSize: "17px"
    fontWeight: 500
  body:
    fontFamily: "Geist"
    fontSize: "15px"
    fontWeight: 400
  label:
    fontFamily: "Geist"
    fontSize: "13px"
    fontWeight: 400
  data:
    fontFamily: "Geist Mono"
    fontSize: "12.5px"
    fontWeight: 400
rounded:
  sm: "12px"
  panel: "22px"
  pill: "9999px"
spacing:
  row-gap: "10px"
  panel: "24px"
  panel-hero: "32px"
components:
  button-primary:
    backgroundColor: "{colors.accent-coral}"
    textColor: "{colors.on-accent}"
    typography: "{typography.body}"
    rounded: "{rounded.pill}"
    padding: "8px 16px"
    height: "40px"
  button-primary-hover:
    backgroundColor: "{colors.accent-coral-hover}"
  button-primary-big:
    backgroundColor: "{colors.accent-coral}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.pill}"
    padding: "8px 30px"
    height: "54px"
  button-quiet:
    backgroundColor: "{colors.glass}"
    textColor: "{colors.text}"
    rounded: "{rounded.pill}"
    padding: "8px 16px"
    height: "40px"
  button-danger:
    textColor: "{colors.fail}"
    rounded: "{rounded.pill}"
    padding: "8px 16px"
    height: "40px"
  chip:
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "4px 11px"
  panel:
    backgroundColor: "{colors.glass}"
    rounded: "{rounded.panel}"
    padding: "24px"
  switch:
    backgroundColor: "{colors.accent-coral}"
    rounded: "{rounded.pill}"
    width: "40px"
    height: "22px"
  progress-bar:
    backgroundColor: "{colors.accent-coral}"
    rounded: "5px"
    height: "10px"
---

# Design System: VI LAUNCHER

<!-- impeccable:design-map -->
Name: VI LAUNCHER
Colors: primary: accent-coral #f76685; secondary: glow-violet #813dbb; tertiary: glow-magenta #cc46a0; neutral: ground #0a0610; semantic: ok #7fe3c4; secondary: glow-ocean #4c5fca (+5 more in the sidecar)
Fonts: Geist SemiBold (display, headline); Geist Medium (title); Geist (body, label); Geist Mono (data)
Spacing: row-gap 10px, panel 24px, panel-hero 32px
Radius: sm 12px, panel 22px, pill 9999px
North Star: "El atardecer que dice el estado"
Rules:
- The Live Glow Rule. Los brillos siempre reflejan `App::mood()`; nunca son
- The One Coral Rule. Una sola píldora coral por pantalla.
- The No-Kicker Rule. Nada de etiquetas pequeñas encima de un título.
- The Mono Means Machine Rule. Geist Mono solo para lo que escribió una
- The Own Scroll Rule. Cada zona desplazable tiene su propio identificador:
- The Wrap, Don't Overlap Rule. Una cabecera con acciones a la derecha pasa
- The No Nested Glass Rule. Nunca un panel de vidrio dentro de otro.
Elevation:
- Aviso (desplazamiento 8 px, desenfoque 22 px, negro al 63 %): avisos
Don't:
- Don't usar mascota.
- Don't anidar paneles de vidrio.
- Don't usar franjas de color en un solo lado.
- Don't usar casillas de verificación; usa interruptores.
- Don't poner más de una píldora coral por pantalla.
Do:
- Do explicar estados y errores en palabras simples; los detalles técnicos
- Do usar enlaces de texto para acciones secundarias («Ajustes de imagen ·
- Do pasar las acciones de una cabecera a una segunda fila cuando no
Full: .impeccable/design-full.md (read a section when you need its detail)
