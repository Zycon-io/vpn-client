// Tipi dei comandi Tauri (specchio delle strutture Rust in src-tauri/src).

export interface AppError {
  code: string
  detail: string | null
  status: number | null
  vai_a: string | null
  retry_after: number | null
}

export interface VpnUser {
  id: number
  username: string
  full_name: string
  company_name: string
}

export interface SessionInfo {
  user: VpnUser | null
  server_url: string
  keyring_persistent: boolean
  keyring_problem: string | null
}

export type LoginOutcome = { step: 'done'; user: VpnUser } | { step: 'otp' }

export interface ProvidersInfo {
  google: boolean
  microsoft: boolean
  known: boolean
}

export interface VpnProject {
  id: number
  uuid: string
  identifier: string
  position: string | null
  company_name: string
  vpn_server_endpoint: string | null
  vpn_server_port: number | null
  vpn_server_network: string | null
  vpn_server_created: boolean
  connections_count: number
}

export type Ownership = 'this_device' | 'other_device' | 'unknown' | 'not_mine'

export interface VpnConnection {
  id: number
  uuid: string
  identifier: string
  registration_number: string | null
  vpn_client_ip_address: string | null
  connection_type: string | null
  connection_enabled: boolean
  has_config: boolean
  is_host: boolean
  is_guest: boolean
}

export interface ConnectionView extends VpnConnection {
  ownership: Ownership
  can_connect: boolean
}

export interface ConnectionsPage {
  connections: ConnectionView[]
  ownership_unknown: boolean
}

export interface DeviceRecord {
  name: string
  public_key: string
  user_key_id: number
}

export type DeviceStatus =
  | { state: 'ready'; device: DeviceRecord }
  | { state: 'needs_setup'; suggested_name: string }
  | { state: 'revoked'; device: DeviceRecord }

export interface DeviceView {
  id: number
  name: string
  public_key: string
  created_at: string
  this_device: boolean
}

export type Phase = 'down' | 'connecting' | 'waiting' | 'connected' | 'disconnecting' | 'service_unavailable'

export interface ActiveConnection {
  account: string
  project_id: number
  project_name: string
  connection_id: number
  connection_name: string
}

export interface VpnSnapshot {
  phase: Phase
  active: ActiveConnection | null
  connection_id: number | null
  interface: string | null
  latest_handshake_unix: number | null
  rx_bytes: number
  tx_bytes: number
  endpoint: string | null
  /** Reti del progetto non instradate perché coincidono con la rete locale. */
  skipped_routes: string[]
  server_connected: boolean | null
  error: AppError | null
}

export type LanguagePref = 'system' | 'it' | 'en'
export type ThemePref = 'system' | 'light' | 'dark'

export interface SettingsView {
  server_url: string
  language: LanguagePref
  theme: ThemePref
  autostart: boolean
}

export interface AppInfo {
  version: string
  os: string
  arch: string
}

export interface UpdateProgress {
  downloaded: number
  total: number | null
}

export interface UpdateInfo {
  available: boolean
  version: string | null
  notes: string | null
}

export type ServerPage = 'setup_2fa' | 'signup' | 'password_reset' | 'panel' | 'redirect'

export type ServiceHealth = 'ready' | 'missing' | 'outdated' | 'no_access' | 'relogin' | 'error'

/** Stato del servizio zycon-vpnd e cosa si può fare da qui (src-tauri/src/service_setup). */
export interface ServiceStatus {
  state: ServiceHealth
  installed: string | null
  bundled: string | null
  can_install: boolean
  can_uninstall: boolean
  can_relaunch: boolean
  error: AppError | null
}
