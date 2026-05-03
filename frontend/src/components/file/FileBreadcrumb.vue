<template>
  <el-breadcrumb separator="/">
    <el-breadcrumb-item
      v-for="(item, idx) in path"
      :key="item.fid"
    >
      <a
        v-if="idx < path.length - 1"
        href="#"
        @click.prevent="$emit('navigate', item.fid)"
      >{{ item.name }}</a>
      <span v-else>{{ item.name }}</span>
    </el-breadcrumb-item>
  </el-breadcrumb>
</template>

<script setup lang="ts">
import type { BreadcrumbItem } from '@/types/file'

defineProps<{ path: BreadcrumbItem[] }>()
defineEmits<{ navigate: [fid: string] }>()
</script>
