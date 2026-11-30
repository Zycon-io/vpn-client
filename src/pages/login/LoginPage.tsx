import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../../api/commands'
import { toAppError } from '../../api/errors'
import type { AppError, LoginOutcome, VpnUser } from '../../api/types'
import { useCountdown } from '../../hooks/useCountdown'
import CredentialsForm from './CredentialsForm'
import LoginError from './LoginError'
import OAuthButtons from './OAuthButtons'
import OtpStep from './OtpStep'
import ServerPicker from './ServerPicker'

/** «Cambia server», «Password dimenticata?» e «Registrati» nascosti per ora: si riaccendono qui. */
const MOSTRA_SERVER_E_ACCOUNT = false

interface Props {
  serverUrl: string
  onServerChange: (url: string) => Promise<void>
  onDone: (user: VpnUser) => void
  reason: AppError | null
  keyringProblem: string | null
}

/** Accesso: credenziali → (codice) → fatto; oppure OAuth nel browser. */
export default function LoginPage({ serverUrl, onServerChange, onDone, reason, keyringProblem }: Props) {
  const { t, i18n } = useTranslation()
  const [step, setStep] = useState<'credentials' | 'otp'>('credentials')
  const [error, setError] = useState<AppError | null>(reason)
  const [busy, setBusy] = useState(false)
  const [oauth, setOauth] = useState<string | null>(null)
  const waitLeft = useCountdown(error?.code === 'too_many_attempts' ? error.retry_after : null)
  const locked = waitLeft > 0

  const run = async (action: () => Promise<LoginOutcome>) => {
    setBusy(true)
    setError(null)
    try {
      const out = await action()
      if (out.step === 'done') onDone(out.user)
      else setStep('otp')
    } catch (err) {
      const e = toAppError(err)
      if (e.code !== 'oauth_cancelled') setError(e)
    } finally {
      setBusy(false)
      setOauth(null)
    }
  }

  const startOauth = (provider: 'google' | 'microsoft') => {
    setOauth(provider)
    void run(() => api.oauth(provider))
  }
  const back = () => {
    void api.cancelAuth()
    setStep('credentials')
    setError(null)
  }
  const open = (page: 'password_reset' | 'signup') => void api.openServerPage(page, i18n.language).catch(() => {})

  return (
    <main className="auth" aria-labelledby="login-title">
      <section className="auth-panel">
        <div className="auth-form stack">
          <h1 id="login-title" className="logo">Zycon VPN</h1>
          {step === 'credentials' ? (
            <>
              <p className="subtitle">{t('auth.subtitle')}</p>
              {MOSTRA_SERVER_E_ACCOUNT && <ServerPicker serverUrl={serverUrl} onChange={onServerChange} />}
              {error && <LoginError error={error} waitLeft={waitLeft} busy={busy} onRetry={() => void run(api.retryLogin)} />}
              <CredentialsForm busy={busy} locked={locked} onSubmit={(u, p) => void run(() => api.login(u, p))} />
              <OAuthButtons disabled={busy || locked} waiting={oauth} onStart={startOauth}
                onCancel={() => void api.cancelAuth()} />
              {MOSTRA_SERVER_E_ACCOUNT && (
                <div className="row links">
                  <button type="button" className="btn btn-link" onClick={() => open('password_reset')}>{t('auth.forgot')}</button>
                  <button type="button" className="btn btn-link" onClick={() => open('signup')}>{t('auth.signup')}</button>
                </div>
              )}
            </>
          ) : (
            <>
              {error && <LoginError error={error} waitLeft={waitLeft} busy={busy} onRetry={() => void run(api.retryLogin)} />}
              <OtpStep busy={busy} locked={locked} onSubmit={(c) => void run(() => api.verifyOtp(c))} onBack={back} />
            </>
          )}
          {keyringProblem && <p className="hint">{t('auth.keyring_memory')}</p>}
        </div>
      </section>
    </main>
  )
}
