// Files without R2 (docs/design/cloud-self-host.md §3.3): a server deployed on
// someone's own Cloudflare account keeps blobs in one Durable Object's SQLite,
// because turning R2 on asks for a payment method and Durable Objects' storage
// is on the free plan. `doBucket` answers the part of R2Bucket the service uses
// (get with a range, put, delete, list by prefix, multipart uploads for
// exports), so the routes and the jobs (jobs.ts) don't know the difference.
//
// A value is kept in pieces of PIECE bytes (SQLite values stop at 2 MB);
// multipart parts are pieces of their own until completed. One object holds
// everything: a server has one person, and every blob call goes through it.

import { DurableObject } from "cloudflare:workers";
import type { Env } from "./env";

/** Bytes per row: under SQLite's 2 MB value limit in Durable Objects. */
export const PIECE = 1024 * 1024;
/** Bytes per call into the object: well under an RPC message's 32 MiB. */
const CALL = 8 * 1024 * 1024;

export class Blobs extends DurableObject<Env> {
  sql: SqlStorage;

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.sql.exec(`
      CREATE TABLE IF NOT EXISTS blobs (key TEXT PRIMARY KEY, size INTEGER NOT NULL, uploaded INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS pieces (key TEXT NOT NULL, n INTEGER NOT NULL, bytes BLOB NOT NULL, PRIMARY KEY (key, n));
      CREATE TABLE IF NOT EXISTS uploads (id TEXT PRIMARY KEY, key TEXT NOT NULL, created INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS parts (id TEXT NOT NULL, part INTEGER NOT NULL, n INTEGER NOT NULL, bytes BLOB NOT NULL, PRIMARY KEY (id, part, n));`);
  }

  /** Starts (`at` 0) or continues writing `key`; `done` makes it visible with its size. */
  write(key: string, at: number, bytes: ArrayBuffer, done: boolean) {
    this.ctx.storage.transactionSync(() => {
      if (at === 0) { this.sql.exec("DELETE FROM pieces WHERE key = ?", key); this.sql.exec("DELETE FROM blobs WHERE key = ?", key); }
      const b = new Uint8Array(bytes);
      for (let i = 0; i < b.length; i += PIECE) this.sql.exec("INSERT OR REPLACE INTO pieces (key, n, bytes) VALUES (?, ?, ?)", key, (at + i) / PIECE, b.subarray(i, i + PIECE));
      if (done) this.sql.exec("INSERT OR REPLACE INTO blobs (key, size, uploaded) VALUES (?, ?, ?)", key, at + b.length, Date.now());
    });
  }

  size(key: string): number | null { return (this.sql.exec("SELECT size FROM blobs WHERE key = ?", key).toArray()[0]?.size as number | undefined) ?? null; }

  /** `len` bytes of `key` from `off` (clamped to its end); null when there is no such blob. */
  read(key: string, off: number, len: number): ArrayBuffer | null {
    const size = this.size(key);
    if (size === null) return null;
    const end = Math.min(size, off + Math.max(0, len));
    if (end <= off) return new ArrayBuffer(0);
    const out = new Uint8Array(end - off);
    const rows = this.sql.exec("SELECT n, bytes FROM pieces WHERE key = ? AND n >= ? AND n <= ? ORDER BY n", key, Math.floor(off / PIECE), Math.floor((end - 1) / PIECE)).toArray();
    for (const r of rows) {
      const p = new Uint8Array(r.bytes as ArrayBuffer), start = (r.n as number) * PIECE;
      const from = Math.max(off, start), to = Math.min(end, start + p.length);
      if (to > from) out.set(p.subarray(from - start, to - start), from - off);
    }
    return out.buffer;
  }

  remove(keys: string[]) {
    this.ctx.storage.transactionSync(() => { for (const k of keys) { this.sql.exec("DELETE FROM pieces WHERE key = ?", k); this.sql.exec("DELETE FROM blobs WHERE key = ?", k); } });
  }

  /** Keys after `after` under `prefix`, in order, `limit` of them. */
  list(prefix: string, after: string, limit: number): { key: string; size: number; uploaded: number }[] {
    return this.sql.exec("SELECT key, size, uploaded FROM blobs WHERE key > ? AND substr(key, 1, ?) = ? ORDER BY key LIMIT ?", after, prefix.length, prefix, limit)
      .toArray().map((r) => ({ key: r.key as string, size: r.size as number, uploaded: r.uploaded as number }));
  }

  // ---- multipart (exports) ----

  startUpload(key: string): string {
    const id = crypto.randomUUID();
    this.sql.exec("INSERT INTO uploads (id, key, created) VALUES (?, ?, ?)", id, key, Date.now());
    return id;
  }

  /** Part `part` of upload `id`, from `at` of it (a part may come in several calls). */
  writePart(id: string, part: number, at: number, bytes: ArrayBuffer) {
    if (!this.sql.exec("SELECT 1 FROM uploads WHERE id = ?", id).toArray().length) throw new Error("no such upload");
    this.ctx.storage.transactionSync(() => {
      if (at === 0) this.sql.exec("DELETE FROM parts WHERE id = ? AND part = ?", id, part);
      const b = new Uint8Array(bytes);
      for (let i = 0; i < b.length; i += PIECE) this.sql.exec("INSERT OR REPLACE INTO parts (id, part, n, bytes) VALUES (?, ?, ?, ?)", id, part, (at + i) / PIECE, b.subarray(i, i + PIECE));
    });
  }

  /** The parts, in the order given, become the blob; pieces are re-cut to PIECE on the way. */
  complete(id: string, parts: number[]) {
    const up = this.sql.exec("SELECT key FROM uploads WHERE id = ?", id).toArray()[0];
    if (!up) throw new Error("no such upload");
    const key = up.key as string;
    this.ctx.storage.transactionSync(() => {
      this.sql.exec("DELETE FROM pieces WHERE key = ?", key);
      let pos = 0, carry = new Uint8Array(0);
      const flush = (last: boolean) => {
        while (carry.length >= PIECE || (last && carry.length)) {
          const take = carry.subarray(0, PIECE);
          this.sql.exec("INSERT INTO pieces (key, n, bytes) VALUES (?, ?, ?)", key, pos / PIECE, take);
          pos += take.length; carry = carry.slice(take.length);
        }
      };
      for (const p of parts) {
        for (const r of this.sql.exec("SELECT bytes FROM parts WHERE id = ? AND part = ? ORDER BY n", id, p).toArray()) {
          const b = new Uint8Array(r.bytes as ArrayBuffer), c = new Uint8Array(carry.length + b.length);
          c.set(carry); c.set(b, carry.length); carry = c;
          flush(false);
        }
      }
      flush(true);
      this.sql.exec("INSERT OR REPLACE INTO blobs (key, size, uploaded) VALUES (?, ?, ?)", key, pos, Date.now());
      this.sql.exec("DELETE FROM parts WHERE id = ?", id);
      this.sql.exec("DELETE FROM uploads WHERE id = ?", id);
    });
  }

  abort(id: string) { this.sql.exec("DELETE FROM parts WHERE id = ?", id); this.sql.exec("DELETE FROM uploads WHERE id = ?", id); }

  /** Bytes kept, for the server's status. */
  stored(): number { return this.sql.exec("SELECT COALESCE(SUM(size), 0) AS n FROM blobs").one().n as number; }
}

