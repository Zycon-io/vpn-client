import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../../api/commands'
import type { ProvidersInfo } from '../../api/types'

interface Props {
  disabled: boolean
  waiting: string | null
  onStart: (provider: 'google' | 'microsoft') => void
  onCancel: () => void
}

/** Pulsanti dei provider attivi sul server (entrambi se il server non lo dice). */
export default function OAuthButtons({ disabled, waiting, onStart, onCancel }: Props) {
  const { t } = useTranslation()
  const [providers, setProviders] = useState<ProvidersInfo>({ google: true, microsoft: true, known: false })
  useEffect(() => {
    let alive = true
    api.providers().then((p) => alive && setProviders(p)).catch(() => {})
    return () => { alive = false }
  }, [])

  if (waiting) {
    return (
      <div className="notice" role="status">
        <p><strong>{t('auth.oauth_waiting')}</strong></p>
        <p className="hint">{t('auth.oauth_hint')}</p>
        <button type="button" className="btn btn-outline" onClick={onCancel}>{t('common.cancel')}</button>
      </div>
    )
  }
  if (!providers.google && !providers.microsoft) return null
  return (
    <div className="stack">
      <div className="divider"><span>{t('auth.or')}</span></div>
      {providers.google && (
        <button type="button" className="btn btn-outline btn-block" disabled={disabled} onClick={() => onStart('google')}>
          {t('auth.with_google')}
        </button>
      )}
      {providers.microsoft && (
        <button type="button" className="btn btn-outline btn-block" disabled={disabled} onClick={() => onStart('microsoft')}>
          {t('auth.with_microsoft')}
        </button>
      )}
    </div>
  )
}
