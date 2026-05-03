<template>
  <el-table
    :data="entries"
    style="width: 100%"
    v-loading="loading"
    @row-dblclick="onRowDblClick"
    @selection-change="onSelectionChange"
    ref="tableRef"
    highlight-current-row
    stripe
  >
    <el-table-column type="selection" width="45" />
    <el-table-column label="文件名" min-width="280">
      <template #default="{ row }">
        <div class="file-name-cell" @click="row.is_dir ? $emit('navigate', row.fid) : undefined">
          <el-icon :size="20" :color="row.is_dir ? '#409eff' : ''">
            <component :is="getFileIcon(row.name, row.is_dir)" />
          </el-icon>
          <span class="file-name">{{ row.name }}</span>
        </div>
      </template>
    </el-table-column>
    <el-table-column label="大小" width="110" align="right">
      <template #default="{ row }">
        <span v-if="!row.is_dir">{{ formatFileSize(row.size) }}</span>
        <span v-else class="text-muted">-</span>
      </template>
    </el-table-column>
    <el-table-column label="类型" width="90">
      <template #default="{ row }">
        <span v-if="row.is_dir">文件夹</span>
        <span v-else>{{ row.content_type || row.name.split('.').pop()?.toUpperCase() || '-' }}</span>
      </template>
    </el-table-column>
    <el-table-column label="修改时间" width="170">
      <template #default="{ row }">
        {{ formatDate(row.updated_at || row.created_at) }}
      </template>
    </el-table-column>
    <el-table-column label="操作" width="180" fixed="right">
      <template #default="{ row }">
        <el-button-group>
          <el-button size="small" text type="primary" @click="$emit('download', row)">
            下载
          </el-button>
          <el-button size="small" text @click="$emit('rename', row)">
            重命名
          </el-button>
          <el-dropdown trigger="click" @command="(cmd: string) => handleCommand(cmd, row)">
            <el-button size="small" text>
              <el-icon><MoreFilled /></el-icon>
            </el-button>
            <template #dropdown>
              <el-dropdown-menu>
                <el-dropdown-item command="move">移动到</el-dropdown-item>
                <el-dropdown-item command="delete" divided>
                  <span style="color: #f56c6c">删除</span>
                </el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>
        </el-button-group>
      </template>
    </el-table-column>
  </el-table>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import type { QuarkEntry } from '@/types/file'
import { formatFileSize, formatDate } from '@/utils/format'
import { getFileIcon } from '@/utils/constants'

const props = defineProps<{
  entries: QuarkEntry[]
  loading: boolean
}>()

const emit = defineEmits<{
  navigate: [fid: string]
  download: [entry: QuarkEntry]
  rename: [entry: QuarkEntry]
  move: [entry: QuarkEntry]
  delete: [entry: QuarkEntry]
  'update:selected': [entries: QuarkEntry[]]
}>()

const tableRef = ref()

function onRowDblClick(row: QuarkEntry) {
  if (row.is_dir) {
    emit('navigate', row.fid)
  }
}

function onSelectionChange(rows: QuarkEntry[]) {
  emit('update:selected', rows)
}

function handleCommand(cmd: string, row: QuarkEntry) {
  if (cmd === 'move') emit('move', row)
  else if (cmd === 'delete') emit('delete', row)
}

function clearSelection() {
  tableRef.value?.clearSelection()
}

defineExpose({ clearSelection })
</script>

<style scoped>
.file-name-cell {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: default;
}
.file-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.text-muted {
  color: #c0c4cc;
}
</style>
