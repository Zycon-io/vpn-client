import { useTranslation } from 'react-i18next'
import { api } from '../api/commands'
import type { VpnSnapshot } from '../api/types'
import { formatAgo, formatBytes } from '../utils/format'

/** Barra di stato sempre visibile: fase, connessione, handshake, traffico, vista del cloud. */
export default function StatusBar({ state }: { state: VpnSnapshot }) {
  const { t, i18n } = useTranslation()
  const lang = i18n.language
  const up = state.phase === 'connected' || state.phase === 'waiting'
  const name = state.active?.connection_name ?? (state.connection_id ? `#${state.connection_id}` : null)
  return (
    <section className={`status-bar phase-${state.phase}`} aria-label={t('status.region')}>
      <span className="status-dot" aria-hidden="true" />
      <div className="status-text" role="status" aria-live="polite">
        <strong>{t(`status.${state.phase}`)}</strong>
        {name && up && <span> — {name}</span>}
        {state.phase === 'waiting' && <span className="hint block">{t('status.waiting_hint')}</span>}
        {up && state.skipped_routes.map((network) => (
          <span key={network} className="status-lan block">{t('status.lan_overlap', { network })}</span>
        ))}
      </div>
      {up && (
        <div className="status-meta">
          {state.latest_handshake_unix ? (
            <span>{t('status.handshake', { time: formatAgo(state.latest_handshake_unix, lang) })}</span>
          ) : null}
          <span>{t('status.traffic', { rx: formatBytes(state.rx_bytes, lang), tx: formatBytes(state.tx_bytes, lang) })}</span>
          {state.server_connected !== null && (
            <span>{state.server_connected ? t('status.cloud_yes') : t('status.cloud_no')}</span>
          )}
        </div>
      )}
      {up && (
        <button type="button" className="btn btn-danger btn-small" onClick={() => void api.disconnect().catch(() => {})}>
          {t('connections.disconnect')}
        </button>
      )}
    </section>
  )
}
