import { useTranslation } from 'react-i18next'
import type { Phase, VpnProject } from '../../api/types'

interface Props {
  project: VpnProject
  phase: Phase
  /** Questo progetto è quello del tunnel attivo (o in corso). */
  active: boolean
  starting: boolean
  onConnect: () => void
  onDisconnect: () => void
}

/** Un progetto: nome, azienda, stato del server e un solo pulsante, Connetti o Disconnetti. */
export default function ProjectCard({ project: p, phase, active, starting, onConnect, onDisconnect }: Props) {
  const { t } = useTranslation()
  const busy = starting || phase === 'connecting' || phase === 'disconnecting'
  const up = active && (phase === 'connected' || phase === 'waiting')
  const blocked = phase === 'service_unavailable' || !p.vpn_server_created
  return (
    <li className={`card project-card${up ? ' is-active' : ''}`}>
      <div className="connection-info">
        <h2 className="card-title">{p.identifier}</h2>
        <span className="card-subtitle">{p.company_name}</span>
        {!p.vpn_server_created && <span className="badge badge-muted">{t('projects.server_missing')}</span>}
      </div>
      {up ? (
        <button type="button" className="btn btn-danger btn-block" disabled={busy} onClick={onDisconnect}
          aria-label={t('projects.disconnect_from', { name: p.identifier })}>
          {t('connections.disconnect')}
        </button>
      ) : (
        <button type="button" className="btn btn-primary btn-block" disabled={busy || blocked} onClick={onConnect}
          aria-label={t('projects.connect_to', { name: p.identifier })}>
          {busy && (active || starting) ? t('status.connecting') : t('connections.connect')}
        </button>
      )}
    </li>
  )
}
