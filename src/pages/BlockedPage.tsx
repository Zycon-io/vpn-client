import { useTranslation } from 'react-i18next'
import type { AppError } from '../api/types'
import ErrorNotice from '../components/ErrorNotice'

interface Props {
  title: string
  error: AppError
  onRetry: () => void
  onLogout?: () => void
  logoutLabel?: string
}

/** Schermata d'errore a tutta pagina (server o servizio non raggiungibili). */
export default function BlockedPage({ title, error, onRetry, onLogout, logoutLabel }: Props) {
  const { t } = useTranslation()
  return (
    <main className="login" aria-labelledby="blocked-title">
      <div className="login-card stack">
        <h1 id="blocked-title">{title}</h1>
        <ErrorNotice error={error}>
          <button type="button" className="btn btn-primary" onClick={onRetry}>{t('common.retry')}</button>
          {onLogout && <button type="button" className="btn btn-outline" onClick={onLogout}>{logoutLabel ?? t('auth.go_login')}</button>}
        </ErrorNotice>
      </div>
    </main>
  )
}
