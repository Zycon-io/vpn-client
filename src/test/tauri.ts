// Tauri finto: ogni comando risponde con un gestore registrato dal test.
import { vi } from 'vitest'

type Handler = (args: Record<string, unknown>) => unknown
const handlers = new Map<string, Handler>()
const listeners = new Map<string, ((e: { payload: unknown }) => void)[]>()
export const calls: { cmd: string; args: Record<string, unknown> }[] = []

export function resetTauri() {
  handlers.clear()
  listeners.clear()
  calls.length = 0
}

/** Risposta (o funzione) per un comando. Un oggetto con `code` diventa un errore. */
export function onCommand(cmd: string, reply: unknown | Handler) {
  handlers.set(cmd, typeof reply === 'function' ? (reply as Handler) : () => reply)
}

export function fail(code: string, extra: Record<string, unknown> = {}) {
  return () => {
    throw { code, detail: null, status: null, vai_a: null, retry_after: null, ...extra }
  }
}

export function emit(name: string, payload: unknown) {
  for (const l of listeners.get(name) ?? []) l({ payload })
}

export const coreModule = {
  invoke: vi.fn(async (cmd: string, args: Record<string, unknown> = {}) => {
    calls.push({ cmd, args })
    const h = handlers.get(cmd)
    if (!h) throw { code: 'not_mocked', detail: cmd, status: null, vai_a: null, retry_after: null }
    return h(args)
  }),
}

export const eventModule = {
  listen: vi.fn(async (name: string, cb: (e: { payload: unknown }) => void) => {
    listeners.set(name, [...(listeners.get(name) ?? []), cb])
    return () => listeners.set(name, (listeners.get(name) ?? []).filter((x) => x !== cb))
  }),
}
