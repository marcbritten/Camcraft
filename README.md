# Evidence for #7559 (PR #7908): selection gestures as in SolidCraft

Before and after screenshots of the CamCraft window. The UI test harness rendered them with a software GPU (llvmpipe) on Linux.

- "before": NeoTech/Camcraft `main` at `be70ac568bbc3ed0dc0a9ae4444dd8b209911e7d`.
- "after": the PR head `863bbf4d526962fd0ab404d9f097865ecf1cc688`.

| Picture | What it shows |
|---|---|
| `*-fusion-plain-drag.png` | The Fusion mouse mapping. A plain left drag over the plate, with the button still down. Before: the camera orbits ("orbit" under the bar). After: the pick box is drawn, and the hint line says "left pick/box". |
| `*-fusion-plain-drag-released.png` | The same drag after the release. |
| `*-edge-1-click.png` | Edge mode, Contour1 open. A plain click on one rim edge of the prism. |
| `*-edge-2-shift-click.png` | Then Shift+click on a second rim edge. Before: the whole loop (5 runs). After: that one edge is added (2 picks). |
| `after-edge-3-double-click.png` | A plain click, then a double-click on the same second edge. The whole loop (5 runs). |

The Edge hint in the Selection group shows the new text too.

## How to render them again

The generator is not part of the PR. It lives in `generator/`.

1. Append `generator/box_select_shots.rs` to `crates/ui/src/egui_app/tests/box_select.rs`.
2. Append `generator/edge_shots_before.rs` (on `main`) or `generator/edge_shots_after.rs` (on the PR head) to `crates/ui/src/egui_app/tests/edge_click_modifiers.rs`.
3. Run `generator/run.sh before <folder>` or `generator/run.sh after <folder>`.

The harness sends the second click of a double-click to `interact::pick_at` with `Mods::double`, as the `double_click_pick` test does. It does not test egui's double-click timing.
