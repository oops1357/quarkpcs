<template>
  <div class="home">
    <h2 class="page-title">概览</h2>
    <el-row :gutter="20">
      <el-col :span="6">
        <el-card shadow="hover" class="stat-card">
          <el-statistic title="网盘容量" :value="usedPercent" suffix="%">
            <template #prefix>
              <el-icon :size="24" color="#409eff"><PieChart /></el-icon>
            </template>
          </el-statistic>
          <el-progress :percentage="usedPercent" :stroke-width="8" :color="progressColor" />
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card shadow="hover" class="stat-card">
          <el-statistic title="下载任务" :value="downloadCount">
            <template #prefix>
              <el-icon :size="24" color="#67c23a"><Download /></el-icon>
            </template>
          </el-statistic>
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card shadow="hover" class="stat-card">
          <el-statistic title="备份配置" :value="backupConfigCount">
            <template #prefix>
              <el-icon :size="24" color="#e6a23c"><Clock /></el-icon>
            </template>
          </el-statistic>
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card shadow="hover" class="stat-card">
          <el-statistic title="认证状态" :value="systemStore.authValid ? '已登录' : '未登录'">
            <template #prefix>
              <el-icon :size="24" :color="systemStore.authValid ? '#67c23a' : '#f56c6c'">
                <UserFilled />
              </el-icon>
            </template>
          </el-statistic>
        </el-card>
      </el-col>
    </el-row>

    <el-row :gutter="20" style="margin-top: 20px">
      <el-col :span="12">
        <el-card header="最近传输" shadow="hover">
          <div v-if="recentTransfers.length > 0">
            <div v-for="t in recentTransfers" :key="t.id" class="recent-item">
              <el-icon><Document /></el-icon>
              <span>{{ t.remote_name }}</span>
              <el-tag size="small" :type="t.status === 'completed' ? 'success' : 'info'">
                {{ t.status }}
              </el-tag>
            </div>
          </div>
          <EmptyState v-else description="暂无传输记录" :image-size="60" />
        </el-card>
      </el-col>
      <el-col :span="12">
        <el-card header="快捷操作" shadow="hover">
          <el-space direction="vertical" :size="12" style="width: 100%">
            <el-button type="primary" @click="$router.push('/files')" style="width: 100%">
              <el-icon><Folder /></el-icon> 文件管理
            </el-button>
            <el-button @click="$router.push('/backup')" style="width: 100%">
              <el-icon><Clock /></el-icon> 新建备份任务
            </el-button>
            <el-button @click="$router.push('/settings')" style="width: 100%">
              <el-icon><Setting /></el-icon> 设置认证
            </el-button>
          </el-space>
        </el-card>
      </el-col>
    </el-row>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useSystemStore } from '@/stores/system'
import { useTransfersStore } from '@/stores/transfers'
import { useBackupStore } from '@/stores/backup'
import EmptyState from '@/components/common/EmptyState.vue'

const systemStore = useSystemStore()
const transfersStore = useTransfersStore()
const backupStore = useBackupStore()

const downloadCount = computed(() => transfersStore.downloadTasks.filter(t => t.status === 'running').length)
const backupConfigCount = computed(() => backupStore.configs.length)

const usedPercent = computed(() => {
  if (!systemStore.totalSize || !systemStore.usedSize) return 0
  return Math.round((systemStore.usedSize / systemStore.totalSize) * 100)
})

const progressColor = computed(() => {
  if (usedPercent.value > 80) return '#f56c6c'
  if (usedPercent.value > 60) return '#e6a23c'
  return '#409eff'
})

const recentTransfers = computed(() => {
  return [...transfersStore.downloadTasks, ...transfersStore.uploadTasks]
    .filter(t => t.status === 'completed' || t.status === 'running')
    .slice(0, 5)
})

onMounted(() => {
  systemStore.checkAuth()
  systemStore.fetchInfo()
  backupStore.fetchConfigs()
  transfersStore.fetchAll()
})
</script>

<style scoped>
.home { max-width: 1200px; }
.page-title { margin: 0 0 20px; font-size: 22px; }
.stat-card { text-align: center; }
.recent-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 0;
  border-bottom: 1px solid #f5f5f5;
}
</style>
