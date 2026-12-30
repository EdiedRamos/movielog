-- Migration 001: Initial offline-first schema for MovieLog
-- Design notes:
--   * TEXT UUID v4 primary keys for conflict-free future cloud synchronization.
--   * ISO-8601 UTC timestamps (e.g., 2026-12-30T06:00:00Z) for deterministic ordering.
--   * Strict foreign key enforcement and domain integrity CHECK constraints.

CREATE TABLE IF NOT EXISTS movies (
    id               TEXT    PRIMARY KEY NOT NULL CHECK (length(id) = 36),
    title            TEXT    NOT NULL CHECK (length(trim(title)) > 0),
    file_path        TEXT    NOT NULL UNIQUE CHECK (length(trim(file_path)) > 0),
    duration_ms      INTEGER NOT NULL DEFAULT 0 CHECK (duration_ms >= 0),
    last_position_ms INTEGER NOT NULL DEFAULT 0 CHECK (last_position_ms >= 0),
    last_played_at   TEXT,
    created_at       TEXT    NOT NULL CHECK (length(created_at) >= 20),
    updated_at       TEXT    NOT NULL CHECK (length(updated_at) >= 20)
);

CREATE INDEX IF NOT EXISTS idx_movies_last_played_at
    ON movies (last_played_at DESC);

CREATE INDEX IF NOT EXISTS idx_movies_updated_at
    ON movies (updated_at DESC);

CREATE TABLE IF NOT EXISTS vocabulary_items (
    id               TEXT    PRIMARY KEY NOT NULL CHECK (length(id) = 36),
    movie_id         TEXT    NOT NULL,
    term             TEXT    NOT NULL CHECK (length(trim(term)) > 0),
    context_sentence TEXT    NOT NULL DEFAULT '',
    explanation      TEXT    NOT NULL DEFAULT '',
    timestamp_ms     INTEGER NOT NULL DEFAULT 0 CHECK (timestamp_ms >= 0),
    mastery_level    INTEGER NOT NULL DEFAULT 0 CHECK (mastery_level BETWEEN 0 AND 5),
    created_at       TEXT    NOT NULL CHECK (length(created_at) >= 20),
    updated_at       TEXT    NOT NULL CHECK (length(updated_at) >= 20),
    CONSTRAINT fk_vocabulary_movie
        FOREIGN KEY (movie_id)
        REFERENCES movies (id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_vocabulary_items_movie_id
    ON vocabulary_items (movie_id);

CREATE INDEX IF NOT EXISTS idx_vocabulary_items_term
    ON vocabulary_items (term);

CREATE INDEX IF NOT EXISTS idx_vocabulary_items_mastery
    ON vocabulary_items (mastery_level, updated_at DESC);

CREATE TABLE IF NOT EXISTS app_settings (
    key        TEXT PRIMARY KEY NOT NULL CHECK (length(trim(key)) > 0),
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL CHECK (length(updated_at) >= 20)
);
