<template>
  <div class="header">
    <div class="header-left">
      <el-button text @click="$emit('toggleCollapse')">
        <el-icon :size="20"><Fold v-if="!collapsed" /><Expand v-else /></el-icon>
      </el-button>
      <span class="header-title">{{ pageTitle }}</span>
    </div>
    <div class="header-right">
      <el-tag v-if="systemStore.authValid" type="success" size="small" effect="dark">
        {{ systemStore.nickName || '已登录' }}
      </el-tag>
      <el-tag v-else type="info" size="small" effect="dark">
        未登录
      </el-tag>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { useSystemStore } from '@/stores/system'

defineProps<{ collapsed?: boolean }>()
defineEmits<{ toggleCollapse: [] }>()

const route = useRoute()
const systemStore = useSystemStore()
const pageTitle = computed(() => route.meta?.title as string || 'QuarkPCS')
</script>

<style scoped>
.header {
  width: 100%;
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}
.header-title {
  font-size: 16px;
  font-weight: 500;
}
</style>
