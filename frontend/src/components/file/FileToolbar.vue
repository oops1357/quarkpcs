<template>
  <div class="file-toolbar">
    <div class="toolbar-left">
      <el-button type="primary" size="small" @click="$emit('upload')">
        <el-icon><Upload /></el-icon> 上传
      </el-button>
      <el-button size="small" @click="$emit('mkdir')">
        <el-icon><FolderAdd /></el-icon> 新建文件夹
      </el-button>
      <el-button
        size="small"
        type="danger"
        :disabled="selectedCount === 0"
        @click="$emit('deleteSelected')"
      >
        <el-icon><Delete /></el-icon> 删除 ({{ selectedCount }})
      </el-button>
      <el-button
        size="small"
        :disabled="selectedCount === 0"
        @click="$emit('downloadSelected')"
      >
        <el-icon><Download /></el-icon> 下载选中
      </el-button>
    </div>
    <div class="toolbar-right">
      <el-input
        v-model="searchText"
        placeholder="搜索文件..."
        size="small"
        clearable
        style="width: 240px"
        @keyup.enter="$emit('search', searchText)"
        @clear="$emit('search', '')"
      >
        <template #suffix>
          <el-icon class="search-icon" @click="$emit('search', searchText)"><Search /></el-icon>
        </template>
      </el-input>
      <el-button size="small" @click="$emit('refresh')">
        <el-icon><Refresh /></el-icon>
      </el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'

defineProps<{ selectedCount: number }>()
defineEmits<{
  upload: []
  mkdir: []
  deleteSelected: []
  downloadSelected: []
  search: [query: string]
  refresh: []
}>()

const searchText = ref('')
</script>

<style scoped>
.file-toolbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
  gap: 12px;
}
.toolbar-left, .toolbar-right {
  display: flex;
  gap: 8px;
  align-items: center;
}
.search-icon {
  cursor: pointer;
}
</style>
