import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../../api/commands'
import { toAppError } from '../../api/errors'
import type { AppError } from '../../api/types'
import ErrorNotice from '../../components/ErrorNotice'

/** Rapporto per il supporto: si vede e si copia (copia fatta dal lato Rust). */
export default function DiagnosticsSection() {
  const { t } = useTranslation()
  const [report, setReport] = useState<string | null>(null)
  const [copied, setCopied] = useState(false)
  const [error, setError] = useState<AppError | null>(null)
  const guard = async (fn: () => Promise<void>) => {
    setError(null)
    try {
      await fn()
    } catch (err) {
      setError(toAppError(err))
    }
  }
  return (
    <section className="settings-section" aria-labelledby="diag-title">
      <h2 id="diag-title">{t('settings.diagnostics')}</h2>
      <p className="hint">{t('settings.diagnostics_hint')}</p>
      <div className="row">
        <button type="button" className="btn btn-outline" aria-expanded={report !== null}
          onClick={() => void guard(async () => setReport(report === null ? await api.diagnostics() : null))}>
          {report === null ? t('settings.show') : t('settings.hide')}
        </button>
        <button type="button" className="btn btn-primary"
          onClick={() => void guard(async () => { await api.copyDiagnostics(); setCopied(true) })}>
          {t('settings.copy')}
        </button>
      </div>
      <p role="status" className="hint">{copied ? t('settings.copied') : ''}</p>
      {report !== null && <pre className="diagnostics" tabIndex={0}>{report}</pre>}
      {error && <ErrorNotice error={error} />}
    </section>
  )
}
