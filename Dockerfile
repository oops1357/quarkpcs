# Stage 1: Build frontend
FROM node:20-alpine AS frontend-builder
WORKDIR /app/frontend
COPY frontend/package.json frontend/package-lock.json* ./
RUN npm ci --frozen-lockfile 2>/dev/null || npm install
COPY frontend/ ./
RUN npm run build

# Stage 2: Build backend
FROM rust:1.85-alpine AS backend-builder
RUN apk add --no-cache musl-dev openssl-dev
WORKDIR /app/backend
COPY backend/Cargo.toml backend/Cargo.lock* backend/build.rs ./
COPY backend/src/ ./src/
COPY backend/migrations/ ./migrations/
COPY --from=frontend-builder /app/frontend/dist /app/frontend/dist
RUN cargo build --release

# Stage 3: Runtime
FROM alpine:3.21
RUN apk add --no-cache ca-certificates tzdata
ENV TZ=Asia/Shanghai

WORKDIR /app
COPY --from=backend-builder /app/backend/target/release/quarkpcs /app/quarkpcs
COPY backend/config/app.toml.example /app/config/app.toml

RUN mkdir -p /app/data /app/downloads

VOLUME ["/app/data", "/app/downloads", "/app/config"]

EXPOSE 18888

ENTRYPOINT ["/app/quarkpcs"]
CMD ["--config", "/app/config/app.toml"]
