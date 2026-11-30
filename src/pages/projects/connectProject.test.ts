import { describe, expect, it } from 'vitest'
import type { ConnectionView } from '../../api/types'
import { calls, fail, onCommand } from '../../test/tauri'
import { connectProject } from './connectProject'

const conn = (id: number, extra: Partial<ConnectionView> = {}): ConnectionView => ({
  id, uuid: `u${id}`, identifier: `c${id}`, registration_number: null, vpn_client_ip_address: null,
  connection_type: 'client', connection_enabled: true, has_config: true, is_host: false, is_guest: false,
  ownership: 'other_device', can_connect: false, ...extra,
})
const page = (...connections: ConnectionView[]) => ({ connections, ownership_unknown: false })
const cmds = () => calls.map((c) => c.cmd)

describe('connectProject', () => {
  it('usa la connessione di questo PC se c’è, senza crearne un’altra', async () => {
    onCommand('connections_list', page(conn(1), conn(2, { ownership: 'this_device', can_connect: true })))
    onCommand('vpn_connect', null)
    await connectProject(7, 'PC di Anna')
    expect(cmds()).toEqual(['connections_list', 'vpn_connect'])
    expect(calls[1].args).toEqual({ projectId: 7, connectionId: 2 })
  })

  it('la prima volta crea la connessione col nome del PC e poi si collega', async () => {
    let created = false
    onCommand('connections_list', () =>
      created ? page(conn(1), conn(9, { ownership: 'this_device', can_connect: true })) : page(conn(1)))
    onCommand('connection_create', () => { created = true; return conn(9) })
    onCommand('vpn_connect', null)
    await connectProject(7, 'PC di Anna')
    expect(cmds()).toEqual(['connections_list', 'connection_create', 'connections_list', 'vpn_connect'])
    expect(calls[1].args).toEqual({ projectId: 7, name: 'PC di Anna' })
    expect(calls[3].args).toEqual({ projectId: 7, connectionId: 9 })
  })

  it('se il server dice che c’è già (doppio clic), la rilegge e si collega', async () => {
    let n = 0
    onCommand('connections_list', () => (n++ === 0 ? page() : page(conn(4, { ownership: 'this_device', can_connect: true }))))
    onCommand('connection_create', fail('key_already_in_project'))
    onCommand('vpn_connect', null)
    await connectProject(7, 'PC')
    expect(calls[calls.length - 1].args).toEqual({ projectId: 7, connectionId: 4 })
  })

  it('connessione disattivata nel pannello: errore chiaro, niente tunnel', async () => {
    onCommand('connections_list', page(conn(2, { ownership: 'this_device', can_connect: false, connection_enabled: false })))
    await expect(connectProject(7, 'PC')).rejects.toMatchObject({ code: 'connection_disabled' })
    expect(cmds()).not.toContain('vpn_connect')
  })

  it('altri errori della creazione arrivano a chi chiama', async () => {
    onCommand('connections_list', page())
    onCommand('connection_create', fail('no_ip_available'))
    await expect(connectProject(7, 'PC')).rejects.toMatchObject({ code: 'no_ip_available' })
  })
})
