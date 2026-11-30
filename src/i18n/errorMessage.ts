// Testo per un AppError: il codice tradotto; per i codici generici il testo
// del server (già nella lingua richiesta) dice di più.
import type { TFunction } from 'i18next'
import type { AppError } from '../api/types'

const GENERIC = new Set(['http_error', 'server_error', 'internal', 'unknown', 'invalid_response'])

export function formatWait(t: TFunction, seconds: number): string {
  const secs = Math.max(1, Math.ceil(seconds))
  if (secs < 60) return t('common.seconds', { count: secs })
  return t('common.minutes', { count: Math.ceil(secs / 60) })
}

export function errorMessage(t: TFunction, err: AppError, exists: (key: string) => boolean): string {
  if (GENERIC.has(err.code) && err.detail) return err.detail
  const key = `errors.${err.code}`
  if (!exists(key)) return err.detail || t('errors.unknown')
  if (err.code === 'too_many_attempts') {
    return t(key, { time: formatWait(t, err.retry_after ?? 60) })
  }
  return t(key)
}
