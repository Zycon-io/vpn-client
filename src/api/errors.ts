// Normalizza qualunque errore (comando Tauri, eccezione JS) in AppError.
import type { AppError } from './types'

export function isAppError(value: unknown): value is AppError {
  return typeof value === 'object' && value !== null && typeof (value as AppError).code === 'string'
}

export function toAppError(err: unknown): AppError {
  if (isAppError(err)) {
    return {
      code: err.code,
      detail: err.detail ?? null,
      status: err.status ?? null,
      vai_a: err.vai_a ?? null,
      retry_after: err.retry_after ?? null,
    }
  }
  const detail = err instanceof Error ? err.message : typeof err === 'string' ? err : null
  return { code: 'internal', detail, status: null, vai_a: null, retry_after: null }
}

export function appError(code: string, extra: Partial<AppError> = {}): AppError {
  return { code, detail: null, status: null, vai_a: null, retry_after: null, ...extra }
}
