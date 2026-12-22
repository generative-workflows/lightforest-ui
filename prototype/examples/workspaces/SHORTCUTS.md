# Moving regions in Lightforest Prototype

Hold **Option** on macOS or **Alt** elsewhere for the shortcuts below. Linux and Windows also accept **Super** if the desktop passes it through. Commands act on regions inside the app. The left rail stays available on all nine workspaces.

Open the picker with **Option + R**, choose a region and press **Option + Q** to add another of the same kind. **Option + V** lifts the focused region out of its tile. Drag it with **Option + left button**, then press **Option + T** to tile everything again.

## Region labels and prompts

- **Option + L** cycles between the focused region, small numbers on every region and no labels (the default). Region numbers are unique within the window. Moving or restoring a region keeps its number. A duplicate gets a new number.
- Right-click a region and choose **Rename region** or press **F2**. Enter saves, Escape cancels and an empty name restores the content title. Renaming reveals the focused label if labels were hidden. Layout undo also restores names.
- Use **⌘I** to prompt the focused region, or right-click and choose **Prompt region**. **⇧⌘I** reveals all targets temporarily. Click any region to target it. On other platforms use Ctrl instead of ⌘ and Alt instead of Option.
- Click the target above a draft to change it without retyping. **Enter** or **Copy prompt** copies the workspace, region number, title, content type and instruction as plain text. Paste this into your chat. The prototype has no model connection and sends nothing. A region number identifies a view within this window and does not give another app access to its contents.

## Undo and redo

Use **Undo layout** above the overview button in the rail, or press **Command + Z** on macOS and **Control + Z** elsewhere. Add **Shift** to redo. The last 64 layout changes are shared across the nine workspaces and scratchpad. Undoing a close brings back the same region. A drag counts once when released. Changing focus, switching workspaces and editing content inside a region stay separate.

## Pointer

- Click a region to focus it. Right-click for actions.
- Double-click or right-click empty canvas to open the [region minimenu](canvas-picker.png). Press **Enter** to place an **Empty Region**, or type to filter and press Enter to place the first match. Click a result or use ↑ and ↓ to choose another. Double-click inside an Empty Region to fill it in place. Escape or a click outside dismisses it. A new floating region uses the original click position, even when the menu shifts to fit.
- Use **+** in the rail or **Option + R** for the full picker with Tiled and Floating options.
- Drag the short grip at the top center to move a region, or hold Option (Alt elsewhere) and drag its body. Double-click the grip to maximize or restore.
- Hold **Option** (Alt elsewhere) and drag the **grip** to place a copy on the canvas or on another workspace number. Escape cancels the copy.
- Press **Command + D** on macOS or **Control + D** elsewhere to duplicate the focused region, or right-click and choose **Duplicate region**. Each copy has its own placement and shows the same demo data. Undo removes the copy in one step.
- Drag the gutter between two regions to expand one and shrink the other. This works across floating and tiled regions. If one long edge touches a stack, the stack follows that edge. Separate rows stay independent.
- Drag an edge facing empty canvas to resize just that region. To pull a region away from a shared edge, hold Option + Shift (Alt + Shift outside macOS) and drag inward inside it.
- Drag a tile onto empty canvas to float it at its current size. Drop a tile over a tiled neighbor’s center to exchange positions. Drop near an edge to split on that side. A floating region stays free until you drop close to a tile edge. Hold Shift after starting a move to force floating over a tile. Escape cancels the drag.
- Drop a region on a number to move it there. Shift-click a number to send the focused region and follow it. A dot marks an occupied workspace.
- Hold Control together with Option or Alt to pan the image or 3D plot inside its frame.

## Modified pointer gestures

| While holding the modifier | Result |
| --- | --- |
| Left drag on body | Move a region |
| Left drag on top grip | Duplicate a region |
| Shift + left drag | Detach a tile and resize from the nearest corner, or resize an existing float. Hold both keys before pressing the mouse button. |
| Shift + wheel | Move the focused region to a neighboring workspace and follow it |

## Keys

| While holding the modifier | Result |
| --- | --- |
| R / Shift + V | Open the picker with the workspace default / explicitly choose floating |
| Q or Return | Repeat the last region using this workspace’s placement mode |
| C | Close the focused region |
| V | Switch between floating and tiling |
| T / Shift + T | Tile all regions / float all regions |
| Arrow | Focus in that direction |
| Shift + arrow | Move in that direction |
| Control + arrow | Move the right or bottom edge, leaving other regions in place |
| Semicolon / apostrophe | Resize left / right |
| J / Shift + J | Rotate the split / exchange its two sides |
| B | Balance the splits |
| P | Toggle pseudotiling, keeping a smaller region inside a tile |
| Shift + P | Pin a floating region across workspaces |
| Control + C | Center a floating region |
| Shift + F | Fill Available Space around the focused region |
| F or D | Fill the workspace with one region or restore the layout |
| Backtick / Shift + backtick | Cycle forward / backward through regions |
| 1–9 | Switch workspace |
| Shift + 1–9 | Move the focused region and follow it |
| Control + 1–9 | Send the focused region and stay here |
| Left / right bracket or Page Up / Page Down | Cycle workspaces |
| S / Shift + S | Toggle the scratchpad / send the focused region to it |
| Tab or O | Toggle the workspace overview |
| / | Show shortcuts |

