# PIDGINS 6.1 for iPhone

The ARM64 library includes the Rust app entry point, gameplay, graphics, music and sound effects. Rust calls UIKit, AVFAudio, Audio Queue Services and libdispatch on the phone. The app uses Apple’s Objective-C runtime through Rust bindings. All PIDGINS host code is Rust.

## Install on an iPhone

Use Xcode 26.x with the iOS 26 SDK on a Mac and an iPhone running iOS 16 or later. If you downloaded the two source ZIPs, assemble the project as described in the main README and start at step 1. If you have the separate iPhone kit containing `ios/lib/aarch64-apple-ios/libpidgins.a`, start at step 2.

1. For a fresh build or after editing Rust or media, install stable Rust with rustup and run `cargo xtask ios device` from the project root. The task installs the compiled library at the path Xcode uses.
2. Open `ios/Pidgins.xcodeproj` on the Mac. Sign in to Xcode with an Apple Account. Under **Pidgins → Signing & Capabilities** select your team. If necessary, replace the suggested bundle identifier with one registered to that team.
3. Connect and trust the iPhone. Enable Developer Mode if prompted, choose the phone as the destination and press **⌘R**. Once the app is installed, disconnect the phone and launch PIDGINS from its Home Screen.

Xcode links the library and signs the final app. A static library cannot be installed directly. Development signatures expire. For TestFlight or App Store distribution use an Apple Developer Program team and **Product → Archive → Distribute App**. Use a stable bundle identifier and signing team to preserve your app’s local data through upgrades.

## Rust host

* `src/ios/uikit.rs` exports the app entry point. The Xcode project has an empty Compile Sources phase by design. Xcode links a target only when it has an object file, so the project asks for a single-object prelink: it takes `_main` from the target-specific Rust library and hands Xcode the one object it needs. The final link then finds the rest in the same library. Debug builds disable Xcode’s debug dylib launcher.
* The Rust entry point registers for activation and interruption notifications before Miniquad creates the UIKit window. On activation, the app updates the safe area and sets the audio session to Ambient so Silent Mode and other apps’ audio are respected.
* A transparent touch view receives only the fingers that changed during each UIKit event. `src/ios/contacts.rs` assigns an independent ID to each new contact and drops stale IDs after interruption. This lets one thumb keep steering while the other flaps.
* `src/ios.rs` forwards input and pause state. Haptics and score sharing execute on the main queue. Only the best-score message goes to the share sheet. Progress remains in Application Support. The privacy manifest covers local file operations and timing.

Miniquad 0.4.11 uses the application delegate lifecycle. Use the iOS 26 SDK for this build. Linking against SDK 27 or newer requires a [scene-based lifecycle migration](https://developer.apple.com/documentation/uikit/transitioning-to-the-uikit-scene-based-life-cycle).

## Check the code

With the source project on a Mac, `cargo xtask ios simulator` builds for the Mac’s simulator architecture. Run `cargo xtask ios check` for both a simulator build and an unsigned device build. Simulator and device archives differ even on Apple Silicon. With a simulator already running, install and launch from the repository root.

```sh
xcrun simctl install booted ios/build/Build/Products/Debug-iphonesimulator/Pidgins.app
xcrun simctl launch booted com.peddycoart.pidgins.nativegame
```

Use the app’s current identifier if you changed it in Xcode. The contact tests also run on a desktop without UIKit.

```sh
rustc --edition=2021 --test src/ios/contacts.rs -o /tmp/pidgins-contacts
/tmp/pidgins-contacts
```

## On-device checks

* Launch in airplane mode. Play through the prologue and check both wings, a simultaneous vertical flap, held turns and downward slides.
* Verify the HUD clears the camera cutout and the controls clear the Home indicator.
* Test stereo music, individual wing effects, vibration and Silent Mode. Confirm the app pauses on interruption. Resume and verify music and touch input recover.
* Trigger the score share sheet, then dismiss it. Close the app after a checkpoint and verify progress and preferences survive a relaunch.
