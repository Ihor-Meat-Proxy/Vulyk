# Vulyk public website

Static marketing page for **vulyk.app** (or GitHub Pages). No build step.

## Local preview

```bash
python3 -m http.server 8765 --directory website
# open http://127.0.0.1:8765/
```

## Deploy

- **GitHub Pages:** enable Pages from the `website/` folder on `main` (or use
  [`.github/workflows/pages-website.yml`](../.github/workflows/pages-website.yml)).
- **Any static host / CDN:** upload `website/` as the document root; point DNS
  at the CDN after origin TLS works (see
  [`docs/guides/production-hosting.md`](../docs/guides/production-hosting.md)).

Assets are copies of `docs/assets/vulyk-*.svg`. Keep them in sync when the mark
changes.
