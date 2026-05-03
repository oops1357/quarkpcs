<template>
  <el-dialog
    :model-value="visible"
    title="重命名"
    width="420px"
    @update:model-value="$emit('update:visible', $event)"
  >
    <el-form @submit.prevent="handleConfirm">
      <el-form-item label="新名称">
        <el-input v-model="newName" placeholder="请输入新名称" ref="inputRef" />
      </el-form-item>
    </el-form>
    <template #footer>
      <el-button @click="$emit('cancel')">取消</el-button>
      <el-button type="primary" @click="handleConfirm">确定</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, watch, nextTick } from 'vue'

const props = defineProps<{
  visible: boolean
  currentName?: string
}>()

const emit = defineEmits<{
  'update:visible': [val: boolean]
  confirm: [newName: string]
  cancel: []
}>()

const newName = ref('')
const inputRef = ref()

watch(() => props.visible, async (v) => {
  if (v) {
    newName.value = props.currentName || ''
    await nextTick()
    inputRef.value?.focus()
  }
})

function handleConfirm() {
  if (newName.value.trim()) {
    emit('confirm', newName.value.trim())
    emit('update:visible', false)
  }
}
</script>
