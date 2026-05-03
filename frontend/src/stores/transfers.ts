import { defineStore } from 'pinia'
import { ref } from 'vue'
import * as downloadApi from '@/api/download'
import * as uploadApi from '@/api/upload'
import type { TransferTask, TransferProgress } from '@/types/transfer'

export const useTransfersStore = defineStore('transfers', () => {
  const downloadTasks = ref<TransferTask[]>([])
  const uploadTasks = ref<TransferTask[]>([])
  const loading = ref(false)

  async function fetchDownloadTasks(status?: string) {
    try {
      const resp = await downloadApi.getDownloadTasks(status)
      downloadTasks.value = resp.data
    } catch { /* ignore */ }
  }

  async function fetchUploadTasks(status?: string) {
    try {
      const resp = await uploadApi.getUploadTasks(status)
      uploadTasks.value = resp.data
    } catch { /* ignore */ }
  }

  async function fetchAll(status?: string) {
    loading.value = true
    await Promise.all([fetchDownloadTasks(status), fetchUploadTasks(status)])
    loading.value = false
  }

  function updateProgress(progress: TransferProgress) {
    const list = progress.task_type === 'download' ? downloadTasks : uploadTasks
    const idx = list.value.findIndex(t => t.id === progress.task_id)
    if (idx >= 0) {
      list.value[idx] = {
        ...list.value[idx],
        percent: progress.percent,
        transferred_bytes: progress.transferred_bytes,
        speed_bytes_per_sec: progress.speed_bytes_per_sec,
        status: progress.status as TransferTask['status'],
      }
    }
  }

  function updateTaskState(taskId: number, status: string) {
    for (const list of [downloadTasks, uploadTasks]) {
      const idx = list.value.findIndex(t => t.id === taskId)
      if (idx >= 0) {
        list.value[idx].status = status as TransferTask['status']
        return
      }
    }
  }

  async function cancelDownload(taskId: number) {
    await downloadApi.cancelDownload(taskId)
    await fetchDownloadTasks()
  }

  async function cancelUpload(taskId: number) {
    await uploadApi.cancelUpload(taskId)
    await fetchUploadTasks()
  }

  return {
    downloadTasks, uploadTasks, loading,
    fetchDownloadTasks, fetchUploadTasks, fetchAll,
    updateProgress, updateTaskState,
    cancelDownload, cancelUpload,
  }
})
