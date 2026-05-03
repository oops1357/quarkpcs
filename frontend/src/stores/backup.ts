import { defineStore } from 'pinia'
import { ref } from 'vue'
import * as backupApi from '@/api/backup'
import type { BackupConfig, BackupHistory } from '@/types/backup'

export const useBackupStore = defineStore('backup', () => {
  const configs = ref<BackupConfig[]>([])
  const history = ref<BackupHistory[]>([])
  const loading = ref(false)
  const runningConfigs = ref<Set<number>>(new Set())

  async function fetchConfigs() {
    try {
      const resp = await backupApi.getConfigs()
      configs.value = resp.data
    } catch { /* ignore */ }
  }

  async function fetchHistory(configId?: number) {
    loading.value = true
    try {
      const resp = await backupApi.getHistory(configId)
      history.value = resp.data
    } finally {
      loading.value = false
    }
  }

  async function createConfig(data: Partial<BackupConfig>) {
    await backupApi.createConfig(data)
    await fetchConfigs()
  }

  async function updateConfig(id: number, data: Partial<BackupConfig>) {
    await backupApi.updateConfig(id, data)
    await fetchConfigs()
  }

  async function deleteConfig(id: number) {
    await backupApi.deleteConfig(id)
    await fetchConfigs()
  }

  async function triggerBackup(id: number) {
    await backupApi.triggerBackup(id)
  }

  async function toggleConfig(id: number, enabled: boolean) {
    if (enabled) {
      await backupApi.enableConfig(id)
    } else {
      await backupApi.disableConfig(id)
    }
    await fetchConfigs()
  }

  async function fetchStatus() {
    try {
      const resp = await backupApi.getBackupStatus()
      runningConfigs.value = new Set(resp.data.running_configs)
    } catch { /* ignore */ }
  }

  return {
    configs, history, loading, runningConfigs,
    fetchConfigs, fetchHistory,
    createConfig, updateConfig, deleteConfig,
    triggerBackup, toggleConfig, fetchStatus,
  }
})
