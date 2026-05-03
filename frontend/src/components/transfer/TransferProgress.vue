<template>
  <div class="progress-wrapper">
    <el-progress
      :percentage="Math.round(percent)"
      :status="status === 'failed' ? 'exception' : status === 'completed' ? 'success' : undefined"
      :stroke-width="strokeWidth"
    />
    <div v-if="showDetail" class="progress-detail">
      <span>{{ formatFileSize(transferred) }} / {{ formatFileSize(total) }}</span>
      <span v-if="speed > 0">{{ formatSpeed(speed) }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { formatFileSize, formatSpeed } from '@/utils/format'

withDefaults(defineProps<{
  percent: number
  status?: string
  transferred?: number
  total?: number
  speed?: number
  showDetail?: boolean
  strokeWidth?: number
}>(), {
  status: 'running',
  transferred: 0,
  total: 0,
  speed: 0,
  showDetail: true,
  strokeWidth: 8,
})
</script>

<style scoped>
.progress-detail {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
  color: #909399;
  margin-top: 4px;
}
</style>
