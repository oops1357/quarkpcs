<template>
  <el-table :data="history" style="width: 100%" v-loading="loading">
    <el-table-column label="时间" width="170">
      <template #default="{ row }">
        {{ formatDate(row.started_at) }}
      </template>
    </el-table-column>
    <el-table-column label="状态" width="100">
      <template #default="{ row }">
        <el-tag :type="statusType(row.status)" size="small">{{ statusText(row.status) }}</el-tag>
      </template>
    </el-table-column>
    <el-table-column label="触发方式" width="90">
      <template #default="{ row }">
        {{ triggerText(row.trigger) }}
      </template>
    </el-table-column>
    <el-table-column label="扫描" width="70" align="center">
      <template #default="{ row }">{{ row.files_scanned }}</template>
    </el-table-column>
    <el-table-column label="上传" width="70" align="center">
      <template #default="{ row }">{{ row.files_uploaded }}</template>
    </el-table-column>
    <el-table-column label="跳过" width="70" align="center">
      <template #default="{ row }">{{ row.files_skipped }}</template>
    </el-table-column>
    <el-table-column label="失败" width="70" align="center">
      <template #default="{ row }">
        <span :style="{ color: row.files_failed > 0 ? '#f56c6c' : '' }">{{ row.files_failed }}</span>
      </template>
    </el-table-column>
    <el-table-column label="耗时" width="100">
      <template #default="{ row }">
        {{ durationText(row.started_at, row.finished_at) }}
      </template>
    </el-table-column>
    <el-table-column label="操作" width="80">
      <template #default="{ row }">
        <el-button size="small" text @click="$emit('viewDetail', row)">详情</el-button>
      </template>
    </el-table-column>
  </el-table>
</template>

<script setup lang="ts">
import type { BackupHistory } from '@/types/backup'
import { formatDate } from '@/utils/format'

defineProps<{ history: BackupHistory[]; loading: boolean }>()
defineEmits<{ viewDetail: [row: BackupHistory] }>()

function statusType(s: string) {
  return s === 'success' ? 'success' : s === 'failed' ? 'danger' : s === 'running' ? 'warning' : 'info'
}

function statusText(s: string) {
  return s === 'success' ? '成功' : s === 'failed' ? '失败' : s === 'running' ? '进行中' : '已取消'
}

function triggerText(t: string) {
  return t === 'manual' ? '手动' : t === 'watch' ? '监控' : t === 'poll' ? '定时' : '计划'
}

function durationText(start: string, end?: string): string {
  if (!end) return '-'
  const s = new Date(start).getTime()
  const e = new Date(end).getTime()
  const diff = Math.round((e - s) / 1000)
  if (diff < 60) return `${diff}s`
  if (diff < 3600) return `${Math.floor(diff / 60)}m`
  return `${Math.floor(diff / 3600)}h${Math.floor((diff % 3600) / 60)}m`
}
</script>
