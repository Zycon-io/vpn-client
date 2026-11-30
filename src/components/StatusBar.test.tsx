import { render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'
import type { VpnSnapshot } from '../api/types'
import { EMPTY_SNAPSHOT } from '../hooks/useVpnState'
import StatusBar from './StatusBar'

const up = (patch: Partial<VpnSnapshot>): VpnSnapshot =>
  ({ ...EMPTY_SNAPSHOT, phase: 'connected', connection_id: 12, interface: 'zycon12', ...patch })

describe('StatusBar', () => {
  it('rete del progetto uguale alla LAN: lo dice chiaramente', () => {
    render(<StatusBar state={up({ skipped_routes: ['192.168.1.0/24'] })} />)
    expect(screen.getByRole('status')).toHaveTextContent(
      'La rete 192.168.1.0/24 del progetto coincide con la rete a cui sei collegato: non passa dalla VPN.')
  })

  it('nessuna rete saltata o tunnel giù: nessun avviso', () => {
    const { rerender } = render(<StatusBar state={up({})} />)
    expect(screen.queryByText(/coincide con la rete/)).not.toBeInTheDocument()
    rerender(<StatusBar state={{ ...EMPTY_SNAPSHOT, skipped_routes: ['192.168.1.0/24'] }} />)
    expect(screen.queryByText(/coincide con la rete/)).not.toBeInTheDocument()
  })
})
