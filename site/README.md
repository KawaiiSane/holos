# HolOS site

Static glassmorphic holographic landing + docs. No build step.

Live: https://kawaiisane.github.io/holos/

## Local preview

```bash
python3 -m http.server 8080 --directory site
```

Open http://localhost:8080

## GitHub Pages

Deploy from the `site/` folder on `main`, or use the `pages` job in
`.github/workflows/ci.yml` (GitHub Actions source).
