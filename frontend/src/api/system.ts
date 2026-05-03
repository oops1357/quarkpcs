import api from './index'
import type { ApiResponse } from '@/types/api'

export async function getSystemInfo() {
  return api.get('/system/info') as Promise<ApiResponse<{ version: string; build: string; name: string }>>
}

export async function setAuth(cookie: string) {
  return api.post('/system/auth', { cookie }) as Promise<ApiResponse<{ valid: boolean; nick_name?: string }>>
}

export async function getAuthStatus() {
  return api.get('/system/auth/status') as Promise<ApiResponse<{ valid: boolean; nick_name?: string; reason?: string }>>
}

export async function getSettings() {
  return api.get('/system/settings') as Promise<ApiResponse<Record<string, string>>>
}

export async function updateSettings(settings: Record<string, string>) {
  return api.put('/system/settings', { settings }) as Promise<ApiResponse<null>>
}

export async function getLocalList(path: string, page = 1, pageSize = 100) {
  return api.get('/local/list', { params: { path, page, page_size: pageSize } })
    as Promise<ApiResponse<{ entries: any[]; total: number; parent?: string }>>
}

export async function getDrives() {
  return api.get('/local/drives') as Promise<ApiResponse<{ name: string; path: string }[]>>
}
