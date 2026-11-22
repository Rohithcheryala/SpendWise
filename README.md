# Spendwise Sync Lab

## Overview
Serverless bidirectional LAN device sync between Flutter mobile and Tauri desktop.

## Architecture
- **Shared Rust crate** (`libs/sw_device_sync`): identity, discovery, transport, protocol, messaging, connection
- **Flutter Android** (`apps/android`): FFI via `dart:ffi`, Material 3 UI
- **Tauri Desktop** (`apps/desktop`): Native Rust backend, minimal UI

## Build

### Rust crate
```bash
cd libs/sw_device_sync && cargo build --release
# Android: export ANDROID_NDK_HOME=<path> && cargo build --target aarch64-linux-android --release
```

### Tauri desktop
```bash
cd apps/desktop && cargo tauri build
```

### Flutter Android
```bash
cd apps/android && flutter pub get && flutter build apk --release
```

## Verification steps
1. Start desktop app
2. Start Android app on same Wi-Fi
3. Auto-discovery both ways
4. Connect Android to desktop
5. Send messages bidirectional
6. Multiple messages without reconnect
7. Disconnect and reconnect
8. No external server required

## Security
Development-only model. Not production-secure. No encryption. Local network only.

## Limitations
- No production encryption
- No NAT traversal
- No internet P2P
- No push notifications
- No group management
- mDNS may need multicast lock on Android
