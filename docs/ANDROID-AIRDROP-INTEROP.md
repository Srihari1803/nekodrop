# Android / Apple interoperability research

## Existing implementation

Google announced Quick Share interoperability with AirDrop on November 20, 2025, starting with the Pixel 10 family. Its security description confirms a Rust communications layer, direct device-to-device transfers, recipient approval, and initial support for AirDrop's Everyone for 10 minutes mode. The official announcement and security material do not link to publicly released source code for this specific interoperability layer.

- [Google announcement](https://blog.google/products-and-platforms/platforms/android/quick-share-airdrop/)
- [Google security design](https://blog.google/security/android-quick-share-support-for-airdrop-security/)
- [Google Nearby Connections source](https://github.com/google/nearby/tree/main/connections) — a separate public cross-platform connectivity library; not the released source of Google's AirDrop interoperability layer.
- [RQuickShare](https://github.com/Martichou/rquickshare) — community Rust implementation for Android Quick Share on Linux/macOS, not Google's AirDrop layer.

## Integration strategy

NekoDrop already has a native [AirDrop engine](../rust/crates/nekodrop-airdrop) and a separate [Quick Share crate](../rust/crates/nekodrop-quickshare), with LAN discovery, Bluetooth transport support, protocol framing, UKEY2 session handling and transfers. The native AirDrop-only preview intentionally does not ship or enable the latter.

If Android support is added, first evaluate the existing Quick Share engine in a separate experimental Windows build rather than introducing a duplicate networking stack. Keep transfers local, require user consent, preserve existing disabled-by-default behavior, and provide explicit per-protocol capability reporting. Do not copy closed Android binaries or presume that a public Nearby Connections library implements AirDrop.

Before distribution:

1. Verify device-to-PC and PC-to-device discovery and file transfer on supported Windows hardware and Android devices.
2. Validate protocol framing, session authentication, size limits, cancellation, and safe file handling.
3. Test coexistence with AirDrop, including Wi-Fi/Bluetooth adapter ownership and driver interactions.
4. Review the licenses and provenance of any proposed third-party dependency, and sign every shipped Windows executable.

No Android interoperability claim is made for this AirDrop-only preview. Hardware tests and an explicit decision to enable the additional transport are still required.
