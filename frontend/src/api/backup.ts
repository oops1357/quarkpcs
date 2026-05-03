import api from './index'
import type { ApiResponse } from '@/types/api'
import type { BackupConfig, BackupHistory, BackupFileRecord } from '@/types/backup'

export async function getConfigs() {
  return api.get('/backup/configs') as Promise<ApiResponse<BackupConfig[]>>
}

export async function createConfig(data: Partial<BackupConfig>) {
  return api.post('/backup/configs', data) as Promise<ApiResponse<{ id: number }>>
}

export async function updateConfig(id: number, data: Partial<BackupConfig>) {
  return api.put(`/backup/configs/${id}`, data) as Promise<ApiResponse<null>>
}

export async function deleteConfig(id: number) {
  return api.delete(`/backup/configs/${id}`) as Promise<ApiResponse<null>>
}

export async function triggerBackup(id: number) {
  return api.post(`/backup/configs/${id}/trigger`) as Promise<ApiResponse<{ config_id: number }>>
}

export async function enableConfig(id: number) {
  return api.post(`/backup/configs/${id}/enable`) as Promise<ApiResponse<null>>
}

export async function disableConfig(id: number) {
  return api.post(`/backup/configs/${id}/disable`) as Promise<ApiResponse<null>>
}

export async function getHistory(configId?: number, page = 1, pageSize = 20) {
  return api.get('/backup/history', { params: { config_id: configId, page, page_size: pageSize } })
    as Promise<ApiResponse<BackupHistory[]>>
}

export async function getHistoryFiles(historyId: number, page = 1, pageSize = 100) {
  return api.get(`/backup/history/${historyId}/files`, { params: { page, page_size: pageSize } })
    as Promise<ApiResponse<BackupFileRecord[]>>
}

export async function getBackupStatus() {
  return api.get('/backup/status') as Promise<ApiResponse<{ running_configs: number[] }>>
}
