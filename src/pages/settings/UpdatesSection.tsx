import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../../api/commands'
import { toAppError } from '../../api/errors'
import type { AppError, AppInfo, UpdateInfo } from '../../api/types'
import ErrorNotice from '../../components/ErrorNotice'
import UpdateProgressBar from './UpdateProgressBar'

/** Versione e aggiornamenti firmati (verifica della firma nel lato Rust). */
export default function UpdatesSection() {
  const { t } = useTranslation()
  const [info, setInfo] = useState<AppInfo | null>(null)
  const [update, setUpdate] = useState<UpdateInfo | null>(null)
  const [state, setState] = useState<'idle' | 'checking' | 'installing'>('idle')
  const [error, setError] = useState<AppError | null>(null)
  useEffect(() => { api.appInfo().then(setInfo).catch(() => {}) }, [])

  const run = async (next: 'checking' | 'installing', fn: () => Promise<void>) => {
    setState(next)
    setError(null)
    try {
      await fn()
    } catch (err) {
      setError(toAppError(err))
    } finally {
      setState('idle')
    }
  }
  return (
    <section className="settings-section" aria-labelledby="updates-title">
      <h2 id="updates-title">{t('settings.updates')}</h2>
      {info && <p>{t('settings.version', { version: info.version, os: info.os, arch: info.arch })}</p>}
      <div className="row">
        <button type="button" className="btn btn-outline" disabled={state !== 'idle'}
          onClick={() => void run('checking', async () => setUpdate(await api.checkUpdate()))}>
          {state === 'checking' ? t('settings.checking') : t('settings.check')}
        </button>
        {update?.available && (
          <button type="button" className="btn btn-primary" disabled={state !== 'idle'}
            onClick={() => void run('installing', api.installUpdate)}>
            {state === 'installing' ? t('settings.installing') : t('settings.install')}
          </button>
        )}
      </div>
      <p role="status" className="hint">
        {update && (update.available ? t('settings.available', { version: update.version }) : t('settings.up_to_date'))}
      </p>
      {state === 'installing' && <UpdateProgressBar />}
      {error && <ErrorNotice error={error} />}
    </section>
  )
}
