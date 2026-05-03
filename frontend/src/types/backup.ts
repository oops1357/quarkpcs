export interface BackupConfig {
  id: number
  name: string
  local_path: string
  remote_pdir_fid: string
  direction: 'upload' | 'download'
  enabled: boolean
  watch_mode: 'realtime' | 'poll' | 'manual'
  poll_interval_secs: number
  conflict_strategy: 'overwrite' | 'skip' | 'rename'
  include_patterns?: string
  exclude_patterns?: string
  max_file_size_bytes?: number
  created_at: string
  updated_at: string
}

export interface BackupHistory {
  id: number
  config_id: number
  status: 'running' | 'success' | 'failed' | 'cancelled'
  trigger: 'manual' | 'watch' | 'poll' | 'scheduled'
  files_scanned: number
  files_uploaded: number
  files_skipped: number
  files_failed: number
  total_bytes: number
  transferred_bytes: number
  error_message?: string
  started_at: string
  finished_at?: string
}

export interface BackupFileRecord {
  id: number
  config_id: number
  history_id: number
  local_path: string
  relative_path: string
  remote_fid?: string
  remote_name?: string
  file_size: number
  file_md5?: string
  status: 'pending' | 'uploading' | 'completed' | 'skipped' | 'failed'
  error_message?: string
  uploaded_at?: string
}
