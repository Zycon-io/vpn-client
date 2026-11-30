import { useTranslation } from 'react-i18next'
import { Link } from 'react-router-dom'
import { api } from '../api/commands'
import ErrorNotice from '../components/ErrorNotice'
import Spinner from '../components/Spinner'
import { useAsync } from '../hooks/useAsync'

/** Progetti VPN dell'utente. Ogni progetto è un link (tastiera e lettori di schermo). */
export default function ProjectsPage() {
  const { t } = useTranslation()
  const { data, error, loading, reload } = useAsync(api.projects, [])
  return (
    <section className="page" aria-labelledby="projects-title">
      <h1 id="projects-title">{t('projects.title')}</h1>
      {loading && <Spinner />}
      {error && (
        <ErrorNotice error={error}>
          <button type="button" className="btn btn-outline" onClick={() => void reload()}>{t('common.retry')}</button>
        </ErrorNotice>
      )}
      {data && data.length === 0 && <p className="empty">{t('projects.empty')}</p>}
      <ul className="list">
        {data?.map((p) => (
          <li key={p.id}>
            <Link className="card card-link" to={`/projects/${p.id}`} state={{ name: p.identifier }}>
              <span className="card-title">{p.identifier}</span>
              <span className="card-subtitle">{p.company_name}</span>
              <span className="card-meta">
                <span>{t('projects.connections', { count: p.connections_count })}</span>
                <span className={`badge ${p.vpn_server_created ? 'badge-ok' : 'badge-muted'}`}>
                  {p.vpn_server_created ? t('projects.server_active') : t('projects.server_missing')}
                </span>
              </span>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  )
}
