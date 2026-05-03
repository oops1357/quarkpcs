<template>
  <el-dialog
    :model-value="visible"
    :title="isEdit ? '编辑备份配置' : '新建备份配置'"
    width="600px"
    @update:model-value="$emit('update:visible', $event)"
  >
    <el-form :model="form" label-width="110px">
      <el-form-item label="名称" required>
        <el-input v-model="form.name" placeholder="例如: 文档备份" />
      </el-form-item>
      <el-form-item label="本地路径" required>
        <div style="display: flex; gap: 8px; width: 100%">
          <el-input v-model="form.local_path" placeholder="例如: D:\Documents" />
          <el-button @click="showLocalPicker = true">浏览</el-button>
        </div>
      </el-form-item>
      <el-form-item label="远程目录ID">
        <el-input v-model="form.remote_pdir_fid" placeholder="默认为根目录 '0'" />
      </el-form-item>
      <el-form-item label="监控模式">
        <el-select v-model="form.watch_mode">
          <el-option label="实时监控" value="realtime" />
          <el-option label="定时扫描" value="poll" />
          <el-option label="手动触发" value="manual" />
        </el-select>
      </el-form-item>
      <el-form-item label="扫描间隔(秒)" v-if="form.watch_mode === 'poll'">
        <el-input-number v-model="form.poll_interval_secs" :min="60" :max="86400" />
      </el-form-item>
      <el-form-item label="冲突策略">
        <el-select v-model="form.conflict_strategy">
          <el-option label="覆盖" value="overwrite" />
          <el-option label="跳过" value="skip" />
          <el-option label="自动重命名" value="rename" />
        </el-select>
      </el-form-item>
      <el-form-item label="包含模式">
        <el-input v-model="form.include_patterns" placeholder="例如: *.pdf,*.docx (逗号分隔，留空=全部)" />
      </el-form-item>
      <el-form-item label="排除模式">
        <el-input v-model="form.exclude_patterns" placeholder="例如: *.tmp,node_modules/**" />
      </el-form-item>
    </el-form>
    <template #footer>
      <el-button @click="$emit('cancel')">取消</el-button>
      <el-button type="primary" @click="handleSave">保存</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, reactive, watch } from 'vue'
import type { BackupConfig } from '@/types/backup'

const props = defineProps<{
  visible: boolean
  config?: BackupConfig | null
}>()

const emit = defineEmits<{
  'update:visible': [val: boolean]
  save: [data: any]
  cancel: []
}>()

const isEdit = ref(false)
const showLocalPicker = ref(false)

const form = reactive({
  name: '',
  local_path: '',
  remote_pdir_fid: '0',
  direction: 'upload' as const,
  watch_mode: 'realtime' as string,
  poll_interval_secs: 3600,
  conflict_strategy: 'overwrite' as string,
  include_patterns: '',
  exclude_patterns: '',
})

watch(() => props.visible, (v) => {
  if (v) {
    if (props.config) {
      isEdit.value = true
      Object.assign(form, props.config)
    } else {
      isEdit.value = false
      form.name = ''
      form.local_path = ''
      form.remote_pdir_fid = '0'
      form.watch_mode = 'realtime'
      form.poll_interval_secs = 3600
      form.conflict_strategy = 'overwrite'
      form.include_patterns = ''
      form.exclude_patterns = ''
    }
  }
})

function handleSave() {
  emit('save', { ...form })
  emit('update:visible', false)
}
</script>
