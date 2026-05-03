import { defineStore } from 'pinia'
import { ref } from 'vue'
import * as systemApi from '@/api/system'

export const useSystemStore = defineStore('system', () => {
  const authValid = ref(false)
  const nickName = ref<string>()
  const totalSize = ref<number>()
  const usedSize = ref<number>()
  const version = ref('')
  const checkLoading = ref(false)

  async function checkAuth() {
    checkLoading.value = true
    try {
      const resp = await systemApi.getAuthStatus()
      authValid.value = resp.data.valid
      nickName.value = resp.data.nick_name
    } catch {
      authValid.value = false
    } finally {
      checkLoading.value = false
    }
  }

  async function setCookie(cookie: string) {
    try {
      const resp = await systemApi.setAuth(cookie)
      authValid.value = resp.data.valid
      nickName.value = resp.data.nick_name
      return resp.data.valid
    } catch {
      return false
    }
  }

  async function fetchInfo() {
    try {
      const resp = await systemApi.getSystemInfo()
      version.value = resp.data.version
    } catch { /* ignore */ }
  }

  return {
    authValid, nickName, totalSize, usedSize, version, checkLoading,
    checkAuth, setCookie, fetchInfo,
  }
})
