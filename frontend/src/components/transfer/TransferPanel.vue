<template>
  <el-card>
    <el-tabs v-model="activeTab" @tab-change="onTabChange">
      <el-tab-pane label="下载中" name="download">
        <TransferItem
          v-for="task in store.downloadTasks"
          :key="task.id"
          :task="task"
          @cancel="store.cancelDownload(task.id)"
        />
        <EmptyState v-if="store.downloadTasks.length === 0" description="暂无下载任务" />
      </el-tab-pane>
      <el-tab-pane label="上传中" name="upload">
        <TransferItem
          v-for="task in store.uploadTasks"
          :key="task.id"
          :task="task"
          @cancel="store.cancelUpload(task.id)"
        />
        <EmptyState v-if="store.uploadTasks.length === 0" description="暂无上传任务" />
      </el-tab-pane>
    </el-tabs>
  </el-card>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useTransfersStore } from '@/stores/transfers'
import TransferItem from './TransferItem.vue'
import EmptyState from '@/components/common/EmptyState.vue'
import { useWebSocket } from '@/composables/useWebSocket'

const store = useTransfersStore()
const activeTab = ref('download')

// Start WebSocket connection for real-time updates
useWebSocket()

onMounted(() => {
  store.fetchAll()
})

function onTabChange(tab: any) {
  if (tab === 'download') store.fetchDownloadTasks()
  else store.fetchUploadTasks()
}
</script>
