<template>
  <el-dialog
    :model-value="visible"
    title="选择本地文件夹"
    width="600px"
    @update:model-value="$emit('update:visible', $event)"
  >
    <div class="picker">
      <div class="picker-breadcrumb">
        <el-button size="small" @click="goUp" :disabled="!parentPath">
          <el-icon><ArrowLeft /></el-icon>
        </el-button>
        <span class="current-path">{{ currentPath }}</span>
      </div>
      <el-table
        :data="entries"
        height="350px"
        v-loading="loading"
        highlight-current-row
        @row-dblclick="handleEnter"
      >
        <el-table-column label="名称">
          <template #default="{ row }">
            <div class="picker-row" @click="handleEnter(row)">
              <el-icon :size="20" color="#409eff"><Folder /></el-icon>
              <span>{{ row.name }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="修改时间" width="170">
          <template #default="{ row }">{{ row.modified || '-' }}</template>
        </el-table-column>
      </el-table>
    </div>
    <template #footer>
      <el-button @click="$emit('cancel')">取消</el-button>
      <el-button type="primary" @click="handleSelect">选择此文件夹</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import * as systemApi from '@/api/system'

const props = defineProps<{ visible: boolean }>()
const emit = defineEmits<{
  'update:visible': [val: boolean]
  select: [path: string]
  cancel: []
}>()

const entries = ref<any[]>([])
const currentPath = ref('')
const parentPath = ref<string | null>(null)
const loading = ref(false)

async function loadDir(path: string) {
  loading.value = true
  try {
    const resp = await systemApi.getLocalList(path)
    entries.value = resp.data.entries.filter((e: any) => e.is_dir)
    currentPath.value = path
    parentPath.value = resp.data.parent || null
  } finally {
    loading.value = false
  }
}

function handleEnter(row: any) {
  if (row.is_dir) loadDir(row.path)
}

function goUp() {
  if (parentPath.value) loadDir(parentPath.value)
}

function handleSelect() {
  emit('select', currentPath.value)
  emit('update:visible', false)
}

watch(() => props.visible, async (v) => {
  if (v) {
    // Load drives first
    try {
      const resp = await systemApi.getDrives()
      entries.value = resp.data.filter((d: any) => d.path)
      currentPath.value = ''
      parentPath.value = null
    } catch {
      loadDir('/')
    }
  }
})
</script>

<style scoped>
.picker-breadcrumb {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 12px;
}
.current-path { font-size: 13px; color: #606266; }
.picker-row {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}
</style>
