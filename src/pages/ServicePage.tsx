import { useTranslation } from 'react-i18next'
import ServicePanel from '../components/ServicePanel'
import { useServiceSetup } from '../hooks/useServiceSetup'

interface Props {
  onReady: () => void
  onLogout: () => void
}

/** A tutta pagina quando il servizio non risponde: installa, aggiorna o abilita con un clic. */
export default function ServicePage({ onReady, onLogout }: Props) {
  const { t } = useTranslation()
  const setup = useServiceSetup(onReady)
  return (
    <main className="login" aria-labelledby="service-title">
      <div className="login-card stack">
        <h1 id="service-title">{t('status.service_unavailable')}</h1>
        <ServicePanel setup={setup}>
          <button type="button" className="btn btn-outline" disabled={setup.busy !== null} onClick={onLogout}>
            {t('settings.logout')}
          </button>
        </ServicePanel>
      </div>
    </main>
  )
}
