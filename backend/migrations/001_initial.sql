-- Auth state (singleton row)
CREATE TABLE auth_state (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    cookie      TEXT NOT NULL,
    is_valid    INTEGER NOT NULL DEFAULT 0,
    checked_at  TEXT,
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- App settings (key-value pairs)
CREATE TABLE settings (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL,
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Backup configurations
CREATE TABLE backup_configs (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    name                TEXT NOT NULL,
    local_path          TEXT NOT NULL,
    remote_pdir_fid     TEXT NOT NULL DEFAULT '0',
    direction           TEXT NOT NULL CHECK (direction IN ('upload', 'download')),
    enabled             INTEGER NOT NULL DEFAULT 1,
    watch_mode          TEXT NOT NULL DEFAULT 'realtime'
                        CHECK (watch_mode IN ('realtime', 'poll', 'manual')),
    poll_interval_secs  INTEGER NOT NULL DEFAULT 3600,
    conflict_strategy   TEXT NOT NULL DEFAULT 'overwrite'
                        CHECK (conflict_strategy IN ('overwrite', 'skip', 'rename')),
    include_patterns    TEXT,
    exclude_patterns    TEXT,
    max_file_size_bytes INTEGER,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at          TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Backup run history
CREATE TABLE backup_history (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    config_id           INTEGER NOT NULL REFERENCES backup_configs(id) ON DELETE CASCADE,
    status              TEXT NOT NULL CHECK (status IN ('running','success','failed','cancelled')),
    trigger             TEXT NOT NULL DEFAULT 'manual'
                        CHECK (trigger IN ('manual', 'watch', 'poll', 'scheduled')),
    files_scanned       INTEGER NOT NULL DEFAULT 0,
    files_uploaded      INTEGER NOT NULL DEFAULT 0,
    files_skipped       INTEGER NOT NULL DEFAULT 0,
    files_failed        INTEGER NOT NULL DEFAULT 0,
    total_bytes         INTEGER NOT NULL DEFAULT 0,
    transferred_bytes   INTEGER NOT NULL DEFAULT 0,
    error_message       TEXT,
    started_at          TEXT NOT NULL DEFAULT (datetime('now')),
    finished_at         TEXT
);

CREATE INDEX idx_backup_history_config ON backup_history(config_id, started_at DESC);

-- Per-file backup records (tracks remote state for diff comparison)
CREATE TABLE backup_files (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    config_id       INTEGER NOT NULL REFERENCES backup_configs(id) ON DELETE CASCADE,
    history_id      INTEGER REFERENCES backup_history(id) ON DELETE SET NULL,
    local_path      TEXT NOT NULL,
    relative_path   TEXT NOT NULL,
    remote_fid      TEXT,
    remote_name     TEXT,
    file_size       INTEGER NOT NULL DEFAULT 0,
    file_md5        TEXT,
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','uploading','completed','skipped','failed')),
    error_message   TEXT,
    uploaded_at     TEXT,
    created_at      TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX idx_backup_files_config ON backup_files(config_id, relative_path);
CREATE INDEX idx_backup_files_history ON backup_files(history_id);

-- Transfer tasks (active and historical downloads/uploads)
CREATE TABLE transfer_tasks (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    task_type           TEXT NOT NULL CHECK (task_type IN ('download', 'upload')),
    status              TEXT NOT NULL DEFAULT 'pending'
                        CHECK (status IN ('pending','running','paused','completed','failed','cancelled')),
    local_path          TEXT NOT NULL,
    remote_fid          TEXT NOT NULL,
    remote_name         TEXT NOT NULL,
    remote_pdir_fid     TEXT,
    file_size           INTEGER NOT NULL DEFAULT 0,
    transferred_bytes   INTEGER NOT NULL DEFAULT 0,
    chunk_count         INTEGER,
    completed_chunks    TEXT,
    resume_data         TEXT,
    speed_bytes_per_sec INTEGER NOT NULL DEFAULT 0,
    error_message       TEXT,
    created_at          TEXT NOT NULL DEFAULT (datetime('now')),
    started_at          TEXT,
    finished_at         TEXT
);

CREATE INDEX idx_transfer_status ON transfer_tasks(status);

-- Quark file metadata cache
CREATE TABLE file_cache (
    fid             TEXT PRIMARY KEY,
    parent_fid      TEXT NOT NULL,
    name            TEXT NOT NULL,
    is_dir          INTEGER NOT NULL DEFAULT 0,
    size            INTEGER NOT NULL DEFAULT 0,
    md5             TEXT,
    content_type    TEXT,
    created_at_remote TEXT,
    updated_at_remote TEXT,
    cached_at       TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX idx_file_cache_parent ON file_cache(parent_fid);

-- Schema version tracking
CREATE TABLE _migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO _migrations (version) VALUES (1);
