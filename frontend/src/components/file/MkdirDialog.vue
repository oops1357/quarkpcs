<template>
  <el-dialog
    :model-value="visible"
    title="新建文件夹"
    width="420px"
    @update:model-value="$emit('update:visible', $event)"
  >
    <el-form @submit.prevent="handleConfirm">
      <el-form-item label="文件夹名">
        <el-input v-model="name" placeholder="请输入文件夹名" ref="inputRef" />
      </el-form-item>
    </el-form>
    <template #footer>
      <el-button @click="$emit('cancel')">取消</el-button>
      <el-button type="primary" @click="handleConfirm">创建</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, nextTick, watch } from 'vue'

const props = defineProps<{ visible: boolean }>()
const emit = defineEmits<{
  'update:visible': [val: boolean]
  confirm: [name: string]
  cancel: []
}>()

const name = ref('')
const inputRef = ref()

watch(() => props.visible, async (v) => {
  if (v) {
    name.value = ''
    await nextTick()
    inputRef.value?.focus()
  }
})

function handleConfirm() {
  if (name.value.trim()) {
    emit('confirm', name.value.trim())
    emit('update:visible', false)
  }
}
</script>
