# Luft Drop — Microsoft Store edition

A separate Rust desktop app for user-controlled file transfers over your existing private Wi-Fi or Ethernet network. It does **not** install drivers, services, certificates, or firmware, and it does not modify Windows networking or security settings. It is not Apple's native AirDrop and does not appear in the AirDrop menu.

## Use

1. Open Luft Drop on Windows and choose the private IPv4 address of your Wi-Fi/Ethernet connection.
2. Select individual files to share, or enable receiving and choose a destination folder.
3. Read the local-network security notice, confirm you trust the network, and start a temporary sharing session.
4. Scan the QR code using your iPhone or Android camera, or open the link in another device's browser on the same network.
5. The phone can download selected files or upload files if receiving was enabled. Stop sharing when done; sessions expire automatically after 15 minutes.

The receiving device does not need a dedicated app. This first version is QR/link-based rather than automatic nearby-device discovery. It supports private IPv4 only; VPNs, guest networks, firewall filtering and Wi-Fi client isolation may prevent connectivity. It does not create firewall rules. Windows may show a firewall prompt; use only trusted private networks. Do not disable operating-system security features. Transfers are plain HTTP, not encrypted. Keep the random session link private. Anyone who obtains an active link may access the explicitly shared files or upload to the chosen folder if permitted.

Uploads are opt-in, limited to 512 MiB each and 2 GiB per session; two uploads can run concurrently. Files are saved with a random prefix and validated name and never opened automatically. Incomplete upload cleanup is best effort. Downloads are limited to individually selected files; the requested size must match the initial file selection. The app does not collect analytics, contact a cloud service or persist a transfer history. Session activity stays in memory. Received files persist in the destination you choose.

## Build and package

Use Windows x64, current stable Rust (MSVC), MSVC build tools and Windows SDK MakeAppx. From this directory:

```powershell
cargo test --all-targets
cargo build --release
powershell -NoProfile -File packaging/package.ps1
```

The generated `target/store/LuftDrop-1.0.0.0-x64.msix` uses the reserved Partner Center identity. It is unsigned and intended only for Store submission, not direct installation. Microsoft signs accepted MSIX packages. No keys or certificates are included. Before submission, test functionality with a real Windows machine and iPhone/Android on the same private Wi-Fi, run Windows App Certification Kit, check the Microsoft Store policies, and prepare listing assets and privacy URL. The restricted `runFullTrust` capability is needed for the native Rust desktop UI, standard file pickers and local-network listener; it does not request administrator privileges.

This branch keeps the original upstream GPL-2.0 source and the AirDrop-only fork intact. Luft Drop is an independent driverless edition, not an official release of upstream NekoDrop or Apple software. License: GPL-2.0-only; see the repository root LICENSE and dependencies' respective licenses.
