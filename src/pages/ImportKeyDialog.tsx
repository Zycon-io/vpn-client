import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../api/commands'
import { toAppError } from '../api/errors'
import type { AppError } from '../api/types'
import Dialog from '../components/Dialog'
import ErrorNotice from '../components/ErrorNotice'

interface Props {
  onClose: () => void
  onImported: () => void
}

/** Importazione opzionale di una privata già registrata (PC reinstallato). */
export default function ImportKeyDialog({ onClose, onImported }: Props) {
  const { t } = useTranslation()
  const [key, setKey] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<AppError | null>(null)
  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setBusy(true)
    setError(null)
    try {
      await api.importKey(key.trim())
      setKey('')
      onImported()
      onClose()
    } catch (err) {
      setError(toAppError(err))
    } finally {
      setBusy(false)
    }
  }
  return (
    <Dialog title={t('device.import_title')} onClose={onClose}>
      <form onSubmit={submit} className="stack">
        <p className="hint">{t('device.import_hint')}</p>
        <div className="field">
          <label htmlFor="import-key">{t('device.private_key')}</label>
          <input id="import-key" className="input mono" type="password" autoComplete="off" spellCheck={false}
            value={key} onChange={(e) => setKey(e.target.value)} disabled={busy} autoFocus />
        </div>
        {error && <ErrorNotice error={error} />}
        <div className="row end">
          <button type="button" className="btn btn-outline" onClick={onClose} disabled={busy}>{t('common.cancel')}</button>
          <button type="submit" className="btn btn-primary" disabled={busy || !key.trim()}>{t('device.import')}</button>
        </div>
      </form>
    </Dialog>
  )
}
