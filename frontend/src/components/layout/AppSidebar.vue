<template>
  <div class="sidebar">
    <div class="sidebar-logo" @click="$router.push('/')">
      <span v-if="!collapsed" class="logo-text">QuarkPCS</span>
      <span v-else class="logo-icon">Q</span>
    </div>
    <el-menu
      :default-active="activeMenu"
      :collapse="collapsed"
      background-color="#1e1e2f"
      text-color="#a6a6c8"
      active-text-color="#409eff"
      router
      class="sidebar-menu"
    >
      <el-menu-item index="/">
        <el-icon><HomeFilled /></el-icon>
        <span>首页</span>
      </el-menu-item>
      <el-menu-item index="/files">
        <el-icon><Folder /></el-icon>
        <span>文件管理</span>
      </el-menu-item>
      <el-menu-item index="/transfers">
        <el-icon><Upload /></el-icon>
        <span>传输任务</span>
      </el-menu-item>
      <el-menu-item index="/backup">
        <el-icon><Clock /></el-icon>
        <span>自动备份</span>
      </el-menu-item>
      <el-menu-item index="/settings">
        <el-icon><Setting /></el-icon>
        <span>设置</span>
      </el-menu-item>
    </el-menu>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'

const props = defineProps<{ collapsed: boolean }>()
const route = useRoute()
const activeMenu = computed(() => route.path)
</script>

<style scoped>
.sidebar-logo {
  height: 56px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  color: #fff;
  font-size: 20px;
  font-weight: bold;
  border-bottom: 1px solid rgba(255,255,255,0.08);
}
.logo-icon {
  color: #409eff;
  font-size: 24px;
}
.sidebar-menu {
  border-right: none;
}
</style>
