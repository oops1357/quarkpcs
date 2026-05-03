export interface TransferTask {
  id: number
  task_type: 'download' | 'upload'
  remote_name: string
  local_path: string
  status: 'pending' | 'running' | 'paused' | 'completed' | 'failed' | 'cancelled'
  percent: number
  file_size: number
  transferred_bytes: number
  speed_bytes_per_sec: number
  error?: string
  created_at: string
}

export interface TransferProgress {
  task_id: number
  remote_name: string
  percent: number
  transferred_bytes: number
  total_bytes: number
  speed_bytes_per_sec: number
  eta_seconds: number
  status: string
}
