import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { onUpdateProgress } from '../../api/events'
import type { UpdateProgress } from '../../api/types'
import { formatBytes } from '../../utils/format'

/** Avanzamento del download dell'aggiornamento: barra e testo, così si vede che va avanti. */
export default function UpdateProgressBar() {
  const { t, i18n } = useTranslation()
  const [p, setP] = useState<UpdateProgress | null>(null)
  useEffect(() => onUpdateProgress(setP), [])
  if (!p) return <progress className="update-progress" aria-label={t('settings.download_label')} />
  const done = formatBytes(p.downloaded, i18n.language)
  if (!p.total) {
    return (
      <div className="stack">
        <progress className="update-progress" aria-label={t('settings.download_label')} />
        <p className="hint">{t('settings.downloading_unknown', { done })}</p>
      </div>
    )
  }
  const percent = Math.min(100, Math.floor((p.downloaded * 100) / p.total))
  return (
    <div className="stack">
      <progress className="update-progress" max={100} value={percent} aria-label={t('settings.download_label')} />
      <p className="hint">{t('settings.downloading', { percent, done, total: formatBytes(p.total, i18n.language) })}</p>
    </div>
  )
}
