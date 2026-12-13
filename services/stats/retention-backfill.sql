-- app.retained for every cohort at once, as collect()'s retention() computes it day by
-- day: of the installs first seen on a day, those reported again 0 / 1 / 7 / 30 days
-- later, for return days up to yesterday (UTC). See README.md.
DELETE FROM metrics WHERE source = 'retention';
INSERT INTO metrics (day, metric, dims, value, source, collected_at)
WITH firsts AS (SELECT install, MIN(day) AS first FROM app_reports GROUP BY install),
  n(after) AS (VALUES (0), (1), (7), (30))
SELECT f.first, 'app.retained', '{"after":' || n.after || '}', COUNT(r.install), 'retention', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
FROM firsts f CROSS JOIN n
LEFT JOIN app_reports r ON r.install = f.install AND r.day = date(f.first, '+' || n.after || ' day')
WHERE date(f.first, '+' || n.after || ' day') <= date('now', '-1 day')
GROUP BY f.first, n.after;
