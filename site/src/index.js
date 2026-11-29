// quiet.md: the static pages under public/, plus /api/stars, the repository's GitHub stars from
// here (cached an hour at the edge) so every reader gets them: the browser no longer asks GitHub,
// whose unauthenticated limit (60 an hour per address) left readers behind shared addresses on
// the number baked into the page.
const REPO = "https://api.github.com/repos/s1dashu/quiet-md";

export default {
  async fetch(req, env, ctx) {
    const url = new URL(req.url);
    if (url.pathname === "/api/stars") return stars(req, env, ctx);
    return env.ASSETS.fetch(req);
  },
};

async function stars(req, env, ctx) {
  const cache = caches.default;
  const key = new Request(new URL("/api/stars", req.url).toString());
  const hit = await cache.match(key);
  if (hit) return hit;
  const headers = { "user-agent": "quiet-md-site", accept: "application/vnd.github+json" };
  if (env.GITHUB_TOKEN) headers.authorization = `Bearer ${env.GITHUB_TOKEN.trim()}`;
  let n = null;
  try { const r = await fetch(REPO, { headers }); if (r.ok) n = (await r.json()).stargazers_count; } catch {}
  if (typeof n !== "number") return new Response(JSON.stringify({ stars: null }), { status: 502, headers: { "content-type": "application/json", "cache-control": "no-store" } });
  const res = new Response(JSON.stringify({ stars: n }), { headers: { "content-type": "application/json", "cache-control": "public, max-age=3600" } });
  ctx.waitUntil(cache.put(key, res.clone()));
  return res;
}
