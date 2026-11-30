import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import Dialog from '../../components/Dialog'
import { useSession } from '../../session'

/** Utente collegato, uscita (con revoca facoltativa del dispositivo), cambio account. */
export default function AccountSection() {
  const { t } = useTranslation()
  const { user, info, logout } = useSession()
  const [asking, setAsking] = useState(false)
  const [forget, setForget] = useState(false)
  const [busy, setBusy] = useState(false)
  const confirm = async () => {
    setBusy(true)
    try {
      await logout(forget)
    } finally {
      setBusy(false)
    }
  }
  return (
    <section className="settings-section" aria-labelledby="account-title">
      <h2 id="account-title">{t('settings.account')}</h2>
      <p>{t('settings.signed_as', { name: user.full_name || user.username, company: user.company_name })}</p>
      <p className="hint">{info.keyring_persistent ? t('settings.keyring_ok') : t('auth.keyring_memory')}</p>
      <div className="row">
        <button type="button" className="btn btn-outline" onClick={() => setAsking(true)}>{t('settings.switch_account')}</button>
        <button type="button" className="btn btn-outline-danger" onClick={() => setAsking(true)}>{t('settings.logout')}</button>
      </div>
      {asking && (
        <Dialog title={t('settings.logout_title')} onClose={() => setAsking(false)}>
          <p>{t('settings.logout_hint')}</p>
          <label className="check">
            <input type="checkbox" checked={forget} onChange={(e) => setForget(e.target.checked)} />
            <span>{t('settings.forget_device')}</span>
          </label>
          <div className="row end">
            <button type="button" className="btn btn-outline" onClick={() => setAsking(false)} disabled={busy}>{t('common.cancel')}</button>
            <button type="button" className="btn btn-danger" onClick={() => void confirm()} disabled={busy}>{t('settings.logout')}</button>
          </div>
        </Dialog>
      )}
    </section>
  )
}
