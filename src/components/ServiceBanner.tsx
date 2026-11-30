import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { Link, useLocation } from 'react-router-dom'
import type { Phase } from '../api/types'
import { useServiceSetup } from '../hooks/useServiceSetup'
import { serviceMessage } from './ServicePanel'

/** Avviso nell’app quando il servizio manca, è da aggiornare o l’utente deve rientrare. */
export default function ServiceBanner({ phase }: { phase: Phase }) {
  const { t } = useTranslation()
  const { status, refresh } = useServiceSetup()
  const { pathname } = useLocation()
  // Ricontrolla quando il tunnel perde il servizio (es. fermato o disinstallato).
  useEffect(() => { if (phase === 'service_unavailable') void refresh() }, [phase, refresh])
  // Installazione e aggiornamento si fanno in Impostazioni, con un suo stato: tornando
  // da lì il banner rilegge, altrimenti resterebbe la versione di prima.
  useEffect(() => { if (pathname !== '/settings') void refresh() }, [pathname, refresh])
  // In Impostazioni c'è già la sezione del servizio con i pulsanti.
  if (!status || status.state === 'ready' || pathname === '/settings') return null
  return (
    <div className="notice notice-warn" aria-live="polite">
      <p>{serviceMessage(t, status)}</p>
      <div className="notice-actions">
        <Link className="btn btn-outline btn-small" to="/settings">{t('service.open_settings')}</Link>
      </div>
    </div>
  )
}
