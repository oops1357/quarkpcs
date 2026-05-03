<template>
  <el-container class="app-layout">
    <el-aside :width="collapsed ? '64px' : '220px'" class="app-aside">
      <AppSidebar :collapsed="collapsed" />
    </el-aside>
    <el-container>
      <el-header class="app-header" height="56px">
        <AppHeader @toggle-collapse="collapsed = !collapsed" />
      </el-header>
      <el-main class="app-main">
        <router-view />
      </el-main>
    </el-container>
  </el-container>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import AppSidebar from './AppSidebar.vue'
import AppHeader from './AppHeader.vue'

const collapsed = ref(false)
</script>

<style scoped>
.app-layout {
  height: 100vh;
}
.app-aside {
  background: #1e1e2f;
  transition: width 0.3s;
  overflow: hidden;
}
.app-header {
  background: #fff;
  border-bottom: 1px solid #e4e7ed;
  display: flex;
  align-items: center;
  padding: 0 20px;
}
.app-main {
  background: #f5f7fa;
  min-height: calc(100vh - 56px);
  padding: 20px;
}
</style>
