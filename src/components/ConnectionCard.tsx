import { useTranslation } from 'react-i18next'
import type { ConnectionView, Phase } from '../api/types'

interface Props {
  connection: ConnectionView
  phase: Phase
  active: boolean
  onConnect: (c: ConnectionView) => void
  onDisconnect: () => void
}

const OWNER_BADGE = {
  this_device: ['badge-ok', 'connections.this_device'],
  other_device: ['badge-muted', 'connections.other_device'],
  unknown: ['badge-warn', 'connections.unknown_device'],
} as const

/** Una connessione: nome, IP, di quale dispositivo è, pulsante connetti/disconnetti. */
export default function ConnectionCard({ connection: c, phase, active, onConnect, onDisconnect }: Props) {
  const { t } = useTranslation()
  const busy = phase === 'connecting' || phase === 'disconnecting'
  const up = active && (phase === 'connected' || phase === 'waiting')
  const badge = c.ownership === 'not_mine' ? null : OWNER_BADGE[c.ownership]
  return (
    <li className={`card connection-card${up ? ' is-active' : ''}`}>
      <div className="connection-info">
        <h3 className="card-title">{c.identifier}</h3>
        <div className="card-meta">
          {c.vpn_client_ip_address && <span className="mono">{c.vpn_client_ip_address}</span>}
          {badge && <span className={`badge ${badge[0]}`}>{t(badge[1])}</span>}
          {!c.connection_enabled && <span className="badge badge-danger">{t('connections.disabled')}</span>}
          {c.registration_number && <span>#{c.registration_number}</span>}
        </div>
      </div>
      {up ? (
        <button type="button" className="btn btn-danger" disabled={busy} onClick={onDisconnect}
          aria-label={t('connections.disconnect_from', { name: c.identifier })}>
          {t('connections.disconnect')}
        </button>
      ) : c.can_connect ? (
        <button type="button" className="btn btn-primary" disabled={busy} onClick={() => onConnect(c)}
          aria-label={t('connections.connect_to', { name: c.identifier })}>
          {busy && active ? t('status.connecting') : t('connections.connect')}
        </button>
      ) : null}
    </li>
  )
}
