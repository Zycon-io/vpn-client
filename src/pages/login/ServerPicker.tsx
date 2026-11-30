import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { toAppError } from '../../api/errors'
import type { AppError } from '../../api/types'
import ErrorNotice from '../../components/ErrorNotice'

interface Props {
  serverUrl: string
  onChange: (url: string) => Promise<void>
}

/** Server corrente con la possibilità di cambiarlo (prova, pre-produzione, locale). */
export default function ServerPicker({ serverUrl, onChange }: Props) {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  const [value, setValue] = useState(serverUrl)
  const [error, setError] = useState<AppError | null>(null)
  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setError(null)
    try {
      await onChange(value)
      setOpen(false)
    } catch (err) {
      setError(toAppError(err))
    }
  }
  if (!open) {
    return (
      <p className="server-line">
        <span>{t('auth.server', { url: serverUrl })}</span>{' '}
        <button type="button" className="btn btn-link" onClick={() => { setValue(serverUrl); setOpen(true) }}>
          {t('auth.change_server')}
        </button>
      </p>
    )
  }
  return (
    <form onSubmit={submit} className="stack server-form">
      <div className="field">
        <label htmlFor="server-url">{t('auth.server_url')}</label>
        <input id="server-url" className="input" type="url" value={value} autoFocus
          onChange={(e) => setValue(e.target.value)} placeholder="https://console.zycon.io" />
      </div>
      {error && <ErrorNotice error={error} />}
      <div className="row">
        <button type="submit" className="btn btn-primary">{t('auth.use_server')}</button>
        <button type="button" className="btn btn-outline" onClick={() => setOpen(false)}>{t('common.cancel')}</button>
      </div>
    </form>
  )
}
