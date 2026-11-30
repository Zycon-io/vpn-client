import { useEffect, useState } from 'react'
import { api } from '../api/commands'
import { onVpnState } from '../api/events'
import type { VpnSnapshot } from '../api/types'

export const EMPTY_SNAPSHOT: VpnSnapshot = {
  phase: 'down', active: null, connection_id: null, interface: null, latest_handshake_unix: null,
  rx_bytes: 0, tx_bytes: 0, endpoint: null, skipped_routes: [], server_connected: null, error: null,
}

/** Stato della VPN: lettura iniziale più gli eventi `vpn-state`. */
export function useVpnState(): VpnSnapshot {
  const [state, setState] = useState<VpnSnapshot>(EMPTY_SNAPSHOT)
  useEffect(() => {
    let alive = true
    api.vpnState().then((s) => alive && setState(s)).catch(() => {})
    const stop = onVpnState(setState)
    return () => {
      alive = false
      stop()
    }
  }, [])
  return state
}
