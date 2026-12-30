# Code signing policy — NekoDrop AirDrop-only (Srihari1803 fork)

## Current status: unsigned development preview

The fork is independently maintained at [Srihari1803/nekodrop](https://github.com/Srihari1803/nekodrop), on the `feature/airdrop-only-rea` branch. It is not the original NekoDrop distribution or a SignPath-approved project.

We intend to apply to [SignPath Foundation](https://signpath.org/) for open-source code signing. **The service has not yet been approved or configured for this fork, no certificate has been issued to it, and its preview installer is unsigned.** This statement will be updated only if the service actually approves and signs the fork's artifacts. Do not interpret upstream signatures or its signing policy as covering this fork.

## Proposed signing and release process

- Build the fork's reviewed source using GitHub Actions; preserve the exact commit, workflow results, binary hashes and component attribution.
- Sign the fork's own eligible executables using a trusted provider, including the AirDrop engine, desktop client, and Windows installer. Follow the provider's rules for third-party components; do not sign someone else's binaries without authorization.
- Keep signing keys with the approved signing provider; never put tokens or private keys in source code or public logs. Configure the fork's own project credentials rather than the upstream project's credentials.
- Require explicit release approval from the repository owner before submitting artifacts for trusted signing. Verify Authenticode signatures and package hashes before publishing. Until approved and verified, label every artifact as unsigned.
- The existing preview workflow intentionally does not inherit release signing secrets.

The inherited installer also has a separate local driver-catalog signing mechanism for supported adapter configurations. It does not produce a publicly trusted Authenticode signature on the Windows application and does not resolve Smart App Control restrictions. See the [privacy and installation notice](PRIVACY.md).

## Roles

- Repository owner and current maintainer: [Srihari1803](https://github.com/Srihari1803).
- A separate SignPath approver and reviewer configuration has not been established. These roles and the required review/approval process must be configured before production signing.
- Upstream maintainers are not designated as signing approvers for this independent fork.

## Downloads and privacy

- [Development preview downloads](AIRDROP-FORK-DOWNLOAD.md)
- [Fork-specific privacy notice](PRIVACY.md)
- [Original upstream signing policy](https://github.com/zheznanohana/nekodrop/blob/main/docs/CODE-SIGNING.md) (for upstream only)

Report potential tampering or invalid signatures via the fork repository's available GitHub contact channels; do not run a suspicious or blocked binary. The fork is currently a development project and does not claim a production release or provider endorsement.
