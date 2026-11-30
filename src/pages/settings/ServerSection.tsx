import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { toAppError } from '../../api/errors'
import type { AppError } from '../../api/types'
import ErrorNotice from '../../components/ErrorNotice'

/** Indirizzo del server; cambiarlo chiude la sessione (lo fa il lato Rust). */
export default function ServerSection({ serverUrl, onChange }: { serverUrl: string; onChange: (url: string) => Promise<void> }) {
  const { t } = useTranslation()
  const [value, setValue] = useState(serverUrl)
  const [error, setError] = useState<AppError | null>(null)
  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setError(null)
    try {
      await onChange(value)
    } catch (err) {
      setError(toAppError(err))
    }
  }
  return (
    <section className="settings-section" aria-labelledby="server-title">
      <h2 id="server-title">{t('settings.server')}</h2>
      <form onSubmit={submit} className="stack">
        <div className="field">
          <label htmlFor="set-server">{t('auth.server_url')}</label>
          <input id="set-server" className="input" type="url" value={value} onChange={(e) => setValue(e.target.value)} />
          <p className="hint">{t('settings.server_hint')}</p>
        </div>
        {error && <ErrorNotice error={error} />}
        <div><button type="submit" className="btn btn-primary" disabled={value.trim() === serverUrl}>{t('settings.save')}</button></div>
      </form>
    </section>
  )
}
