# NekoDrop AirDrop-only — Srihari1803 fork

An independent, privacy-focused development fork of [NekoDrop](https://github.com/zheznanohana/nekodrop) that concentrates on native AirDrop transfers between compatible Windows PCs and Apple devices.

**Status:** experimental development preview, not a production release. The original NekoDrop project, website and community are operated by the upstream maintainers; this fork is not an official upstream distribution.

## What this fork changes

- The native unified engine exposes AirDrop and its supporting service and CLI, not the former cross-ecosystem transport applets.
- The native Windows installer excludes standalone non-AirDrop transport executables and restricts its initial firewall policy to AirDrop.
- Persistent transfer history and recent-sender persistence are disabled, automatic external link previews are restricted, and the core network updater is disabled.
- The current preview builds and passes automated verification on GitHub Actions. Real Wi-Fi adapter and iPhone interoperability still require testing.

Optional compatibility and integration components remain in the source or package; the entire upstream codebase is not removed. There is no claim of an independent security audit.

## Downloads and policies

- [Development preview downloads](docs/AIRDROP-FORK-DOWNLOAD.md)
- [Privacy notice](docs/PRIVACY.md)
- [Code signing policy and status](docs/CODE-SIGNING.md)
- [GitHub Actions](https://github.com/Srihari1803/nekodrop/actions)
- [Upstream project and original documentation](https://github.com/zheznanohana/nekodrop)

The current installer is unsigned and may be blocked by Windows Application Control, as observed on a Windows 11 PC. Do not disable security protection to run it. A trusted signed distribution is planned; SignPath Foundation approval and credentials have not been obtained.

## Source and attribution

This fork is developed on the [feature/airdrop-only-rea branch](https://github.com/Srihari1803/nekodrop/tree/feature/airdrop-only-rea). It preserves the upstream [GPL-2.0 license](LICENSE), copyright notices and [component credits](docs/CREDITS.md). Original upstream documentation and translations in the repository may describe features or links that are not applicable to this experimental fork. Refer to the fork-specific pages above for the preview's current status.

NekoDrop is not affiliated with Apple. AirDrop is an Apple trademark; compatibility is not an endorsement by Apple.
