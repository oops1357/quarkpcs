export interface QuarkEntry {
  fid: string
  parent_fid: string
  name: string
  is_dir: boolean
  size: number
  md5?: string
  content_type?: string
  created_at?: string
  updated_at?: string
}

export interface BreadcrumbItem {
  fid: string
  name: string
}

export interface LocalEntry {
  name: string
  path: string
  is_dir: boolean
  size: number
  modified?: string
}
