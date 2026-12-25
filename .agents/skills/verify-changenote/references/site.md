# Check the documentation site

Read `zensical.toml`, `pyproject.toml`, `.github/workflows/docs.yml` and the affected pages.
Check examples against the implementation, new pages against navigation, and moved content against existing section links.

## Build and preview

1. Follow **Documentation site** in `docs/development.md` for the locked setup and clean Zensical build.
   The build writes to the ignored `site/` directory.
   A preview and a clean build share a cache.
   Stop only your own preview before rebuilding.
   If another preview prevents a safe build, report the blocker.
2. Start the documented preview in a managed process with `-a 127.0.0.1:<port>`.
   Confirm that the local URL serves this checkout.
   Stop that process after inspection, including on failure.
3. Before launching Chrome or Chromium, check `WSL_DISTRO_NAME`, `WSL_INTEROP` and `/proc/sys/kernel/osrelease`.
   Treat either nonempty variable or a case-insensitive `microsoft` or `wsl` kernel marker as WSL.
   - On WSL, verify a working Wayland connection before launching with `--ozone-platform=wayland`, including through automation.
     Verify the flag before attaching to an existing browser.
   - If Wayland or the flag is unavailable, report browser checks as incomplete.
     Do not fall back to X11 or restart a user-owned browser.

## Inspect the rendered pages

- Open the homepage and every affected page.
  If no pages changed, include a representative guide.
  Read the content and test changed navigation, links and interactions.
- Capture each page after rendering at desktop and mobile viewport sizes.
  Use the local start time in 24-hour format for the evidence directory:
  `.verifications/YYYY_MM_DD_HH_MM_visual-zensical-<topic>/`.
  Use a lowercase kebab-case topic and name each image by page and viewport, such as `agents-mobile.png`.
- Open the screenshots and compare them with the requested result, supplied references and existing design.
  Check navigation, text, tables, code blocks and images for clipping, overlap, overflow and readability.
  A build, DOM check or uninspected screenshot does not establish visual correctness.

Report build results, URLs, viewport sizes, screenshot paths and visual findings.
Identify any incomplete browser or image checks and what is needed to finish them.
Local verification does not prove deployment.
