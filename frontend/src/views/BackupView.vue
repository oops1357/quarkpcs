<template>
  <div class="backup-view">
    <div class="backup-header">
      <h2 class="page-title">自动备份</h2>
      <el-button type="primary" @click="showConfigForm = true">
        <el-icon><Plus /></el-icon> 新建备份
      </el-button>
    </div>

    <BackupConfigList
      :configs="store.configs"
      @toggle="store.toggleConfig"
      @trigger="store.triggerBackup"
      @edit="handleEdit"
      @delete="handleDelete"
    />

    <el-divider />

    <h3>备份历史</h3>
    <BackupHistoryTable
      :history="store.history"
      :loading="store.loading"
      @view-detail="() => {}"
    />

    <BackupConfigForm
      v-model:visible="showConfigForm"
      :config="editingConfig"
      @save="handleSave"
      @cancel="showConfigForm = false"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { useBackupStore } from '@/stores/backup'
import BackupConfigList from '@/components/backup/BackupConfigList.vue'
import BackupConfigForm from '@/components/backup/BackupConfigForm.vue'
import BackupHistoryTable from '@/components/backup/BackupHistoryTable.vue'
import type { BackupConfig } from '@/types/backup'

const store = useBackupStore()
const showConfigForm = ref(false)
const editingConfig = ref<BackupConfig | null>(null)

function handleEdit(config: BackupConfig) {
  editingConfig.value = config
  showConfigForm.value = true
}

function handleDelete(id: number) {
  ElMessageBox.confirm('确认删除此备份配置?', '确认', {
    confirmButtonText: '删除',
    cancelButtonText: '取消',
    type: 'warning',
  }).then(() => {
    store.deleteConfig(id)
    ElMessage.success('已删除')
  }).catch(() => {})
}

function handleSave(data: any) {
  if (editingConfig.value) {
    store.updateConfig(editingConfig.value.id, data)
    ElMessage.success('已更新')
  } else {
    store.createConfig(data)
    ElMessage.success('已创建')
  }
  editingConfig.value = null
}

onMounted(() => {
  store.fetchConfigs()
  store.fetchHistory()
})
</script>

<style scoped>
.backup-view { max-width: 1000px; }
.page-title { margin: 0; font-size: 22px; }
.backup-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}
</style>
