# Working on WinThemr

- **Windows builds happen on GitHub Actions.** Each part has its own workflow in `.github/workflows/<part>.yml` with a `paths` filter, split into jobs that run in parallel. `windows-2025` (x64) has a live Windows 11 style taskbar, Start and desktop; `windows-11-arm` is real Windows 11 25H2. Neither has a GPU, so Direct3D uses WARP.
- Local checks go through `scripts/check.sh <command>`. It runs one heavy command at a time at low priority. `cargo check --target x86_64-pc-windows-gnu -p <crate>` works on Linux.
- Commit and push only your own paths: `scripts/push.sh "message" path...`
- Tests must exercise real behaviour. UI work is not finished until someone has looked at a screenshot of it from CI.
- Clean code: small modules, comments that explain why, no dead code, no copied code without its licence noted in `THIRD_PARTY.md`.
- All artwork, themes and sounds are original. No Microsoft, Apple or other brand assets.
- User-facing text is short, plain and friendly.
