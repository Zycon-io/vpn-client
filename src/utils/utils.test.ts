import { describe, expect, it } from 'vitest'
import { toAppError } from '../api/errors'
import type { ConnectionView } from '../api/types'
import { formatAgo, formatBytes } from './format'
import { groupConnections } from './groups'

const conn = (id: number, extra: Partial<ConnectionView>): ConnectionView => ({
  id, uuid: `u${id}`, identifier: `c${id}`, registration_number: null, vpn_client_ip_address: null,
  connection_type: 'client', connection_enabled: true, has_config: true, is_host: false, is_guest: false,
  ownership: 'other_device', can_connect: false, ...extra,
})

describe('utilità', () => {
  it('gruppi nell’ordine del pannello, prima questo dispositivo', () => {
    const groups = groupConnections([
      conn(1, {}), conn(2, { connection_type: 'device' }), conn(3, { ownership: 'this_device' }), conn(4, { is_guest: true }),
    ])
    expect(groups.map((g) => g.key)).toEqual(['gateway', 'client', 'guest'])
    expect(groups[1].items.map((c) => c.id)).toEqual([3, 1])
  })

  it('byte e tempi relativi', () => {
    expect(formatBytes(512, 'en')).toBe('512 B')
    expect(formatBytes(1536, 'en')).toBe('1.5 KB')
    expect(formatAgo(1000 - 120, 'en', 1000 * 1000)).toBe('2 minutes ago')
  })

  it('normalizza gli errori dei comandi', () => {
    expect(toAppError({ code: 'network', detail: 'x' })).toEqual({ code: 'network', detail: 'x', status: null, vai_a: null, retry_after: null })
    expect(toAppError(new Error('boom')).code).toBe('internal')
  })
})
