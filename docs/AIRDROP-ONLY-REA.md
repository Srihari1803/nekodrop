# AirDrop-only fork

Development target, not a verified release.

Keep native AirDrop, AWDL, Bluetooth, supported radio backends, driver rollback, encrypted transfers, optional Apple ID and manual approvals. Remove other sharing protocols, relay, plugin store, persistent history, telemetry, crash uploads, external previews, automatic updates and runtime MCP. Apple authentication is an explicit opt-in exception to local-only networking. Preserve certificate validation and protected credential storage. No automatic acceptance. Audit firmware installation separately.

## REA
Use https://github.com/Srihari1803/rea as an external development tool. Review its README and license; install from a trusted directory using its documented setup. Analyze only authorized local artifacts and sanitized captures. Do not ship REA or upload credentials, contact hashes or transfer contents.

## Release gates
Audit core routing, settings, UI, installer, workspace and lockfile, external requests and persistence. Run Windows CI, test both directions on actual Apple hardware, verify network traffic with and without Apple ID, verify sign-out and driver rollback. Preserve GPL-2.0-only and third-party notices. Do not release until these gates pass.
