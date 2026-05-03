import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import * as filesApi from '@/api/files'
import type { QuarkEntry, BreadcrumbItem } from '@/types/file'

export const useFilesStore = defineStore('files', () => {
  const entries = ref<QuarkEntry[]>([])
  const currentDirFid = ref('0')
  const breadcrumb = ref<BreadcrumbItem[]>([{ fid: '0', name: '根目录' }])
  const loading = ref(false)
  const total = ref(0)
  const currentPage = ref(1)
  const pageSize = ref(50)
  const selectedFids = ref<Set<string>>(new Set())
  const searchQuery = ref('')
  const searchMode = ref(false)

  const hasMore = computed(() => entries.value.length < total.value)

  async function fetchFiles(pdirFid?: string, page = 1) {
    loading.value = true
    try {
      if (pdirFid !== undefined) currentDirFid.value = pdirFid

      if (searchMode.value && searchQuery.value) {
        const resp = await filesApi.searchFiles(searchQuery.value, currentDirFid.value, page, pageSize.value)
        entries.value = resp.data.entries
        total.value = resp.data.total
      } else {
        const resp = await filesApi.getFileList(currentDirFid.value, page, pageSize.value)
        entries.value = resp.data.entries
        total.value = resp.data.total
      }

      currentPage.value = page

      // Fetch breadcrumb
      try {
        const bc = await filesApi.getBreadcrumb(currentDirFid.value)
        breadcrumb.value = bc.data
      } catch { /* ignore breadcrumb error */ }
    } finally {
      loading.value = false
    }
  }

  async function navigateTo(fid: string) {
    searchMode.value = false
    searchQuery.value = ''
    selectedFids.value.clear()
    await fetchFiles(fid)
  }

  async function search(query: string) {
    searchQuery.value = query
    searchMode.value = !!query
    if (query) {
      loading.value = true
      try {
        const resp = await filesApi.searchFiles(query, currentDirFid.value, 1, pageSize.value)
        entries.value = resp.data.entries
        total.value = resp.data.total
        currentPage.value = 1
      } finally {
        loading.value = false
      }
    } else {
      await fetchFiles()
    }
  }

  function toggleSelect(fid: string) {
    const s = new Set(selectedFids.value)
    if (s.has(fid)) s.delete(fid)
    else s.add(fid)
    selectedFids.value = s
  }

  function toggleSelectAll() {
    if (selectedFids.value.size === entries.value.length) {
      selectedFids.value = new Set()
    } else {
      selectedFids.value = new Set(entries.value.map(e => e.fid))
    }
  }

  async function createFolder(name: string) {
    await filesApi.mkdir(currentDirFid.value, name)
    await fetchFiles()
  }

  async function renameItem(fid: string, newName: string) {
    await filesApi.renameFile(fid, newName)
    await fetchFiles()
  }

  async function deleteItems(fids: string[]) {
    await filesApi.deleteFiles(fids)
    selectedFids.value.clear()
    await fetchFiles()
  }

  async function moveItems(fids: string[], targetFid: string) {
    await filesApi.moveFiles(fids, targetFid)
    selectedFids.value.clear()
    await fetchFiles()
  }

  return {
    entries, currentDirFid, breadcrumb, loading, total, currentPage, pageSize,
    selectedFids, searchQuery, searchMode, hasMore,
    fetchFiles, navigateTo, search,
    toggleSelect, toggleSelectAll,
    createFolder, renameItem, deleteItems, moveItems,
  }
})
