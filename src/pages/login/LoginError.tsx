import { useTranslation } from 'react-i18next'
import { api } from '../../api/commands'
import type { AppError } from '../../api/types'
import ErrorNotice from '../../components/ErrorNotice'
import { formatWait } from '../../i18n/errorMessage'

interface Props {
  error: AppError
  waitLeft: number
  onRetry: () => void
  busy: boolean
}

/** Errori di accesso con un'azione dedicata. */
export default function LoginError({ error, waitLeft, onRetry, busy }: Props) {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const open = (page: Parameters<typeof api.openServerPage>[0], vaiA?: string | null) =>
    void api.openServerPage(page, lang, vaiA).catch(() => {})

  switch (error.code) {
    case 'otp_not_configured':
      return (
        <ErrorNotice error={error}>
          <p className="hint">{t('auth.setup_2fa_hint')}</p>
          <button type="button" className="btn btn-primary" onClick={() => open('setup_2fa')}>
            {t('auth.setup_2fa_open')}
          </button>
          <button type="button" className="btn btn-outline" onClick={onRetry} disabled={busy}>
            {t('auth.setup_2fa_retry')}
          </button>
        </ErrorNotice>
      )
    case 'account_in_attesa':
      return (
        <ErrorNotice error={error}>
          {error.vai_a && (
            <button type="button" className="btn btn-outline" onClick={() => open('redirect', error.vai_a)}>
              {t('auth.open_page')}
            </button>
          )}
        </ErrorNotice>
      )
    case 'access_mode_restricted':
      return (
        <ErrorNotice error={error}>
          <button type="button" className="btn btn-outline" onClick={() => open('panel')}>
            {t('auth.open_panel')}
          </button>
        </ErrorNotice>
      )
    case 'too_many_attempts':
      return (
        <ErrorNotice error={error}>
          {waitLeft > 0 && <p className="hint" aria-live="off">{t('auth.lockout', { time: formatWait(t, waitLeft) })}</p>}
        </ErrorNotice>
      )
    default:
      return <ErrorNotice error={error} />
  }
}
