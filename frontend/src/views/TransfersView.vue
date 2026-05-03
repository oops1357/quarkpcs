<template>
  <div class="transfers-view">
    <h2 class="page-title">传输任务</h2>
    <TransferPanel />
  </div>
</template>

<script setup lang="ts">
import TransferPanel from '@/components/transfer/TransferPanel.vue'
</script>

<style scoped>
.transfers-view { max-width: 900px; }
.page-title { margin: 0 0 20px; font-size: 22px; }
</style>
