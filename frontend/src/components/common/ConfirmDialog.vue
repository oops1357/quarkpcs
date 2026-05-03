<template>
  <el-dialog
    :model-value="visible"
    :title="title"
    :width="width"
    @update:model-value="$emit('update:visible', $event)"
    @close="$emit('cancel')"
  >
    <p>{{ message }}</p>
    <template #footer>
      <el-button @click="$emit('cancel')">取消</el-button>
      <el-button type="primary" :loading="loading" @click="$emit('confirm')">确认</el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
defineProps<{
  visible: boolean
  title?: string
  message?: string
  width?: string
  loading?: boolean
}>()

defineEmits<{
  confirm: []
  cancel: []
  'update:visible': [val: boolean]
}>()
</script>
