# QuarkPCS

夸克网盘客户端 — Web UI 文件管理 + 自动备份。架构复刻 BaiduPCS-Rust。

## 下载使用（推荐）

推送代码到 GitHub 后，Actions 自动构建 Release：  
`https://github.com/<你的用户名>/quarkpcs/releases`

下载 `QuarkPCS-windows-x64.zip`，解压后双击 `QuarkPCS.exe` 即可启动。  
浏览器打开 `http://localhost:18888`。

> 首次运行会自动生成配置文件。夸克 Cookie 通过 Web UI「设置」页面填入。

## 手动构建

需要：Node.js 20+ 和 Rust 1.85+

```
双击 build.bat
```

构建产物在 `dist/QuarkPCS.exe`。

## 获取夸克 Cookie

1. 浏览器登录 [pan.quark.cn](https://pan.quark.cn/)
2. F12 打开开发者工具 → Network 标签
3. 刷新页面，点任意请求 → Request Headers 中找到 `Cookie:` 那一行
4. 复制完整 Cookie 值粘贴到 QuarkPCS 设置页

## 功能

- 文件浏览/搜索/创建文件夹/重命名/移动/删除
- 多线程分块下载/上传，断点续传
- 实时传输进度 (WebSocket 推送)
- 本地文件夹自动备份到夸克网盘
- 备份任务管理 (实时监控 / 定时轮询 / 手动触发)
- 冲突策略: 覆盖 / 跳过 / 重命名

## 配置

```toml
[server]
host = "0.0.0.0"
port = 18888

[download]
dir = "./downloads"
max_concurrent = 3

[upload]
max_concurrent = 2
```

## 技术栈

后端: Rust + Axum 0.7 + Tokio + reqwest + rusqlite + notify  
前端: Vue 3 + TypeScript + Vite + Element Plus + Pinia

## License

MIT
