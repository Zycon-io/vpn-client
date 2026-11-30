// L'interfaccia non si ingrandisce mai: stessa guardia su Linux, Windows e macOS.
// Blocca i gesti di zoom che arrivano alla pagina come eventi annullabili:
// - Ctrl/Cmd + rotella (Chromium/WebView2 manda così anche il pinch del touchpad);
// - Ctrl/Cmd + «+», «-», «=», «0» (anche sul tastierino);
// - gesturestart/gesturechange/gestureend (pinch del trackpad in WebKit su macOS).
// Il pinch di WebKitGTK non arriva alla pagina: lo spegne src-tauri/src/no_zoom.rs.
// Per riabilitare lo zoom basta non chiamare `lockZoom` in main.tsx.

const ZOOM_KEYS = new Set(['+', '-', '=', '_', '0'])
const ZOOM_CODES = new Set(['NumpadAdd', 'NumpadSubtract', 'Numpad0', 'Equal', 'Minus', 'Digit0'])
const GESTURES = ['gesturestart', 'gesturechange', 'gestureend'] as const

/** Vero se il tasto, con Ctrl o Cmd, cambierebbe lo zoom. */
export function isZoomKey(e: KeyboardEvent): boolean {
  return (e.ctrlKey || e.metaKey) && (ZOOM_KEYS.has(e.key) || ZOOM_CODES.has(e.code))
}

function onWheel(e: WheelEvent) {
  if (e.ctrlKey || e.metaKey) e.preventDefault()
}

function onKey(e: KeyboardEvent) {
  if (isZoomKey(e)) e.preventDefault()
}

function onGesture(e: Event) {
  e.preventDefault()
}

/** Installa la guardia su `target`; restituisce la funzione che la toglie. */
export function lockZoom(target: Window = window): () => void {
  // `passive: false`: sui listener di window la rotella è passiva per default
  // in Chromium e preventDefault verrebbe ignorato.
  const active = { passive: false, capture: true }
  target.addEventListener('wheel', onWheel, active)
  target.addEventListener('keydown', onKey, { capture: true })
  for (const g of GESTURES) target.addEventListener(g, onGesture, active)
  return () => {
    target.removeEventListener('wheel', onWheel, { capture: true })
    target.removeEventListener('keydown', onKey, { capture: true })
    for (const g of GESTURES) target.removeEventListener(g, onGesture, { capture: true })
  }
}