type Stub = DurableObjectStub<Blobs>;

function bytesOf(v: unknown): Promise<Uint8Array> | Uint8Array {
  if (v instanceof Uint8Array) return v;
  if (v instanceof ArrayBuffer) return new Uint8Array(v);
  if (ArrayBuffer.isView(v)) return new Uint8Array(v.buffer, v.byteOffset, v.byteLength);
  if (typeof v === "string") return new TextEncoder().encode(v);
  if (v instanceof ReadableStream) return new Response(v).arrayBuffer().then((b) => new Uint8Array(b));
  if (v instanceof Blob) return v.arrayBuffer().then((b) => new Uint8Array(b));
  throw new Error("unsupported value");
}

/** An R2-like object read from the store: `body`, `size`, `arrayBuffer()`. */
function stored(key: string, size: number, b: ArrayBuffer) {
  return {
    key, size, etag: "", httpEtag: "", uploaded: new Date(),
    get body() { return new Response(b).body!; },
    arrayBuffer: async () => b,
    text: async () => new TextDecoder().decode(b),
  };
}

/** One upload's slices: each part given in calls of at most CALL bytes. */
async function sendPart(s: Stub, id: string, part: number, b: Uint8Array) {
  if (!b.length) { await s.writePart(id, part, 0, new ArrayBuffer(0)); return; }
  for (let at = 0; at < b.length; at += CALL) await s.writePart(id, part, at, b.slice(at, at + CALL).buffer);
}

