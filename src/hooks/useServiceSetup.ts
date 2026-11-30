import { useCallback, useEffect, useRef, useState } from 'react'
import { api } from '../api/commands'
import { toAppError } from '../api/errors'
import type { AppError, ServiceStatus } from '../api/types'

export type ServiceBusy = 'installing' | 'uninstalling' | 'relaunching' | null

/** Stato del servizio zycon-vpnd e azioni (installa/aggiorna, disinstalla, riapri l’app). */
export function useServiceSetup(onReady?: () => void) {
  const [status, setStatus] = useState<ServiceStatus | null>(null)
  const [busy, setBusy] = useState<ServiceBusy>(null)
  const [error, setError] = useState<AppError | null>(null)
  // In un ref: chi chiama può passare una funzione nuova a ogni render senza ricaricare.
  const ready = useRef(onReady)
  ready.current = onReady

  const apply = useCallback((s: ServiceStatus) => {
    setStatus(s)
    if (s.state === 'ready') ready.current?.()
  }, [])

  const refresh = useCallback(async () => {
    try {
      apply(await api.serviceStatus())
    } catch (err) {
      setError(toAppError(err))
    }
  }, [apply])

  useEffect(() => { void refresh() }, [refresh])

  const run = useCallback(async (what: Exclude<ServiceBusy, null>, fn: () => Promise<ServiceStatus | void>) => {
    setBusy(what)
    setError(null)
    try {
      const s = await fn()
      if (s) apply(s)
    } catch (err) {
      setError(toAppError(err))
    } finally {
      setBusy(null)
    }
  }, [apply])

  return {
    status, busy, error, refresh,
    install: () => run('installing', api.installService),
    uninstall: () => run('uninstalling', api.uninstallService),
    relaunch: () => run('relaunching', api.relaunchForService),
  }
}
