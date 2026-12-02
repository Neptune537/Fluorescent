# Kuroshio Office for Android

This Android NativeActivity is a separate package, `com.kuroshio.office`, built from the Fluorescent Rust SDK. It shows local campus, agent, sky, and governance data, and links to the authenticated Office service for Boardroom, Blackboard, Studio, and approvals. It does not claim to display live private service data without authentication.

On the rebuilt workstation, install the Android SDK Platform 35, Build Tools, NDK, and Android platform tools. Set `ANDROID_HOME` and `ANDROID_NDK_HOME` to those installed directories, and enable USB debugging on each Samsung device. From the Fluorescent workspace:

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk --locked
cargo apk build -p fluorescent-office-android --target aarch64-linux-android --release
adb devices -l
adb install -r <path-to-produced-apk>
```

Check the APK path emitted by `cargo apk build` before running `adb install`. When more than one device is connected, use `adb -s <device-serial> install -r <path-to-produced-apk>` for each one. Confirm `adb devices -l` shows `device`, then open Kuroshio Office and check campus selection, native tabs, Vulkan presentation, touch navigation, external Office link handling, and data after relaunch. A device showing `unauthorized` needs its USB debugging prompt accepted on the phone.

The package ID is distinct from `com.kuroshio.lemuria`, so both can remain installed. No signing key is checked into this repository. A release distributed outside local `adb` testing needs an owner-managed signing key and a device pass.
