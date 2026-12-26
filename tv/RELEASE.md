## WinTapo TV · Android TV preview

Install **WinTapo-TV-v0.1.0-alpha.1-arm.apk** on an Android TV or Google TV with Android 7.0 or later and ARMv7 or ARM64. This is a sideloadable preview for testing. The target Changhong TV has not yet been tested in person.

- One live camera at a time. The viewer requests SD and sends H.264 to Android MediaCodec.
- Use **OK** to open, **Left / Right** to switch feeds and **Back** to return to the list. Home stops the stream.
- Try **Offline demo** to test decoding and the remote without an account. Sign in with your own TP-Link ID. Choose email or the Tapo app for two-step verification.
- English (UK) and Bahasa Indonesia are included. Remembering the session is optional.
- Video only. There is no audio, talk, playback, PTZ or multi-camera grid in this preview.
- The APK only requests internet access. Compare its SHA-256 digest with the attached manifest before installation.

The native builds, manifest, signature, alignment, JNI calls and sample video headers have been checked. Live TV playback, memory use and device-specific compatibility still require a physical test. [Installation and test guide](https://github.com/twtindo-cmyk/WinTapo/blob/tv-v0.1.0-alpha.1/tv/README.md).
