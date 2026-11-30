import { useCallback, useEffect, useState } from 'react'
import { toAppError } from '../api/errors'
import type { AppError } from '../api/types'

/** Carica dati da una funzione asincrona, con stato di caricamento ed errore. */
export function useAsync<T>(load: () => Promise<T>, deps: unknown[]) {
  const [data, setData] = useState<T | null>(null)
  const [error, setError] = useState<AppError | null>(null)
  const [loading, setLoading] = useState(true)
  const fn = useCallback(load, deps)

  const reload = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      setData(await fn())
    } catch (err) {
      setError(toAppError(err))
    } finally {
      setLoading(false)
    }
  }, [fn])

  useEffect(() => {
    void reload()
  }, [reload])

  return { data, error, loading, reload, setData }
}
