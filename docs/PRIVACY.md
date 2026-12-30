# Privacy notice — NekoDrop AirDrop-only (Srihari1803 fork)

This notice describes the experimental native Windows preview built from [Srihari1803/nekodrop](https://github.com/Srihari1803/nekodrop) on the `feature/airdrop-only-rea` branch. It is distinct from the [upstream NekoDrop privacy policy](https://github.com/zheznanohana/nekodrop/blob/main/docs/PRIVACY.md). It documents known current behavior, not an assurance of a complete independent privacy or security audit.

## Local data and transfers

AirDrop uses local wireless discovery and direct transfer with nearby compatible Apple devices. Discovery may convey the device name and protocol identity information; sending exposes the selected files or links to the chosen recipient. Incoming files are saved in the selected receive location. This fork does not operate a central file relay or cloud storage service.

The native core disables persistent transfer history and recent-sender persistence; existing stored recent-sender entries are purged where possible. The preview also disables core network update checks/downloads and restricts automatic external link previews in the changed client paths. These changes do not mean that no local operational data exists: settings, received files, Apple identity material when configured, driver state, and installation or service diagnostics may remain on the device. GPUI diagnostic persistence was restricted; other components can still maintain operational logs such as the installer log in `C:\ProgramData\nekodrop\install.log`.

The unified engine rejects non-AirDrop transport applets. Optional compatibility, integration and plugin code remains in the project; legacy upstream documentation may describe functions unavailable in this preview.

## Network activity and third-party services

| Activity | When and what is communicated |
| --- | --- |
| AirDrop | Discovery and transfers with nearby compatible devices over the local wireless connection. |
| Wi-Fi firmware | The installation script may download firmware matching the detected adapter from upstream firmware sources or configured mirrors; the download is checked against an expected SHA-256 digest. The provider can receive normal connection metadata (such as IP address and requested URL). |
| Updates | The native core's update checking and installer downloading are disabled in this fork. The source still contains upstream update endpoints for compatibility; the fork does not provide automatic production updates. |
| Optional Apple identity features | If explicitly enabled, authentication can contact Apple services; required Apple components may be downloaded. Apple identity data is stored locally according to the implementation. |
| Wi-Fi and network connectivity | Normal use of the chosen network may use DNS or connectivity checks, and opening a captive-portal sign-in page may open a browser to a network sign-in destination. |
| Plugins, module store or MCP | Optional integrations may access third-party services, local programs or data based on their configured permissions and user actions. MCP is not required for AirDrop. The preview retains compatibility components; their behavior depends on configuration. |
| Explicit feedback | The inherited GPUI feedback dialog can send a user's description, optional email, collected diagnostic data and chosen images to the upstream feedback service at `nekodrop.studiozhe.com` or `nekodrop-studiozhe.pages.dev` only upon submission. These services are not operated by this fork. Review the report and the upstream privacy policy before submitting. |
| External links | Selecting a website, community link, project-documentation link or a received link can open an external site. Some inherited About links still refer to the upstream project. The external service has its own privacy terms. |

The fork maintainer has not set up a separate telemetry or feedback server. Diagnostics generated locally should be reviewed before sharing; do not submit private files, credentials, device IDs or other sensitive material in public issues. Third-party providers have their own data handling practices. The upstream policy and [component credits](CREDITS.md) provide additional context but are not an endorsement or guarantee by this fork.

## Installation, trust and user control

Installation of the AirDrop radio path can change Windows Wi-Fi driver configuration and can install a locally generated driver-signing certificate into system trust stores. It does not establish a publicly trusted signature for the application. The preview is unsigned; do not disable Windows security controls to run it. See [code signing status](CODE-SIGNING.md).

You may choose which files to send, when to receive, whether to configure optional accounts or modules, and whether to send feedback. Uninstallation is intended to restore the prior Windows Wi-Fi configuration and remove application components, but user files, operating-system logs or other residual data may remain. Hardware-level installation and recovery have not yet been verified on every configuration.

For documentation or privacy questions, use the [fork repository](https://github.com/Srihari1803/nekodrop) and avoid posting private information publicly. This notice will be revised if further code audits, optional feature removal or release-signing changes affect the preview.
