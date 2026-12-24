# Upstream

This repository started as a snapshot of [VectorCraft](https://github.com/storytold/vectorcraft).

- Commit: `a12ab85c05c863a093fd5d123ced00d52bffaa21`
- License: MIT OR Apache-2.0 (see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`; keep all three)
- Upstream git history is not included.

Changes made at import:

- `.github/workflows` moved to `.github/workflows-upstream-disabled`, and Dependabot's
  configuration renamed, because they rely on upstream runners, secrets and schedules.

Changes made since:

- Removed the ArtCraft logos (`docs/brand/`), the ArtCraft mark in the title bar, and the links to
  ArtCraft's website and Discord (Help menu, Home, About and the title bar).
- Renamed the app to Rasmly: the name in the interface and its translations, the programs (`rasmly`,
  `rasmly-cli`), the app id (`io.github.medomohamed22.rasmly`), the settings folder, the MCP server
  and its `rasmly://` links, the packaging, and the repository the updater checks.

Kept on purpose:

- The `.vectorcraft` file format and the marks inside saved files (SVG, PDF, EPS, `.ai`, PNG, PSD),
  so existing files still open and VectorCraft can open files saved here.
- The names of the three built-in CMYK profiles, which saved documents refer to.
- Crate names, `VECTORCRAFT_*` build and environment variables, the log file name and code comments,
  which keeps merges from upstream small.

The ArtCraft name and logos are trademarks and are not covered by the license. Do not bring them back
when merging from upstream.
