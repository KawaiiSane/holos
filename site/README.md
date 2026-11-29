# HolOS site

Static glassmorphic holographic landing + docs. No build step — works on GitHub Pages.

## Local preview

```bash
python3 -m http.server 8080 --directory site
```

Open http://localhost:8080

## GitHub Pages (when you deploy)

1. Push this repo to GitHub
2. Settings → Pages → deploy from `/site` on `main`, **or** uncomment the `pages` job in `.github/workflows/ci.yml`
3. Replace `YOUR_USERNAME` in HTML/README links
