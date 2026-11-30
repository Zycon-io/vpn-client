import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../api/commands'
import { toAppError } from '../api/errors'
import type { AppError, DeviceView } from '../api/types'
import Dialog from '../components/Dialog'
import ErrorNotice from '../components/ErrorNotice'
import Spinner from '../components/Spinner'
import { useAsync } from '../hooks/useAsync'
import { useSession } from '../session'
import { formatDate } from '../utils/format'

/** Le chiavi dell'utente (una per PC), con revoca. */
export default function DevicesPage() {
  const { t, i18n } = useTranslation()
  const { resetDevice } = useSession()
  const { data, error, loading, reload } = useAsync(api.devices, [])
  const [confirm, setConfirm] = useState<DeviceView | null>(null)
  const [actionError, setActionError] = useState<AppError | null>(null)
  const [busy, setBusy] = useState(false)

  const revoke = async (d: DeviceView) => {
    setBusy(true)
    setActionError(null)
    try {
      await api.revokeDevice(d.id)
      setConfirm(null)
      if (d.this_device) resetDevice()
      else await reload()
    } catch (err) {
      setActionError(toAppError(err))
      setConfirm(null)
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="page" aria-labelledby="devices-title">
      <h1 id="devices-title">{t('device.title')}</h1>
      <p className="hint">{t('device.hint')}</p>
      {loading && <Spinner />}
      {error && <ErrorNotice error={error} />}
      {actionError && <ErrorNotice error={actionError} />}
      {data && data.length === 0 && <p className="empty">{t('device.empty')}</p>}
      <ul className="list">
        {data?.map((d) => (
          <li key={d.id} className="card connection-card">
            <div className="connection-info">
              <h2 className="card-title">{d.name || `#${d.id}`}</h2>
              <div className="card-meta">
                {d.this_device && <span className="badge badge-ok">{t('device.this_device')}</span>}
                <span>{t('device.created', { date: formatDate(d.created_at, i18n.language) })}</span>
                <span className="mono" title={t('device.key')}>{d.public_key.slice(0, 16)}…</span>
              </div>
            </div>
            <button type="button" className="btn btn-outline-danger" onClick={() => setConfirm(d)}
              aria-label={t('device.revoke_named', { name: d.name || `#${d.id}` })}>
              {t('device.revoke')}
            </button>
          </li>
        ))}
      </ul>
      {confirm && (
        <Dialog title={t('device.revoke_title', { name: confirm.name || `#${confirm.id}` })} onClose={() => setConfirm(null)}>
          <p>{t('device.revoke_hint')}</p>
          {confirm.this_device && <p className="notice notice-warn">{t('device.revoke_this')}</p>}
          <div className="row end">
            <button type="button" className="btn btn-outline" onClick={() => setConfirm(null)} disabled={busy}>{t('common.cancel')}</button>
            <button type="button" className="btn btn-danger" onClick={() => void revoke(confirm)} disabled={busy}>{t('device.revoke')}</button>
          </div>
        </Dialog>
      )}
    </section>
  )
}
