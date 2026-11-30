import type { TFunction } from 'i18next'
import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import type { ServiceStatus } from '../api/types'
import type { useServiceSetup } from '../hooks/useServiceSetup'
import ErrorNotice from './ErrorNotice'
import Spinner from './Spinner'

type Setup = ReturnType<typeof useServiceSetup>

export function serviceMessage(t: TFunction, s: ServiceStatus): string {
  switch (s.state) {
    case 'ready': return t('service.ready', { version: s.installed })
    case 'missing': return t('service.missing')
    case 'outdated': return s.installed && s.bundled
      ? t('service.outdated', { installed: s.installed, bundled: s.bundled }) : t('service.outdated_unknown')
    case 'no_access': return t('service.no_access')
    case 'relogin': return s.can_relaunch ? t('service.relogin') : t('service.relogin_manual')
    case 'error': return t('service.error')
  }
}

const INSTALL_LABEL = { missing: 'service.install', outdated: 'service.update', no_access: 'service.grant' } as const

/** Cosa succede al servizio e il pulsante giusto: installa, aggiorna, abilita, riapri. */
export default function ServicePanel({ setup, children }: { setup: Setup; children?: ReactNode }) {
  const { t } = useTranslation()
  const { status, busy, error } = setup
  if (!status) return error ? <ErrorNotice error={error} /> : <Spinner label={t('common.loading')} />
  const label = status.state in INSTALL_LABEL ? INSTALL_LABEL[status.state as keyof typeof INSTALL_LABEL] : null
  const canAct = label !== null && status.can_install
  return (
    <div className="stack" aria-busy={busy !== null}>
      <div className={`notice ${status.state === 'ready' ? '' : 'notice-warn'}`} aria-live="polite">
        <p>{serviceMessage(t, status)}</p>
        {label !== null && !status.can_install && <p>{t('service.manual')}</p>}
        {status.state === 'error' && status.error && <p className="mono">{status.error.detail ?? status.error.code}</p>}
        {busy === 'installing' && <Spinner label={`${t('service.installing')} ${t('service.installing_hint')}`} />}
        {busy === 'uninstalling' && <Spinner label={t('service.uninstalling')} />}
        <div className="notice-actions">
          {canAct && (
            <button type="button" className="btn btn-primary" disabled={busy !== null} onClick={() => void setup.install()}>
              {t(label)}
            </button>
          )}
          {status.can_relaunch && (
            <button type="button" className="btn btn-primary" disabled={busy !== null} onClick={() => void setup.relaunch()}>
              {t('service.relaunch')}
            </button>
          )}
          {status.state !== 'ready' && (
            <button type="button" className="btn btn-outline" disabled={busy !== null} onClick={() => void setup.refresh()}>
              {t('service.check')}
            </button>
          )}
          {children}
          {canAct && <p className="hint">{t('service.admin_hint')}</p>}
        </div>
      </div>
      {error && <ErrorNotice error={error} />}
    </div>
  )
}
