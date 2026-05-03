import api from './index'
import type { ApiResponse } from '@/types/api'
import type { TransferTask, TransferProgress } from '@/types/transfer'

export async function startDownload(fid: string, localDir?: string) {
  return api.post('/download/start', { fid, local_dir: localDir }) as Promise<ApiResponse<{ task_id: number }>>
}

export async function startBatchDownload(fids: string[], localDir?: string) {
  return api.post('/download/start-batch', { fids, local_dir: localDir }) as Promise<ApiResponse<{ task_ids: number[] }>>
}

export async function pauseDownload(taskId: number) {
  return api.post('/download/pause', { task_id: taskId }) as Promise<ApiResponse<null>>
}

export async function resumeDownload(taskId: number) {
  return api.post('/download/resume', { task_id: taskId }) as Promise<ApiResponse<null>>
}

export async function cancelDownload(taskId: number) {
  return api.post('/download/cancel', { task_id: taskId }) as Promise<ApiResponse<null>>
}

export async function getDownloadTasks(status?: string) {
  return api.get('/download/tasks', { params: { status } }) as Promise<ApiResponse<TransferTask[]>>
}

export async function getDownloadProgress() {
  return api.get('/download/progress') as Promise<ApiResponse<TransferProgress[]>>
}
