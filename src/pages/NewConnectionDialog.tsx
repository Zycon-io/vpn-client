import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../api/commands'
import { toAppError } from '../api/errors'
import type { AppError } from '../api/types'
import Dialog from '../components/Dialog'
import ErrorNotice from '../components/ErrorNotice'

interface Props {
  projectId: number
  deviceName: string
  onClose: () => void
  onCreated: () => void
}

/** Nuova connessione: sempre con la chiave di questo PC, niente scelta di chiavi. */
export default function NewConnectionDialog({ projectId, deviceName, onClose, onCreated }: Props) {
  const { t } = useTranslation()
  const [name, setName] = useState(deviceName)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<AppError | null>(null)
  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setBusy(true)
    setError(null)
    try {
      await api.createConnection(projectId, name.trim())
      onCreated()
    } catch (err) {
      setError(toAppError(err))
    } finally {
      setBusy(false)
    }
  }
  return (
    <Dialog title={t('connections.new')} onClose={onClose}>
      <form onSubmit={submit} className="stack">
        <p className="hint">{t('connections.new_hint', { device: deviceName })}</p>
        <div className="field">
          <label htmlFor="conn-name">{t('connections.name')}</label>
          <input id="conn-name" className="input" value={name} maxLength={100} autoFocus
            onChange={(e) => setName(e.target.value)} disabled={busy} />
        </div>
        {error && <ErrorNotice error={error} />}
        <div className="row end">
          <button type="button" className="btn btn-outline" onClick={onClose} disabled={busy}>{t('common.cancel')}</button>
          <button type="submit" className="btn btn-primary" disabled={busy || !name.trim()}>{t('connections.create')}</button>
        </div>
      </form>
    </Dialog>
  )
}
