## WinTapo v0.4.0 for Windows x64

[Download WinTapo-v0.4.0-Windows-x64-Portable.zip](https://github.com/twtindo-cmyk/WinTapo/releases/download/v0.4.0/WinTapo-v0.4.0-Windows-x64-Portable.zip) · [SHA256SUMS.txt](https://github.com/twtindo-cmyk/WinTapo/releases/download/v0.4.0/SHA256SUMS.txt)

Extract the entire ZIP and run `WinTapo.exe`. Keep the `assets` and `licenses` folders with the offline guide. The executable is unsigned. Compare `Get-FileHash .\WinTapo-v0.4.0-Windows-x64-Portable.zip` with the checksum above.

**Added**

- Camera details now read **Model C500 - Hardware version 1.0** in English and **Model C500 - Versi perangkat keras 1.0** in Indonesian. The sidebar, tiles, Manage and player use the same information. Hover over a shortened label to read the full text.
- Search accepts the displayed hardware revision, including when a dedicated version field supersedes a suffix in the camera model.

**Changed**

- Google Sans Flex Regular and SemiBold are bundled with the viewer and the offline guide. No font download is needed at startup. The ZIP includes the font licence.
- Each tile places the name and camera details on separate lines. Small tiles can show **HW**. The first six demo tiles now use six different sample scenes.
- A dedicated hardware field takes priority. Recognisable suffixes such as `C100 5.0` provide a fallback. Missing versions stay hidden. The original model string is preserved for streaming.

**Graphics reliability**

- WinTapo now finishes pending GPU work before retiring a group of video textures, sets shader samplers once and clears camera texture bindings after drawing.
- One early stress run stopped in the Intel OpenGL module `ig9icd64.dll`. A similar event existed on v0.3.0. Repeat tests completed, but the cause remains unconfirmed. Please include your GPU, driver version, grid size and last action if you see a similar crash.

**Bahasa Indonesia** · Angka seperti 1.0 dan 5.0 kini diberi keterangan versi perangkat keras. Arahkan kursor ke teks singkat untuk melihat detailnya. Google Sans Flex tersedia secara offline. Pelepasan tekstur video saat mengganti tampilan juga diperbarui.

WinTapo is an independent viewer using an unofficial Tapo cloud interface. Features depend on your camera and account permissions.

[Guide](https://github.com/twtindo-cmyk/WinTapo/blob/v0.4.0/UserGuide.html) · [Verification](https://github.com/twtindo-cmyk/WinTapo/blob/v0.4.0/test-results/Hasil-uji.md) · [All versions](https://github.com/twtindo-cmyk/WinTapo/blob/main/CHANGELOG.md) · [Mobile release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/mobile-v0.4.0) · [TV release](https://github.com/twtindo-cmyk/WinTapo/releases/tag/tv-v0.4.0)
