import axios from 'axios'

const api = axios.create({
  baseURL: '/api/v1',
  timeout: 30000,
})

api.interceptors.response.use(
  (resp) => {
    if (resp.data?.code !== 0) {
      return Promise.reject(new Error(resp.data?.message || 'Unknown error'))
    }
    return resp.data
  },
  (err) => {
    return Promise.reject(err)
  }
)

export default api
