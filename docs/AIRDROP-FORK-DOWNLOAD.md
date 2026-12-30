# Downloads — NekoDrop AirDrop-only development preview

**Experimental, unsigned, not a production release.** This is an independent fork of [NekoDrop](https://github.com/zheznanohana/nekodrop). No GitHub Release has been published by this fork yet. The preview is provided through a time-limited GitHub Actions artifact for development and evaluation only.

## Latest verified preview

| Item | Details |
| --- | --- |
| Build | Windows x64, installer version 3.8.7, built 30 December 2026 |
| Source commit | [2ef25f653fc3ba3cedb50536698af776269e6a6c](https://github.com/Srihari1803/nekodrop/commit/2ef25f653fc3ba3cedb50536698af776269e6a6c) |
| Code verification | [5/5 jobs passed](https://github.com/Srihari1803/nekodrop/actions/runs/52847484665) |
| Installer verification | [Build and client self-tests passed](https://github.com/Srihari1803/nekodrop/actions/runs/52847233859) |
| Artifact | [installer-unsigned.zip](https://github.com/Srihari1803/nekodrop/actions/runs/52847233859/artifacts/18280913254) (22.1 MB; GitHub sign-in may be necessary) |
| Installer inside ZIP | `nekodrop-3.8.7-setup.exe` |
| Expected SHA-256 of EXE | `ADE4185FEBC609667C0FC5DF096515DB0D22F6BE004FC6D0F98610C73A0C9557` |

GitHub Actions artifacts expire; this one was listed as expiring **30 March 2027**. The build log reports the executable hash shown above. A matching hash helps establish that the downloaded file matches this build, not that it is digitally signed or independently security-audited.

This preview reduces idle UI refresh scheduling from 25 Hz to 5 Hz while retaining the 25 Hz cadence during active discovery and transfers. Actual resource savings are not yet measured. The final code verification run includes a subsequent README-only compatibility-table correction.

## Signature and compatibility limitations

The fork intends to apply for trusted code signing through [SignPath Foundation](https://signpath.org/). Approval has not been obtained; neither this development artifact nor the fork should be described as signed by SignPath Foundation.

Windows 11 Smart App Control has blocked the unsigned engine on a real laptop during staging. Do not bypass the block or weaken Windows security settings. A trusted signed build and real-device interoperability testing are still required. Supported radio/adapter behavior is hardware-dependent.

- [Code signing policy](CODE-SIGNING.md)
- [Privacy notice](PRIVACY.md)
- [Builds and verification history](https://github.com/Srihari1803/nekodrop/actions)
- [Current source](https://github.com/Srihari1803/nekodrop/tree/feature/airdrop-only-rea)

The original upstream project distributes its own software independently; upstream release signatures do not apply to this fork. Source and component notices are available under the project's [license](../LICENSE) and [credits](CREDITS.md).
