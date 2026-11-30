import { useTranslation } from 'react-i18next'

/** Indicatore di attesa annunciato ai lettori di schermo. */
export default function Spinner({ label }: { label?: string }) {
  const { t } = useTranslation()
  return (
    <span className="spinner-wrap" role="status">
      <span className="spinner" aria-hidden="true" />
      <span className="sr-only">{label ?? t('common.loading')}</span>
    </span>
  )
}
