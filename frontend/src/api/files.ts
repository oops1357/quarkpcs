import api from './index'
import type { ApiResponse, PaginatedData } from '@/types/api'
import type { QuarkEntry, BreadcrumbItem } from '@/types/file'

export async function getFileList(
  pdirFid = '0',
  page = 1,
  pageSize = 50,
  orderBy = 'updated_at',
  orderDir = 'desc'
) {
  return api.get('/files/list', {
    params: { pdir_fid: pdirFid, page, page_size: pageSize, order_by: orderBy, order_dir: orderDir },
  }) as Promise<ApiResponse<PaginatedData<QuarkEntry>>>
}

export async function searchFiles(query: string, pdirFid = '0', page = 1, pageSize = 50) {
  return api.get('/files/search', {
    params: { query, pdir_fid: pdirFid, page, page_size: pageSize },
  }) as Promise<ApiResponse<PaginatedData<QuarkEntry>>>
}

export async function getFileInfo(fid: string) {
  return api.get('/files/info', { params: { fid } }) as Promise<ApiResponse<QuarkEntry>>
}

export async function getBreadcrumb(fid: string) {
  return api.get('/files/breadcrumb', { params: { fid } }) as Promise<ApiResponse<BreadcrumbItem[]>>
}

export async function mkdir(pdirFid: string, name: string) {
  return api.post('/files/mkdir', { pdir_fid: pdirFid, name }) as Promise<ApiResponse<QuarkEntry>>
}

export async function renameFile(fid: string, newName: string) {
  return api.post('/files/rename', { fid, new_name: newName }) as Promise<ApiResponse<null>>
}

export async function deleteFiles(fids: string[]) {
  return api.post('/files/delete', { fids }) as Promise<ApiResponse<null>>
}

export async function moveFiles(fids: string[], targetPdirFid: string) {
  return api.post('/files/move', { fids, target_pdir_fid: targetPdirFid }) as Promise<ApiResponse<null>>
}
