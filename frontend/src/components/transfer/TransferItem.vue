<template>
  <div class="transfer-item">
    <div class="transfer-icon">
      <el-icon :size="24"><Document /></el-icon>
    </div>
    <div class="transfer-info">
      <div class="transfer-name">{{ task.remote_name }}</div>
      <div class="transfer-detail">
        <template v-if="task.status === 'running'">
          <span class="transfer-speed">{{ formatSpeed(task.speed_bytes_per_sec) }}</span>
          <span class="transfer-size">
            {{ formatFileSize(task.transferred_bytes) }} / {{ formatFileSize(task.file_size) }}
          </span>
        </template>
        <template v-else-if="task.status === 'completed'">
          <span class="text-success">已完成</span>
          <span>{{ formatFileSize(task.file_size) }}</span>
        </template>
        <template v-else-if="task.status === 'failed'">
          <span class="text-danger">失败</span>
          <span>{{ task.error || '未知错误' }}</span>
        </template>
        <template v-else>
          <span>{{ statusText }}</span>
        </template>
      </div>
      <el-progress
        v-if="task.status === 'running'"
        :percentage="Math.round(task.percent)"
        :stroke-width="6"
        :show-text="true"
      />
    </div>
    <div class="transfer-actions">
      <el-button
        v-if="task.status === 'running'"
        size="small"
        circle
        @click="$emit('cancel')"
      >
        <el-icon><Close /></el-icon>
      </el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { TransferTask } from '@/types/transfer'
import { formatFileSize, formatSpeed } from '@/utils/format'

const props = defineProps<{ task: TransferTask }>()
defineEmits<{ cancel: [] }>()

const statusText = computed(() => {
  const map: Record<string, string> = {
    pending: '等待中', running: '传输中', paused: '已暂停',
    completed: '已完成', failed: '失败', cancelled: '已取消',
  }
  return map[props.task.status] || props.task.status
})
</script>

<style scoped>
.transfer-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 0;
  border-bottom: 1px solid #f0f0f0;
}
.transfer-icon { color: #409eff; }
.transfer-info { flex: 1; min-width: 0; }
.transfer-name {
  font-size: 14px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.transfer-detail {
  display: flex;
  gap: 16px;
  font-size: 12px;
  color: #909399;
  margin: 4px 0 8px;
}
.text-success { color: #67c23a; }
.text-danger { color: #f56c6c; }
</style>
