import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import type { ConnectionView } from '../api/types'
import ConnectionCard from './ConnectionCard'

const base: ConnectionView = {
  id: 1, uuid: 'u', identifier: 'Ufficio', registration_number: null, vpn_client_ip_address: '10.0.0.2',
  connection_type: 'client', connection_enabled: true, has_config: true, is_host: false, is_guest: false,
  ownership: 'this_device', can_connect: true,
}

const renderCard = (c: Partial<ConnectionView>, active = false, phase = 'down' as const) => {
  const onConnect = vi.fn()
  render(<ul><ConnectionCard connection={{ ...base, ...c }} phase={phase} active={active} onConnect={onConnect} onDisconnect={() => {}} /></ul>)
  return onConnect
}

describe('ConnectionCard', () => {
  it('questo dispositivo: si connette', async () => {
    const onConnect = renderCard({})
    expect(screen.getByText('Questo dispositivo')).toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'Connetti Ufficio' }))
    expect(onConnect).toHaveBeenCalled()
  })

  it('altro dispositivo: niente pulsante', () => {
    renderCard({ ownership: 'other_device', can_connect: false })
    expect(screen.getByText('Altro dispositivo')).toBeInTheDocument()
    expect(screen.queryByRole('button')).toBeNull()
  })

  it('dispositivo ignoto lo dice', () => {
    renderCard({ ownership: 'unknown' })
    expect(screen.getByText('Dispositivo non verificabile')).toBeInTheDocument()
  })
})
