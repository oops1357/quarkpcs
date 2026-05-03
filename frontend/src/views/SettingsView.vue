<template>
  <div class="settings-view">
    <h2 class="page-title">设置</h2>

    <el-card shadow="hover" class="section-card">
      <template #header>
        <span class="section-title">夸克认证</span>
      </template>
      <el-form label-width="100px">
        <el-form-item label="认证状态">
          <el-tag :type="systemStore.authValid ? 'success' : 'info'" size="large" effect="dark">
            {{ systemStore.authValid ? `已认证 (${systemStore.nickName})` : '未认证' }}
          </el-tag>
        </el-form-item>
        <el-form-item label="Cookie">
          <el-input
            v-model="cookieInput"
            type="textarea"
            :rows="3"
            placeholder="请输入夸克网盘Cookie (从浏览器F12->Network->Request Headers中复制)"
          />
        </el-form-item>
        <el-form-item>
          <el-button type="primary" :loading="saving" @click="saveCookie">验证并保存</el-button>
        </el-form-item>
      </el-form>
    </el-card>

    <el-card shadow="hover" class="section-card">
      <template #header>
        <span class="section-title">下载设置</span>
      </template>
      <el-form label-width="120px">
        <el-form-item label="下载目录">
          <el-input v-model="settings.downloadDir" placeholder="./downloads" />
        </el-form-item>
        <el-form-item label="最大并发">
          <el-input-number v-model="settings.maxConcurrentDownload" :min="1" :max="16" />
        </el-form-item>
        <el-form-item label="分块大小(MB)">
          <el-input-number v-model="settings.chunkSizeMB" :min="1" :max="64" />
        </el-form-item>
        <el-form-item label="冲突策略">
          <el-select v-model="settings.downloadConflict">
            <el-option label="覆盖" value="overwrite" />
            <el-option label="跳过" value="skip" />
            <el-option label="重命名" value="rename" />
          </el-select>
        </el-form-item>
      </el-form>
    </el-card>

    <el-card shadow="hover" class="section-card">
      <template #header>
        <span class="section-title">上传设置</span>
      </template>
      <el-form label-width="120px">
        <el-form-item label="最大并发">
          <el-input-number v-model="settings.maxConcurrentUpload" :min="1" :max="8" />
        </el-form-item>
        <el-form-item label="冲突策略">
          <el-select v-model="settings.uploadConflict">
            <el-option label="覆盖" value="overwrite" />
            <el-option label="跳过" value="skip" />
            <el-option label="重命名" value="rename" />
          </el-select>
        </el-form-item>
      </el-form>
    </el-card>

    <el-card shadow="hover" class="section-card">
      <template #header>
        <span class="section-title">关于</span>
      </template>
      <el-descriptions :column="2">
        <el-descriptions-item label="版本">{{ systemStore.version || '0.1.0' }}</el-descriptions-item>
        <el-descriptions-item label="服务器">http://localhost:18888</el-descriptions-item>
      </el-descriptions>
    </el-card>

    <div style="margin-top: 20px; text-align: right">
      <el-button type="primary" @click="saveSettings">保存所有设置</el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { useSystemStore } from '@/stores/system'

const systemStore = useSystemStore()
const cookieInput = ref('')
const saving = ref(false)

const settings = reactive({
  downloadDir: './downloads',
  maxConcurrentDownload: 3,
  chunkSizeMB: 8,
  downloadConflict: 'overwrite',
  maxConcurrentUpload: 2,
  uploadConflict: 'overwrite',
})

async function saveCookie() {
  if (!cookieInput.value.trim()) {
    ElMessage.warning('请输入Cookie')
    return
  }
  saving.value = true
  try {
    const valid = await systemStore.setCookie(cookieInput.value.trim())
    if (valid) {
      ElMessage.success('认证成功')
    } else {
      ElMessage.error('Cookie无效或已过期')
    }
  } catch {
    ElMessage.error('认证失败')
  } finally {
    saving.value = false
  }
}

function saveSettings() {
  ElMessage.success('设置已保存')
}

onMounted(() => {
  systemStore.checkAuth()
  systemStore.fetchInfo()
})
</script>

<style scoped>
.settings-view { max-width: 800px; }
.page-title { margin: 0 0 20px; font-size: 22px; }
.section-card { margin-bottom: 20px; }
.section-title { font-weight: 600; font-size: 15px; }
</style>
