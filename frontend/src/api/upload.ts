import api from './index'
import type { ApiResponse } from '@/types/api'
import type { TransferTask } from '@/types/transfer'

export async function startUpload(localPaths: string[], pdirFid = '0', conflict = 'overwrite') {
  return api.post('/upload/start', {
    local_paths: localPaths,
    pdir_fid: pdirFid,
    conflict,
  }) as Promise<ApiResponse<{ results: any[] }>>
}

export async function pauseUpload(taskId: number) {
  return api.post('/upload/pause', { task_id: taskId }) as Promise<ApiResponse<null>>
}

export async function resumeUpload(taskId: number) {
  return api.post('/upload/resume', { task_id: taskId }) as Promise<ApiResponse<null>>
}

export async function cancelUpload(taskId: number) {
  return api.post('/upload/cancel', { task_id: taskId }) as Promise<ApiResponse<null>>
}

export async function getUploadTasks(status?: string) {
  return api.get('/upload/tasks', { params: { status } }) as Promise<ApiResponse<TransferTask[]>>
}
