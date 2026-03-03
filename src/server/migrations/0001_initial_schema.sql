CREATE TABLE maps (
    id TEXT PRIMARY KEY,                        -- ULID
    category_id TEXT NOT NULL REFERENCES categories(id),
    name VARCHAR(100) NOT NULL,
    organiser VARCHAR(50),
    country VARCHAR(20),
    discipline VARCHAR(40),
    relay_leg VARCHAR(10),
    result_list_url TEXT,
    views INTEGER NOT NULL DEFAULT 0,
    deleted_at INTEGER,                         -- soft delete
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE map_media (
    id TEXT PRIMARY KEY,
    map_id TEXT NOT NULL REFERENCES maps(id),
    map_image TEXT,
    thumbnail_image TEXT,
    blank_map_image TEXT
);

CREATE TABLE map_geometry (
    map_id TEXT PRIMARY KEY REFERENCES maps(id),
    center_latitude REAL,
    center_longitude REAL,
    corners_json TEXT                           -- json_extract() queryable
);

CREATE TABLE map_session (
    map_id TEXT PRIMARY KEY REFERENCES maps(id),
    started_at INTEGER,
    ended_at INTEGER,
    distance REAL,
    straight_line_distance REAL,
    elapsed_time REAL
);

CREATE TABLE comments (
    id TEXT PRIMARY KEY,
    map_id TEXT NOT NULL REFERENCES maps(id),
    name VARCHAR(200) NOT NULL,
    email VARCHAR(200),
    comment TEXT NOT NULL,
    user_ip TEXT NOT NULL,
    is_approved INTEGER NOT NULL DEFAULT 0,
    is_spam INTEGER NOT NULL DEFAULT 0,
    deleted_at INTEGER,
    created_at INTEGER NOT NULL
);

CREATE TABLE categories (
    id TEXT PRIMARY KEY,
    name VARCHAR(40) NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE admin (
    id TEXT PRIMARY KEY,
    password_hash TEXT NOT NULL,
    generated_at INTEGER NOT NULL
);
