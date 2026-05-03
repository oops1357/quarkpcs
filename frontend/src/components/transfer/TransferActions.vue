<template>
  <div class="transfer-actions">
    <el-button
      v-if="status === 'running'"
      size="small"
      @click="$emit('pause')"
    >暂停</el-button>
    <el-button
      v-if="status === 'paused'"
      size="small"
      type="primary"
      @click="$emit('resume')"
    >继续</el-button>
    <el-button
      v-if="status === 'running' || status === 'paused'"
      size="small"
      type="danger"
      @click="$emit('cancel')"
    >取消</el-button>
    <el-button
      v-if="status === 'failed'"
      size="small"
      type="warning"
      @click="$emit('retry')"
    >重试</el-button>
  </div>
</template>

<script setup lang="ts">
defineProps<{ status: string }>()
defineEmits<{ pause: []; resume: []; cancel: []; retry: [] }>()
</script>
