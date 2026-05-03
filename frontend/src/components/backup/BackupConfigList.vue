<template>
  <div class="config-list">
    <el-card
      v-for="config in configs"
      :key="config.id"
      class="config-card"
      shadow="hover"
    >
      <div class="config-header">
        <div class="config-name">
          <el-icon :size="18"><FolderOpened /></el-icon>
          <span>{{ config.name }}</span>
          <el-tag size="small" :type="config.enabled ? 'success' : 'info'">
            {{ config.enabled ? '运行中' : '已停用' }}
          </el-tag>
        </div>
        <div class="config-actions">
          <el-switch
            :model-value="config.enabled"
            @change="$emit('toggle', config.id, $event)"
            size="small"
          />
          <el-button size="small" @click="$emit('trigger', config.id)" :disabled="!config.enabled">
            立即备份
          </el-button>
          <el-button size="small" @click="$emit('edit', config)">编辑</el-button>
          <el-button size="small" type="danger" @click="$emit('delete', config.id)">删除</el-button>
        </div>
      </div>
      <div class="config-detail">
        <el-descriptions :column="2" size="small">
          <el-descriptions-item label="本地路径">{{ config.local_path }}</el-descriptions-item>
          <el-descriptions-item label="远程目录ID">{{ config.remote_pdir_fid }}</el-descriptions-item>
          <el-descriptions-item label="监控模式">
            <el-tag size="small">
              {{ config.watch_mode === 'realtime' ? '实时' : config.watch_mode === 'poll' ? '定时' : '手动' }}
            </el-tag>
          </el-descriptions-item>
          <el-descriptions-item label="冲突策略">{{ config.conflict_strategy }}</el-descriptions-item>
        </el-descriptions>
      </div>
    </el-card>
    <EmptyState v-if="configs.length === 0" description="暂无备份配置" />
  </div>
</template>

<script setup lang="ts">
import type { BackupConfig } from '@/types/backup'
import EmptyState from '@/components/common/EmptyState.vue'

defineProps<{ configs: BackupConfig[] }>()
defineEmits<{
  toggle: [id: number, enabled: boolean]
  trigger: [id: number]
  edit: [config: BackupConfig]
  delete: [id: number]
}>()
</script>

<style scoped>
.config-list { display: flex; flex-direction: column; gap: 16px; }
.config-card { padding: 8px; }
.config-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}
.config-name {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 15px;
  font-weight: 600;
}
.config-actions { display: flex; gap: 8px; }
</style>
