import { ref, onMounted, onUnmounted } from 'vue'
import { useTransfersStore } from '@/stores/transfers'

export function useWebSocket() {
  const connected = ref(false)
  const reconnecting = ref(false)
  let ws: WebSocket | null = null
  let reconnectTimer: ReturnType<typeof setTimeout> | null = null
  let pingTimer: ReturnType<typeof setInterval> | null = null

  function connect() {
    const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:'
    const url = `${protocol}//${window.location.host}/api/v1/ws`

    ws = new WebSocket(url)

    ws.onopen = () => {
      connected.value = true
      reconnecting.value = false

      // Send ping every 25 seconds
      pingTimer = setInterval(() => {
        ws?.send(JSON.stringify({ type: 'ping' }))
      }, 25000)
    }

    ws.onmessage = (event) => {
      try {
        const msg = JSON.parse(event.data)
        handleMessage(msg)
      } catch { /* ignore parse errors */ }
    }

    ws.onclose = () => {
      connected.value = false
      if (pingTimer) clearInterval(pingTimer)
      scheduleReconnect()
    }

    ws.onerror = () => {
      ws?.close()
    }
  }

  function scheduleReconnect() {
    if (reconnectTimer) return
    reconnecting.value = true
    reconnectTimer = setTimeout(() => {
      reconnectTimer = null
      connect()
    }, 3000)
  }

  function handleMessage(msg: any) {
    const store = useTransfersStore()
    switch (msg.type) {
      case 'transfer_progress':
        store.updateProgress(msg.data || msg)
        break
      case 'transfer_state':
        store.updateTaskState(msg.data?.task_id ?? msg.task_id, msg.data?.status ?? msg.status)
        break
      case 'heartbeat':
        // Keep-alive, nothing to do
        break
    }
  }

  function disconnect() {
    if (reconnectTimer) {
      clearTimeout(reconnectTimer)
      reconnectTimer = null
    }
    if (pingTimer) {
      clearInterval(pingTimer)
      pingTimer = null
    }
    ws?.close()
    ws = null
  }

  onMounted(() => {
    connect()
  })

  onUnmounted(() => {
    disconnect()
  })

  return { connected, reconnecting, connect, disconnect }
}
