// Eventi dal lato Rust (vedi src-tauri/src/events.rs).
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { AppError, UpdateProgress, VpnSnapshot } from './types'

type Handler<T> = (payload: T) => void

function subscribe<T>(name: string, handler: Handler<T>): () => void {
  let unlisten: UnlistenFn | null = null
  let cancelled = false
  listen<T>(name, (event) => handler(event.payload))
    .then((fn) => {
      if (cancelled) fn()
      else unlisten = fn
    })
    .catch(() => {})
  return () => {
    cancelled = true
    unlisten?.()
  }
}

export const onVpnState = (h: Handler<VpnSnapshot>) => subscribe('vpn-state', h)
export const onSessionExpired = (h: Handler<AppError>) => subscribe('session-expired', h)
export const onVpnError = (h: Handler<AppError>) => subscribe('vpn-error', h)
export const onUpdateProgress = (h: Handler<UpdateProgress>) => subscribe('update-progress', h)
