import { useTranslation } from 'react-i18next'
import ServicePanel from '../../components/ServicePanel'
import { useServiceSetup } from '../../hooks/useServiceSetup'

/** Servizio zycon-vpnd: versione, aggiornamento e (se l’ha installato l’app) disinstallazione. */
export default function ServiceSection() {
  const { t } = useTranslation()
  const setup = useServiceSetup()
  const { status, busy } = setup
  return (
    <section className="settings-section" aria-labelledby="service-title">
      <h2 id="service-title">{t('service.title')}</h2>
      <ServicePanel setup={setup}>
        {status?.can_uninstall && (
          <button type="button" className="btn btn-outline-danger" disabled={busy !== null}
            onClick={() => void setup.uninstall()}>
            {busy === 'uninstalling' ? t('service.uninstalling') : t('service.uninstall')}
          </button>
        )}
      </ServicePanel>
      {status?.can_uninstall && <p className="hint">{t('service.uninstall_hint')}</p>}
    </section>
  )
}
