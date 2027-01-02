# Design and verification notes

## What the project set out to do

View cameras away from home on an 8 GB Windows laptop, without a phone mirror or an always-on PC at home. The first design target was five cameras. A growing account needs a paged catalogue and a bounded number of decoders.

| Input or constraint | Implementation | Observable result |
|---|---|---|
| TP-Link ID and optional two-step verification | Cloud sign-in with regional endpoints, app or email verification | Catalogue or a localised error. No passwords in settings |
| A changing camera list | Load on sign-in or session restore and refresh on request. Deduplicate by device ID | **Settings → Camera list → Refresh** also detects replacements when the count stays the same |
| Limited memory | One latest frame per visible camera, OpenH264 and GPU colour conversion | Off-page workers stop. Focus requests one stream |
| Different video dimensions | Request SD in the grid and size each Windows preview from the decoded frame | The same request can produce 360p and 720p tiles. Hover over a resolution for the requested quality and received dimensions |
| Readable previews | Put routine information in the caption. Reserve the image for the camera, exceptional states and temporary controls | Windows keeps the hardware revision in the sidebar and shows it on hover. Phones keep the model and resolution under the name. Tap the name for full details |
| Inspecting the scene | Magnify the displayed image between 100% and 400% and constrain panning to the source bounds | Double-click on Windows, pinch on phones or choose Zoom on TV. Source frames still go directly to capture and recording |
| Slow or stale live video | Pace decoded frames against stream timestamps and repaint on delivery | [Field observations and reproducible demo checks](../test-results/Hasil-uji.md) |
| Offline or shared devices | Put offline cameras last by default and respect cloud permission errors | Saving a custom order on the phone preserves a camera's place even when it goes offline |
| Changing the phone grid | A hold at 100% or the grid menu opens a numbered draft. Swap by dragging or tapping two cards, including across pages | Only the two selected positions change. Undo reverses one swap. Cancel discards the draft. A magnified preview still pans |
| Recognising the app | A blue and teal lens on white, with a matching monochrome mask for compatible Android launchers | The same silhouette works at small sizes and with wallpaper colours. The TV banner remains legible at a distance |
| MicroSD and talk | Stream clips through the relay. One click connects Talk and another cancels or disconnects. Open the microphone only after the relay accepts the session | Minimise, leave the feed, start playback or lose live video to stop Talk. Verifying the connection alone does not test audible output |
| Two languages | Keep identity and status separate from displayed text | Ctrl+L keeps the view, search and camera selection |

## Saving a phone layout

[CameraOrder](../mobile/java/CameraOrder.java) maps visible positions to stable camera identities. The grid and the list share a draft, so changing pages never commits an edit. [CameraWall](../mobile/java/CameraWall.java) can reposition existing views on the same page without restarting their decoders. The list uses small stills in memory for recently seen cameras. Other cameras get a symbol. This keeps every camera selectable without starting more streams.

The saved order belongs to this account on this phone. It stores digests of identifiers in preferences. A temporarily absent camera retains a slot and newly discovered cameras join at the end. The offline demo uses a different key. The phone guide covers [older remembered sessions](../mobile/README.md#arrange-cameras).

## Alternatives examined

The original review compared [Topo at 422c058](https://github.com/filirnd/topo/tree/422c058f78d2d35bb59bc0cbd7dfb9998844819f) for cloud access and recordings with [TapFeed at bffe440](https://github.com/zaifears/TapFeed/tree/bffe4402c4358916748f5eaddbd55708bbaf1032) for its Rust and local player design. The project uses a native viewer and an adapted [Rust cloud core](https://github.com/Dhananjay-JSR/tapo-camera-desktop/tree/d93c539c68a70085a6eae5b83921c2473d76102a) so it can use the same route on and off the home network. Local-only access and an emulator were poor fits for the original constraints.

## Reproducing a problem safely

Include the Windows version, model family, firmware version, layout, selected quality and steps to reproduce. Distinguish a camera missing from the catalogue from a camera listed with no video. Try the offline demo to separate a rendering problem from a cloud or camera problem. When reporting memory use, include the resolution and whether the reading is private working set or total working set.

The public project includes code, generated test media, design decisions and measured outcomes. Personal correspondence, account data, private test utilities and live camera captures are deliberately excluded.
