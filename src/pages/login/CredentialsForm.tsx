import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'

interface Props {
  busy: boolean
  locked: boolean
  onSubmit: (username: string, password: string) => void
}

/** Un solo campo «Username o email» e la password. */
export default function CredentialsForm({ busy, locked, onSubmit }: Props) {
  const { t } = useTranslation()
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const submit = (e: FormEvent) => {
    e.preventDefault()
    if (username.trim() && password) onSubmit(username.trim(), password)
  }
  return (
    <form onSubmit={submit} className="stack" noValidate>
      <div className="field">
        <label htmlFor="login-user">{t('auth.identifier')}</label>
        <input id="login-user" className="input" autoComplete="username" autoFocus required
          value={username} onChange={(e) => setUsername(e.target.value)} disabled={busy} />
      </div>
      <div className="field">
        <label htmlFor="login-pass">{t('auth.password')}</label>
        <input id="login-pass" className="input" type="password" autoComplete="current-password" required
          value={password} onChange={(e) => setPassword(e.target.value)} disabled={busy} />
      </div>
      <button type="submit" className="btn btn-primary btn-block" disabled={busy || locked || !username.trim() || !password}>
        {busy ? t('auth.signing_in') : t('auth.sign_in')}
      </button>
    </form>
  )
}
