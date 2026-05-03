#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$SCRIPT_DIR"

echo
echo "╔══════════════════════════════════════════════════╗"
echo "║        QuarkPCS 一键构建脚本                     ║"
echo "╚══════════════════════════════════════════════════╝"
echo

# =======================================
# Step 1: Build Frontend
# =======================================
echo "[1/3] 构建前端 (Vue 3 + Vite)..."
cd frontend

if ! command -v node &> /dev/null; then
    echo "[错误] 未找到 Node.js，请先安装: https://nodejs.org/"
    exit 1
fi

if [ ! -d "node_modules" ]; then
    echo "── 安装 npm 依赖..."
    npm install
fi

echo "── 编译前端..."
npm run build
echo "── 前端构建完成"

cd ..

# =======================================
# Step 2: Build Backend
# =======================================
echo
echo "[2/3] 构建后端 (Rust + Axum)..."

cd backend

if ! command -v cargo &> /dev/null; then
    echo "[错误] 未找到 Rust/Cargo，请先安装: https://rustup.rs/"
    exit 1
fi

if [ ! -f "../frontend/dist/index.html" ]; then
    echo "[错误] 前端构建产物未找到: frontend/dist/"
    exit 1
fi

echo "── 编译后端 (release)..."
cargo build --release

cd ..

# =======================================
# Step 3: Copy output
# =======================================
echo
echo "[3/3] 整理输出文件..."

OUTDIR="dist"
mkdir -p "$OUTDIR" "$OUTDIR/config"

# Copy binary
if [ -f "backend/target/release/quarkpcs.exe" ]; then
    cp "backend/target/release/quarkpcs.exe" "$OUTDIR/QuarkPCS.exe"
else
    cp "backend/target/release/quarkpcs" "$OUTDIR/QuarkPCS"
    chmod +x "$OUTDIR/QuarkPCS"
fi

cp "backend/config/app.toml.example" "$OUTDIR/config/app.toml.example"

# Launch script
cat > "$OUTDIR/start.sh" << 'LAUNCHER'
#!/bin/bash
cd "$(dirname "$0")"
echo "QuarkPCS starting..."
./QuarkPCS &
sleep 1
echo "Web UI: http://localhost:18888"
read -p "Press Enter to stop..." _
kill %1 2>/dev/null
LAUNCHER
chmod +x "$OUTDIR/start.sh"

# =======================================
# Done
# =======================================
echo
echo "╔══════════════════════════════════════════════════╗"
echo "║  构建成功!                                      ║"
echo "║                                                  ║"
echo "║  输出目录: $OUTDIR/                              ║"
echo "║  启动方法: ./$OUTDIR/QuarkPCS                    ║"
echo "║  或者运行: ./$OUTDIR/start.sh                    ║"
echo "║  Web UI:  http://localhost:18888                ║"
echo "╚══════════════════════════════════════════════════╝"
