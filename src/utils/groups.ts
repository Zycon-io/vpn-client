// Raggruppa le connessioni come la pagina rete del pannello.
import type { ConnectionView } from '../api/types'

export type GroupKey = 'gateway' | 'host' | 'client' | 'guest'
const ORDER: GroupKey[] = ['gateway', 'host', 'client', 'guest']

export function groupOf(c: ConnectionView): GroupKey {
  if (c.connection_type === 'device') return 'gateway'
  if (c.connection_type === 'host' || c.is_host) return 'host'
  if (c.connection_type === 'guest' || c.is_guest) return 'guest'
  return 'client'
}

/** Gruppi non vuoti nell'ordine fisso; dentro, prima quelle di questo PC. */
export function groupConnections(list: ConnectionView[]): { key: GroupKey; items: ConnectionView[] }[] {
  const rank = (c: ConnectionView) => (c.ownership === 'this_device' ? 0 : c.ownership === 'unknown' ? 1 : 2)
  return ORDER.map((key) => ({
    key,
    items: list.filter((c) => groupOf(c) === key).sort((a, b) => rank(a) - rank(b)),
  })).filter((g) => g.items.length > 0)
}
