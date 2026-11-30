import { useCallback } from 'react'
import { useTranslation } from 'react-i18next'
import type { AppError } from '../api/types'
import { errorMessage } from '../i18n/errorMessage'

/** Funzione che traduce un AppError nel messaggio da mostrare. */
export function useErrorText() {
  const { t, i18n } = useTranslation()
  return useCallback((err: AppError) => errorMessage(t, err, (k) => i18n.exists(k)), [t, i18n])
}
