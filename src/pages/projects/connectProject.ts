import { api } from '../../api/commands'
import { appError, toAppError } from '../../api/errors'
import type { ConnectionView } from '../../api/types'

/** La connessione di questo PC nel progetto (riconosciuta dalla chiave pubblica), se c'è. */
async function thisDevice(projectId: number): Promise<ConnectionView | undefined> {
  const page = await api.connections(projectId)
  return page.connections.find((c) => c.ownership === 'this_device')
}

/** «Connetti» su un progetto: usa la connessione di questo PC o, la prima volta, la crea
 *  con la chiave del PC e il suo nome; poi alza il tunnel. Il server rifiuta una seconda
 *  connessione con la stessa chiave (`key_already_in_project`): in quel caso c'è già, e
 *  la si rilegge. Le reti raggiungibili le decide il server (rete del progetto e LAN
 *  esposte dai gateway); la configurazione si scarica a ogni connessione. */
export async function connectProject(projectId: number, deviceName: string): Promise<void> {
  let mine = await thisDevice(projectId)
  if (!mine) {
    try {
      await api.createConnection(projectId, deviceName)
    } catch (err) {
      if (toAppError(err).code !== 'key_already_in_project') throw err
    }
    mine = await thisDevice(projectId)
    if (!mine) throw appError('connection_missing')
  }
  if (!mine.can_connect) throw appError('connection_disabled')
  await api.connect(projectId, mine.id)
}
