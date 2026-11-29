# HolOS site — course + docs

Static glassmorphic site. The main experience is the **Build your own OS** course under `course/`.

Live: https://kawaiisane.github.io/holos/

## Structure

| Path | Purpose |
|------|---------|
| `index.html` | Friendly course hub |
| `course/` | Full curriculum (Setup, Basics, Interrupts, Parallel Rust) |
| `docs/` | Roadmap + architecture (links into course) |

## Local preview

```bash
python3 -m http.server 8080 --directory site
```

Open http://localhost:8080 — start at **Start the course**.
