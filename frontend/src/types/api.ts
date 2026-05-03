export interface ApiResponse<T = any> {
  code: number
  data: T
  message: string
}

export interface PaginatedData<T> {
  entries: T[]
  total: number
  page: number
  page_size: number
  has_more: boolean
}
