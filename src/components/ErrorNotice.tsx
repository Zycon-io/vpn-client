import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import type { AppError } from '../api/types'
import { useErrorText } from '../hooks/useErrorText'

interface Props {
  error: AppError
  children?: ReactNode
}

/** Errore annunciato subito (role=alert), con il testo del server fra i dettagli. */
export default function ErrorNotice({ error, children }: Props) {
  const { t } = useTranslation()
  const text = useErrorText()
  const message = text(error)
  const extra = error.detail && error.detail !== message ? error.detail : null
  return (
    <div className="notice notice-error" role="alert">
      <p>{message}</p>
      {extra && (
        <details>
          <summary>{t('common.details')}</summary>
          <p className="mono">{extra}</p>
        </details>
      )}
      {children && <div className="notice-actions">{children}</div>}
    </div>
  )
}
