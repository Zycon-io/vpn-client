import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import OtpInput from '../../components/OtpInput'

interface Props {
  busy: boolean
  locked: boolean
  onSubmit: (code: string) => void
  onBack: () => void
}

/** Secondo passo: codice dell'app (6 cifre) oppure codice di backup. */
export default function OtpStep({ busy, locked, onSubmit, onBack }: Props) {
  const { t } = useTranslation()
  const [backup, setBackup] = useState(false)
  const [code, setCode] = useState('')
  const submit = (e: FormEvent) => {
    e.preventDefault()
    if (code.trim()) onSubmit(code.trim())
  }
  return (
    <div className="stack">
      <h2>{t('auth.otp_title')}</h2>
      <form onSubmit={submit} className="stack">
        {backup ? (
          <div className="field">
            <label htmlFor="backup-code">{t('auth.backup_code')}</label>
            <input id="backup-code" className="input mono" autoComplete="one-time-code" autoFocus
              value={code} onChange={(e) => setCode(e.target.value.toUpperCase())} disabled={busy} />
          </div>
        ) : (
          <OtpInput value={code} onChange={setCode} disabled={busy || locked}
            onComplete={(c) => !locked && onSubmit(c)} />
        )}
        <button type="submit" className="btn btn-primary btn-block" disabled={busy || locked || !code.trim()}>
          {t('auth.verify')}
        </button>
      </form>
      <button type="button" className="btn btn-link" disabled={busy}
        onClick={() => { setBackup(!backup); setCode('') }}>
        {backup ? t('auth.use_app') : t('auth.use_backup')}
      </button>
      <button type="button" className="btn btn-link" onClick={onBack} disabled={busy}>
        {t('auth.back')}
      </button>
    </div>
  )
}