function upload(at: () => Stub, key: string, uploadId: string) {
  return {
    key, uploadId,
    async uploadPart(partNumber: number, value: unknown) {
      await sendPart(at(), uploadId, partNumber, await bytesOf(value));
      return { partNumber, etag: String(partNumber) };
    },
    async complete(parts: { partNumber: number }[]) { await at().complete(uploadId, parts.map((p) => p.partNumber)); return null as any; },
    async abort() { await at().abort(uploadId); },
  };
}

const made = new WeakSet<object>();
/** Whether `b` is the Blobs object standing in for R2. */
export const isDoBucket = (b: unknown) => typeof b === "object" && b !== null && made.has(b);

/** The store `env.BLOBS` names as an R2Bucket (only the methods the service calls). */
export function doBucket(ns: DurableObjectNamespace<Blobs>, hint?: string): R2Bucket {
  // A stub belongs to the request that made it: a new one for each call (cheap), since this
  // bucket is kept on the env across requests.
  const id = ns.idFromName("blobs"), opts = hint ? { locationHint: hint as DurableObjectLocationHint } : undefined;
  const at = (): Stub => ns.get(id, opts);
  const bucket = {
    async put(key: string, value: unknown) {
      const s = at();
      const b = await bytesOf(value);
      if (b.length <= CALL) await s.write(key, 0, b.slice().buffer, true);
      else for (let at = 0; at < b.length; at += CALL) await s.write(key, at, b.slice(at, at + CALL).buffer, at + CALL >= b.length);
      return { key, size: b.length } as any;
    },
    async get(key: string, opts?: { range?: { offset?: number; length?: number } }) {
      const s = at();
      const size = await s.size(key);
      if (size === null) return null;
      const off = opts?.range?.offset ?? 0, len = opts?.range?.length ?? size - off;
      const parts: Uint8Array[] = [];
      for (let at = off; at < Math.min(size, off + len); at += CALL) {
        const b = await s.read(key, at, Math.min(CALL, off + len - at));
        if (b === null) return null;
        parts.push(new Uint8Array(b));
      }
      const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
      let p = 0;
      for (const x of parts) { all.set(x, p); p += x.length; }
      return stored(key, size, all.buffer);
    },
    async head(key: string) { const size = await at().size(key); return size === null ? null : { key, size }; },
    async delete(keys: string | string[]) { const k = Array.isArray(keys) ? keys : [keys]; const s = at(); for (let i = 0; i < k.length; i += 500) await s.remove(k.slice(i, i + 500)); },
    async list(o?: { prefix?: string; limit?: number; cursor?: string }) {
      const limit = Math.min(1000, o?.limit ?? 1000);
      const rows = await at().list(o?.prefix ?? "", o?.cursor ?? "", limit + 1);
      const objects = rows.slice(0, limit).map((r) => ({ key: r.key, size: r.size, uploaded: new Date(r.uploaded) }));
      const truncated = rows.length > limit;
      return { objects, truncated, cursor: truncated ? objects[objects.length - 1].key : undefined, delimitedPrefixes: [] };
    },
    async createMultipartUpload(key: string) { const s = at(); return upload(at, key, await s.startUpload(key)); },
    resumeMultipartUpload(key: string, uploadId: string) { return upload(at, key, uploadId); },
  };
  made.add(bucket);
  return bucket as unknown as R2Bucket;
}

const hintedNs = new WeakSet<object>();

/** `ns` with every object it makes put in `hint`'s region (objects already made stay where they are). */
function hinted(ns: any, hint: DurableObjectLocationHint): any {
  if (hintedNs.has(ns)) return ns;
  const p = new Proxy(ns, {
    get(t, k) {
      if (k === "get") return (id: DurableObjectId, o?: { locationHint?: string }) => t.get(id, { locationHint: hint, ...o });
      const v = Reflect.get(t, k);
      return typeof v === "function" ? v.bind(t) : v;
    },
  });
  hintedNs.add(p);
  return p;
}

/**
 * `env.OBJECTS`: R2 when bound, else the Blobs object (a self-hosted server on the free plan). With
 * `LOCATION_HINT` (a self-hosted server; never Quiet's own) every object goes in that region, next to
 * its D1, whoever reaches it first. Set once per env.
 */
export function withObjects(env: Env): Env {
  const hint = (env.LOCATION_HINT || undefined) as DurableObjectLocationHint | undefined;
  if (hint) {
    const e = env as any;
    for (const k of ["ACCOUNT", "LIBRARY", "LIMITER"]) if (e[k]) e[k] = hinted(e[k], hint);
  }
  if (!env.OBJECTS && env.BLOBS) (env as { OBJECTS: R2Bucket }).OBJECTS = doBucket(env.BLOBS, hint);
  return env;
}
