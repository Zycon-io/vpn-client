import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Link, useLocation, useParams } from 'react-router-dom'
import { api } from '../api/commands'
import { toAppError } from '../api/errors'
import type { AppError, ConnectionView, VpnSnapshot } from '../api/types'
import ConnectionCard from '../components/ConnectionCard'
import ErrorNotice from '../components/ErrorNotice'
import Spinner from '../components/Spinner'
import { useAsync } from '../hooks/useAsync'
import { useSession } from '../session'
import { groupConnections } from '../utils/groups'
import NewConnectionDialog from './NewConnectionDialog'

/** Connessioni di un progetto, con «Questo dispositivo / Altro dispositivo». */
export default function ConnectionsPage({ vpn }: { vpn: VpnSnapshot }) {
  const { t } = useTranslation()
  const { device } = useSession()
  const projectId = Number(useParams().projectId)
  const projectName = (useLocation().state as { name?: string } | null)?.name ?? `#${projectId}`
  const { data, error, loading, reload } = useAsync(() => api.connections(projectId), [projectId])
  const [actionError, setActionError] = useState<AppError | null>(null)
  const [creating, setCreating] = useState(false)

  const act = async (fn: () => Promise<void>) => {
    setActionError(null)
    try {
      await fn()
    } catch (err) {
      setActionError(toAppError(err))
    }
  }
  const connect = (c: ConnectionView) => void act(() => api.connect(projectId, c.id))
  const disconnect = () => void act(api.disconnect)

  return (
    <section className="page" aria-labelledby="conn-title">
      <div className="page-header">
        <Link to="/" className="btn btn-link">← {t('connections.back')}</Link>
        <h1 id="conn-title">{t('connections.title', { project: projectName })}</h1>
        <button type="button" className="btn btn-primary" onClick={() => setCreating(true)}>{t('connections.new')}</button>
      </div>
      {loading && <Spinner />}
      {error && <ErrorNotice error={error}><button type="button" className="btn btn-outline" onClick={() => void reload()}>{t('common.retry')}</button></ErrorNotice>}
      {actionError && <ErrorNotice error={actionError} />}
      {data?.ownership_unknown && <p className="notice notice-warn">{t('connections.unknown_notice')}</p>}
      {data && data.connections.length === 0 && <p className="empty">{t('connections.empty')}</p>}
      {data && groupConnections(data.connections).map((g) => (
        <section key={g.key} aria-labelledby={`group-${g.key}`} className="group">
          <h2 id={`group-${g.key}`} className="group-title">{t(`connections.group_${g.key}`)} <span className="count">{g.items.length}</span></h2>
          <ul className="list">
            {g.items.map((c) => (
              <ConnectionCard key={c.id} connection={c} phase={vpn.phase} active={(vpn.active?.connection_id ?? vpn.connection_id) === c.id}
                onConnect={connect} onDisconnect={disconnect} />
            ))}
          </ul>
        </section>
      ))}
      {creating && (
        <NewConnectionDialog projectId={projectId} deviceName={device.name} onClose={() => setCreating(false)}
          onCreated={() => { setCreating(false); void reload() }} />
      )}
    </section>
  )
}
