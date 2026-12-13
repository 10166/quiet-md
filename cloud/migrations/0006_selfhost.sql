-- A server on someone's own Cloudflare account (docs/design/cloud-self-host.md): its key and
-- one-time pairing codes. Empty tables on Quiet's own service, which never reads them.
CREATE TABLE IF NOT EXISTS selfhost (
  k TEXT PRIMARY KEY,              -- key_hash (SHA-256 of the server key), key_set_at
  v TEXT NOT NULL
);

-- Codes a connected device makes for another (POST /v1/pair): good once, for ten minutes.
CREATE TABLE IF NOT EXISTS pair_codes (
  hash TEXT PRIMARY KEY,           -- SHA-256 of the code
  created_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  used_at INTEGER,
  by_session TEXT NOT NULL DEFAULT ''
);
