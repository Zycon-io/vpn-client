import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../api/commands'
import { toAppError } from '../api/errors'
import type { AppError, DeviceStatus } from '../api/types'
import ErrorNotice from '../components/ErrorNotice'
import ImportKeyDialog from './ImportKeyDialog'

interface Props {
  status: Exclude<DeviceStatus, { state: 'ready' }>
  onReady: () => void
  onLogout: () => void
}

/** Primo avvio (o dispositivo revocato): nome del PC, chiave creata dal servizio. */
export default function DeviceSetupPage({ status, onReady, onLogout }: Props) {
  const { t } = useTranslation()
  const initial = status.state === 'revoked' ? status.device.name : status.suggested_name
  const [name, setName] = useState(initial)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<AppError | null>(null)
  const [importing, setImporting] = useState(false)

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setBusy(true)
    setError(null)
    try {
      await api.deviceSetup(name.trim())
      onReady()
    } catch (err) {
      setError(toAppError(err))
    } finally {
      setBusy(false)
    }
  }

  const revoked = status.state === 'revoked'
  return (
    <main className="login" aria-labelledby="device-title">
      <div className="login-card stack">
        <h1 id="device-title">{revoked ? t('device.revoked_title') : t('device.setup_title')}</h1>
        <p className="hint">{revoked ? t('device.revoked_hint') : t('device.setup_hint')}</p>
        {error && <ErrorNotice error={error} />}
        <form onSubmit={submit} className="stack">
          <div className="field">
            <label htmlFor="device-name">{t('device.name')}</label>
            <input id="device-name" className="input" value={name} maxLength={100} autoFocus required
              onChange={(e) => setName(e.target.value)} disabled={busy} />
          </div>
          <button type="submit" className="btn btn-primary btn-block" disabled={busy || !name.trim()}>
            {t('device.setup')}
          </button>
        </form>
        <button type="button" className="btn btn-link" onClick={() => setImporting(true)}>{t('device.import_link')}</button>
        <button type="button" className="btn btn-link" onClick={onLogout}>{t('settings.logout')}</button>
      </div>
      {importing && <ImportKeyDialog onClose={() => setImporting(false)} onImported={onReady} />}
    </main>
  )
}
