<template>
  <el-dialog
    :model-value="visible"
    title="移动到..."
    width="500px"
    @update:model-value="$emit('update:visible', $event)"
  >
    <div class="move-dialog">
      <FileBreadcrumb :path="breadcrumb" @navigate="loadDir" />
      <el-table
        :data="entries"
        height="300px"
        v-loading="loading"
        highlight-current-row
        @row-dblclick="handleSelect"
        style="margin-top: 12px"
      >
        <el-table-column label="名称">
          <template #default="{ row }">
            <div class="dir-row" @click="handleSelect(row)">
              <el-icon><Folder /></el-icon>
              <span>{{ row.name }}</span>
            </div>
          </template>
        </el-table-column>
      </el-table>
    </div>
    <template #footer>
      <el-button @click="$emit('cancel')">取消</el-button>
      <el-button type="primary" @click="handleConfirm">移动到此处</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import * as filesApi from '@/api/files'
import type { QuarkEntry, BreadcrumbItem } from '@/types/file'
import FileBreadcrumb from './FileBreadcrumb.vue'

const props = defineProps<{ visible: boolean }>()

const emit = defineEmits<{
  'update:visible': [val: boolean]
  confirm: [targetFid: string]
  cancel: []
}>()

const entries = ref<QuarkEntry[]>([])
const breadcrumb = ref<BreadcrumbItem[]>([{ fid: '0', name: '根目录' }])
const currentFid = ref('0')
const loading = ref(false)

async function loadDir(fid: string) {
  currentFid.value = fid
  loading.value = true
  try {
    const resp = await filesApi.getFileList(fid, 1, 200)
    entries.value = resp.data.entries.filter(e => e.is_dir)
    const bc = await filesApi.getBreadcrumb(fid)
    breadcrumb.value = bc.data
  } catch { /* ignore */ }
  finally { loading.value = false }
}

function handleSelect(row: QuarkEntry) {
  if (row.is_dir) loadDir(row.fid)
}

function handleConfirm() {
  emit('confirm', currentFid.value)
  emit('update:visible', false)
}

watch(() => props.visible, (v) => {
  if (v) loadDir('0')
})
</script>

<style scoped>
.dir-row {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}
</style>
