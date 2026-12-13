-- Signing in with an email code (api/src/email.ts): at most one code waiting per address, kept
-- only as an HMAC (keyed by the EMAIL_CODE_SECRET secret), good for ten minutes and five tries,
-- deleted when used. The identity itself is an `identities` row with provider 'email' and the
-- lowercased address as its subject.
CREATE TABLE email_codes (
  email TEXT PRIMARY KEY,
  code_hash TEXT NOT NULL,
  tries INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL
);