## Floating space

In workspace 1, hold Option and Shift, press in the lower-right quarter of Waveform and drag up and left. Waveform lifts out at its current size and its opposite corner stays in place. The other tiles stay put. Double-click the exposed canvas to add a region, or press Option + V with Waveform focused to put it back in its original slot. Escape during the drag restores the split. To resize adjacent tiles together, drag their shared divider with no modifier keys.

Empty workspaces default to floating. Double-click the dots to place a region near the pointer. You can drag across a whole row or column of regions. When the preview crosses an occupied area, the outline shows the proposed legal landing spot. Release to place it there or press Escape to cancel. Resizing stops at neighboring edges.

An isolated guide holds an edge within three logical pixels and eases out over the next six. Closely spaced guides have smaller ranges. A moving region can also snap to the canvas center. The outer canvas edges never snap. Resizing aligns only the edges you pull.

Move toward the center of a similarly shaped gap to preview a fit. Fast passes wait for you to slow down. Pause for about 120 ms beside an edge region to start a row along the top or bottom, or a column along the left or right. Interior regions still offer alignment guides and bounded gap fits. Try hovering beside a corner region and then below it. Small pointer reversals favor the current white outline. Drag farther to switch sides, including across a blocked strip.

The outline shows where the region will land. A row matches its neighbor’s height and a column matches its width. If the remaining span needs at most 20% extra stretch, the preview fills it within the size limits. Wider openings keep the proportional fit. Between two different heights, point toward the left or right neighbor to match it. For different widths in a column, move toward the upper or lower neighbor. Crossing the midpoint switches an active preview without another pause. A bounded gap can still fill completely. Release to accept. Hold **Control** after starting the drag and through release for free positioning. Collision limits still apply.

Adding a region first uses available canvas, trying a smaller size if necessary. If no usable space remains, it shares the largest existing frame. Dragging an existing region never makes room by moving its neighbors.

## Tiling a floating arrangement

Hold **Option + Shift** and double-click anywhere in a region to **Fill Available Space**. You can also right-click the region and choose **Fill Available Space** or press **Option + Shift + F**. The region expands into the largest clear rectangle containing its entire current frame. Neighbors stay put and the usual gutters remain. Use Undo to return to the previous size.

Press **Option + T** to tile the workspace. The widest clear strip between groups becomes a divider halfway between their facing edges. Each group splits the same way until every region has a tile. A wide viewer beside a stack of smaller panels keeps that arrangement. If there is no clear strip, the solver chooses the split with the least overlap.

**Option + Shift + T** restores the remembered floating positions. Repeating **Option + T** on an already tiled workspace keeps your divider adjustments. **Option + B** resets the proportions while keeping the split structure.

The first three workspaces have examples. The other six start empty. S opens a temporary scratchpad above the current workspace. Shift + S there returns the selected region to the workspace below.

## Where the controls come from

The [Hyprland example configuration](https://github.com/hyprwm/Hyprland/blob/main/example/hyprland.lua) assigns Q to launch, R to the launcher, C to close, V to float, P to pseudotile and J to change the split. It also supplies directional focus, numbered workspaces, scratchpad controls and [mouse gestures](https://wiki.hypr.land/configuring/core/binds/devices/mouse/). Lightforest launches regions inside the app and uses the nine numbers on its rail.

The [end-4 configuration](https://github.com/end-4/dots-hyprland/blob/main/dots/.config/hypr/hyprland/keybinds.lua) adds Shift + arrow movement, Shift + wheel transfers, Tab overview, a slash shortcut guide, split adjustment keys and an independent send-without-following command. Its Q closes a window and P pins one. Lightforest keeps the upstream Q and P commands and uses Shift + P for pinning. Control stands in for a second modifier when Option is already held.

Lightforest assigns its own keys to tile all, balance, exchange split sides, open a floating picker and center a region. See [Dwindle layout](https://wiki.hypr.land/configuring/layouts/dwindle-layout/) for the underlying split model and [Hyprland dispatchers](https://wiki.hypr.land/configuring/core/dispatchers/) for the distinction between an action and a binding. Change [shortcuts.rs](shortcuts.rs) to remap the example without changing the layout model.
