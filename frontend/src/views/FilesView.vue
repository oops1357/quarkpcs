<template>
  <div class="files-view">
    <h2 class="page-title">文件管理</h2>

    <div class="files-breadcrumb">
      <FileBreadcrumb :path="store.breadcrumb" @navigate="store.navigateTo" />
    </div>

    <FileToolbar
      :selected-count="store.selectedFids.size"
      @upload="showUpload = true"
      @mkdir="showMkdir = true"
      @delete-selected="handleDeleteSelected"
      @download-selected="handleDownloadSelected"
      @search="store.search"
      @refresh="store.fetchFiles()"
    />

    <FileTable
      :entries="store.entries"
      :loading="store.loading"
      @navigate="store.navigateTo"
      @download="handleDownload"
      @rename="handleRenameClick"
      @move="handleMoveClick"
      @delete="handleDeleteClick"
    />

    <div class="files-pagination" v-if="store.total > store.pageSize">
      <el-pagination
        :current-page="store.currentPage"
        :page-size="store.pageSize"
        :total="store.total"
        layout="total, prev, pager, next"
        @current-change="(p: number) => store.fetchFiles(undefined, p)"
        small
      />
    </div>

    <UploadDialog
      v-model:visible="showUpload"
      :target-dir-fid="store.currentDirFid"
      :target-dir-name="currentDirName"
      @uploaded="store.fetchFiles()"
      @cancel="showUpload = false"
    />

    <MkdirDialog
      v-model:visible="showMkdir"
      @confirm="handleMkdir"
      @cancel="showMkdir = false"
    />

    <RenameDialog
      v-model:visible="showRename"
      :current-name="renameTarget?.name"
      @confirm="handleRename"
      @cancel="showRename = false"
    />

    <MoveDialog
      v-model:visible="showMove"
      @confirm="handleMove"
      @cancel="showMove = false"
    />

    <ConfirmDialog
      v-model:visible="showDeleteConfirm"
      title="确认删除"
      :message="deleteMessage"
      @confirm="handleDeleteConfirm"
      @cancel="showDeleteConfirm = false"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { useFilesStore } from '@/stores/files'
import FileBreadcrumb from '@/components/file/FileBreadcrumb.vue'
import FileToolbar from '@/components/file/FileToolbar.vue'
import FileTable from '@/components/file/FileTable.vue'
import UploadDialog from '@/components/file/UploadDialog.vue'
import MkdirDialog from '@/components/file/MkdirDialog.vue'
import RenameDialog from '@/components/file/RenameDialog.vue'
import MoveDialog from '@/components/file/MoveDialog.vue'
import ConfirmDialog from '@/components/common/ConfirmDialog.vue'
import * as downloadApi from '@/api/download'
import type { QuarkEntry } from '@/types/file'

const store = useFilesStore()

const showUpload = ref(false)
const showMkdir = ref(false)
const showRename = ref(false)
const showMove = ref(false)
const showDeleteConfirm = ref(false)

const renameTarget = ref<QuarkEntry | null>(null)
const moveTarget = ref<QuarkEntry | null>(null)
const deleteTarget = ref<QuarkEntry | null>(null)
const deleteMessage = computed(() => {
  if (store.selectedFids.size > 1) return `确认删除 ${store.selectedFids.size} 个文件?`
  const name = deleteTarget.value?.name || store.entries.find(e => store.selectedFids.has(e.fid))?.name
  return `确认删除 "${name || '选中文件'}" ?`
})

const currentDirName = computed(() => {
  const bc = store.breadcrumb
  return bc.length > 0 ? bc[bc.length - 1].name : '根目录'
})

function handleMkdir(name: string) {
  store.createFolder(name).then(() => ElMessage.success('创建成功'))
}

function handleRenameClick(entry: QuarkEntry) {
  renameTarget.value = entry
  showRename.value = true
}

function handleRename(newName: string) {
  if (renameTarget.value) {
    store.renameItem(renameTarget.value.fid, newName).then(() => ElMessage.success('重命名成功'))
  }
}

function handleMoveClick(entry: QuarkEntry) {
  moveTarget.value = entry
  showMove.value = true
}

function handleMove(targetFid: string) {
  const fids = moveTarget.value ? [moveTarget.value.fid] : []
  if (fids.length > 0) {
    store.moveItems(fids, targetFid).then(() => ElMessage.success('移动成功'))
  }
}

function handleDeleteClick(entry: QuarkEntry) {
  deleteTarget.value = entry
  showDeleteConfirm.value = true
}

function handleDeleteSelected() {
  deleteTarget.value = null
  showDeleteConfirm.value = true
}

function handleDeleteConfirm() {
  const fids = deleteTarget.value
    ? [deleteTarget.value.fid]
    : [...store.selectedFids]
  store.deleteItems(fids).then(() => ElMessage.success('删除成功'))
}

function handleDownload(entry: QuarkEntry) {
  downloadApi.startDownload(entry.fid).then(() => {
    ElMessage.success('开始下载')
  }).catch((e: any) => {
    ElMessage.error(`下载失败: ${e.message}`)
  })
}

function handleDownloadSelected() {
  const fids = [...store.selectedFids]
  if (fids.length === 0) return
  downloadApi.startBatchDownload(fids).then((resp: any) => {
    ElMessage.success(`已开始 ${resp.data.task_ids.length} 个下载任务`)
  })
}

onMounted(() => {
  store.fetchFiles()
})
</script>

<style scoped>
.files-view { max-width: 1200px; }
.page-title { margin: 0 0 16px; font-size: 22px; }
.files-breadcrumb { margin-bottom: 16px; padding: 8px 12px; background: #fff; border-radius: 4px; }
.files-pagination { margin-top: 16px; display: flex; justify-content: center; }
</style>
