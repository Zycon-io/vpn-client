import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { api } from '../api/commands'
import { toAppError } from '../api/errors'
import type { AppError, VpnSnapshot } from '../api/types'
import ErrorNotice from '../components/ErrorNotice'
import Spinner from '../components/Spinner'
import { useAsync } from '../hooks/useAsync'
import { useSession } from '../session'
import { connectProject } from './projects/connectProject'
import ProjectCard from './projects/ProjectCard'

/** Progetti VPN dell'utente, ognuno con «Connetti»: la connessione di questo PC si crea da sola. */
export default function ProjectsPage({ vpn }: { vpn: VpnSnapshot }) {
  const { t } = useTranslation()
  const { device } = useSession()
  const { data, error, loading, reload } = useAsync(api.projects, [])
  const [starting, setStarting] = useState<number | null>(null)
  const [actionError, setActionError] = useState<AppError | null>(null)
  const activeProject = vpn.active?.project_id ?? null

  const connect = async (projectId: number) => {
    setActionError(null)
    setStarting(projectId)
    try {
      await connectProject(projectId, device.name)
    } catch (err) {
      setActionError(toAppError(err))
    } finally {
      setStarting(null)
    }
  }
  const disconnect = () => void api.disconnect().catch((err) => setActionError(toAppError(err)))

  return (
    <section className="page" aria-labelledby="projects-title">
      <h1 id="projects-title">{t('projects.title')}</h1>
      {loading && <Spinner />}
      {error && (
        <ErrorNotice error={error}>
          <button type="button" className="btn btn-outline" onClick={() => void reload()}>{t('common.retry')}</button>
        </ErrorNotice>
      )}
      {actionError && <ErrorNotice error={actionError} />}
      {data && data.length === 0 && <p className="empty">{t('projects.empty')}</p>}
      <ul className="list">
        {data?.map((p) => (
          <ProjectCard key={p.id} project={p} phase={vpn.phase} active={activeProject === p.id}
            starting={starting === p.id} onConnect={() => void connect(p.id)} onDisconnect={disconnect} />
        ))}
      </ul>
    </section>
  )
}
