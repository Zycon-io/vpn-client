import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../../api/commands'
import { toAppError } from '../../api/errors'
import type { AppError } from '../../api/types'
import ErrorNotice from '../../components/ErrorNotice'
import { useSession } from '../../session'

/** Avvio con il sistema (nel vassoio). */
export default function StartupSection() {
  const { t } = useTranslation()
  const { settings, updateSettings } = useSession()
  const [error, setError] = useState<AppError | null>(null)
  const toggle = async (enabled: boolean) => {
    setError(null)
    try {
      updateSettings({ autostart: await api.setAutostart(enabled) })
    } catch (err) {
      setError(toAppError(err))
    }
  }
  return (
    <section className="settings-section" aria-labelledby="startup-title">
      <h2 id="startup-title">{t('settings.startup')}</h2>
      <label className="check">
        <input type="checkbox" checked={settings.autostart} onChange={(e) => void toggle(e.target.checked)} />
        <span>{t('settings.autostart')}</span>
      </label>
      {error && <ErrorNotice error={error} />}
    </section>
  )
}
