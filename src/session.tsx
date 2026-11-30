// Contesto della sessione: utente, impostazioni, uscita.
import { createContext, useContext } from 'react'
import type { DeviceRecord, SessionInfo, SettingsView, VpnUser } from './api/types'

export interface Session {
  user: VpnUser
  device: DeviceRecord
  info: SessionInfo
  settings: SettingsView
  updateSettings: (patch: Partial<SettingsView>) => void
  logout: (forgetDevice: boolean) => Promise<void>
  resetDevice: () => void
}

export const SessionContext = createContext<Session | null>(null)

export function useSession(): Session {
  const s = useContext(SessionContext)
  if (!s) throw new Error('useSession fuori da SessionContext')
  return s
}
