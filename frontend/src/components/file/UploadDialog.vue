<template>
  <el-dialog
    :model-value="visible"
    title="上传文件"
    width="650px"
    @update:model-value="$emit('update:visible', $event)"
  >
    <div class="upload-form">
      <el-form label-width="80px">
        <el-form-item label="目标目录">
          <span>{{ targetDirName || '根目录' }}</span>
        </el-form-item>
        <el-form-item label="选择文件">
          <el-upload
            ref="uploadRef"
            multiple
            :auto-upload="false"
            :file-list="fileList"
            :on-change="() => {}"
            drag
            action="#"
          >
            <el-icon :size="40"><UploadFilled /></el-icon>
            <div>拖拽文件到此处或点击选择</div>
          </el-upload>
        </el-form-item>
        <el-form-item label="冲突策略">
          <el-select v-model="conflict" style="width: 160px">
            <el-option label="覆盖" value="overwrite" />
            <el-option label="跳过" value="skip" />
            <el-option label="自动重命名" value="rename" />
          </el-select>
        </el-form-item>
      </el-form>
    </div>
    <template #footer>
      <el-button @click="$emit('cancel')">取消</el-button>
      <el-button type="primary" :loading="uploading" @click="handleUpload">
        开始上传
      </el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage } from 'element-plus'
import * as uploadApi from '@/api/upload'

const props = defineProps<{
  visible: boolean
  targetDirFid?: string
  targetDirName?: string
}>()

const emit = defineEmits<{
  'update:visible': [val: boolean]
  cancel: []
  uploaded: []
}>()

const conflict = ref('overwrite')
const fileList = ref<any[]>([])
const uploading = ref(false)
const uploadRef = ref()

async function handleUpload() {
  if (!uploadRef.value) return
  const files = uploadRef.value.uploadFiles || []
  if (files.length === 0) {
    ElMessage.warning('请选择文件')
    return
  }

  const paths: string[] = files.map((f: any) => f.raw?.path || f.name)
  uploading.value = true

  try {
    const resp = await uploadApi.startUpload(paths, props.targetDirFid || '0', conflict.value)
    const results = resp.data?.results || []
    const succeeded = results.filter((r: any) => r.status === 'completed').length
    const failed = results.filter((r: any) => r.status === 'failed').length
    if (failed === 0) {
      ElMessage.success(`成功上传 ${succeeded} 个文件`)
    } else {
      ElMessage.warning(`上传完成: ${succeeded} 成功, ${failed} 失败`)
    }
    emit('uploaded')
    emit('update:visible', false)
  } catch (e: any) {
    ElMessage.error(`上传失败: ${e.message}`)
  } finally {
    uploading.value = false
  }
}
</script>
