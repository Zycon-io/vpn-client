// Comandi Tauri tipizzati. Nessuno restituisce token o chiavi private.
import { invoke } from '@tauri-apps/api/core'
import { toAppError } from './errors'
import type {
  AppInfo, ConnectionsPage, DeviceRecord, DeviceStatus, DeviceView, LanguagePref, LoginOutcome,
  ProvidersInfo, ServerPage, ServiceStatus, SessionInfo, SettingsView, ThemePref, UpdateInfo, VpnConnection,
  VpnProject, VpnSnapshot,
} from './types'

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args)
  } catch (err) {
    throw toAppError(err)
  }
}

export const api = {
  sessionRestore: () => call<SessionInfo>('session_restore'),
  login: (username: string, password: string) => call<LoginOutcome>('auth_login', { username, password }),
  verifyOtp: (code: string) => call<LoginOutcome>('auth_verify_otp', { code }),
  retryLogin: () => call<LoginOutcome>('auth_retry'),
  cancelAuth: () => call<void>('auth_cancel'),
  providers: () => call<ProvidersInfo>('auth_providers'),
  oauth: (provider: 'google' | 'microsoft') => call<LoginOutcome>('auth_oauth', { provider }),
  logout: (forgetDevice: boolean) => call<void>('auth_logout', { forgetDevice }),
  openServerPage: (page: ServerPage, lang: string, vaiA?: string | null) =>
    call<void>('open_server_page', { page, lang, vaiA: vaiA ?? null }),

  projects: () => call<VpnProject[]>('projects_list'),
  connections: (projectId: number) => call<ConnectionsPage>('connections_list', { projectId }),
  createConnection: (projectId: number, name: string) =>
    call<VpnConnection>('connection_create', { projectId, name }),

  deviceStatus: () => call<DeviceStatus>('device_status'),
  deviceSetup: (name: string) => call<DeviceRecord>('device_setup', { name }),
  devices: () => call<DeviceView[]>('devices_list'),
  revokeDevice: (keyId: number) => call<void>('device_revoke', { keyId }),
  importKey: (privateKey: string) => call<DeviceRecord>('device_import', { privateKey }),

  connect: (projectId: number, connectionId: number) =>
    call<void>('vpn_connect', { projectId, connectionId }),
  disconnect: () => call<void>('vpn_disconnect'),
  vpnState: () => call<VpnSnapshot>('vpn_state'),

  settings: () => call<SettingsView>('settings_get'),
  setServer: (url: string) => call<string>('settings_set_server', { url }),
  setLanguage: (language: LanguagePref, resolved: string) =>
    call<void>('settings_set_language', { language, resolved }),
  uiLanguage: (resolved: string) => call<void>('ui_language', { resolved }),
  setTheme: (theme: ThemePref) => call<void>('settings_set_theme', { theme }),
  setAutostart: (enabled: boolean) => call<boolean>('settings_set_autostart', { enabled }),

  appInfo: () => call<AppInfo>('app_info'),
  diagnostics: () => call<string>('diagnostics_report'),
  copyDiagnostics: () => call<void>('diagnostics_copy'),
  checkUpdate: () => call<UpdateInfo>('update_check'),
  installUpdate: () => call<void>('update_install'),

  serviceStatus: () => call<ServiceStatus>('service_status'),
  installService: () => call<ServiceStatus>('service_install'),
  uninstallService: () => call<ServiceStatus>('service_uninstall'),
  relaunchForService: () => call<void>('service_relaunch'),
}
