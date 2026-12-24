//! Searchable examples in the component Workbench.

pub struct Story {
    pub name: &'static str,
    pub family: &'static str,
    pub api: &'static str,
    pub hint: &'static str,
    pub piece: Piece,
}

impl Story {
    pub fn matches(&self, query: &str) -> bool {
        let words = format!("{} {} {}", self.name, self.api, self.family).to_lowercase();
        query.split_whitespace().all(|word| words.contains(word))
    }
}

macro_rules! catalogue {
    ($($family:literal $icon:literal { $($piece:ident $api:literal $hint:literal),+ $(,)? })+) => {
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub enum Piece { $($($piece,)+)+ }
        pub const FAMILIES: &[(&str,&str)] = &[$(($family,$icon),)+];
        pub const STORIES: &[Story] = &[$($(Story {
            name: stringify!($piece), family: $family, piece: Piece::$piece,
            api: $api, hint: $hint,
        },)+)+];
    };
}

catalogue! {
    "Controls" "rows" {
        Knob "Theme::knob" "Drag up or right to raise the gain. Hold Shift for precision or Control to snap.",
        NumericCell "Theme::number_cell" "Compare the inline fill and the inspector fill for the same input value.",
        Slider "Theme::slider" "Drag across the field. Press Escape mid-drag to restore the starting value.",
        NumberField "NumberField" "Drag to adjust, use the arrow keys or double-click and enter 100 / 4.",
        Button "Theme::action" "Click to count presses. Release outside the button to cancel.",
        Switch "Theme::toggle" "Toggle the signal path. The thumb position reflects the current state.",
        Checkbox "Theme::checkbox" "Click the label or the box to lock the setting.",
        Tabs "Theme::choices" "Switch between three views. The underline follows the active tab.",
        Segments "Theme::choice" "Choose a single editing mode from the strip.",
        Select "Theme::select" "Choose the interpolation method from the dropdown.",
        Progress "Theme::progress" "Move the input slider to set the completion fraction.",
        Toolbar "Theme::toolbar" "Use the three tools to change the current selection.",
        Icon "theme::GLYPHS" "Select any named glyph to inspect it at a larger size.",
        Text "Theme::text" "Compare type styles and resize to see the title truncate.",
        TextField "Theme::text_field" "Type, select, copy or paste a single line of text.",
        TextArea "Theme::text_area" "Enter a multiline note and try the text editor’s undo.",
        Tooltip "Tooltip" "Hover the button to inspect its tooltip.",
        Popover "menu::popover" "Open the floating controls and adjust the value. Click outside to dismiss.",
        Menu "menu::keyed_menu" "Open the menu, then choose an action or click outside to cancel.",
        History "History::edit" "Drag the slider, then undo and redo. Each completed drag is one edit.",
        NameField "Theme::name_field" "Double-click to rename. Enter or blur saves the name. Escape cancels.",
        EditScope "scope::EditScope" "The knob and slider edit one value. Drag either, then undo.",
        InputScope "scope::InputScope" "Click the counter and press Up or Down. Switch the step locally.",
        FrameScope "scope::FrameScope" "Pause the upper display. Both share a frame budget and the lower keeps updating.",
    }
    "Layout" "columns" {
        Row "layout::row" "Change the gap between the three children.",
        Column "layout::column" "Change the vertical spacing between children.",
        Grid "layout::Grid" "Compare content-sized columns with the alternate compact layout.",
        MovableGrid "Theme::movable_grid" "Drag between cells. Switch to swatches to check the order.",
        Cached "layout::Cached::observe" "Change the signal with the slider. The counter updates independently of the drawing.",
        Flow "layout::flow" "Change the number of columns without replacing the children.",
        AutoFit "layout::auto_fit" "Change preview width to fit as many columns as possible.",
        Rule "layout::rule" "Change the preview width to inspect a one-pixel divider.",
        Scroll "layout::scroll · Theme::scrollbar" "Scroll the bounded content independently of the component list.",
        ControlField "Theme::field" "Change the width and drag the value in the field.",
        ControlGroup "Theme::group" "Collapse and expand the group. Its child keeps the value you set.",
        PanelRows "Theme::panel_rows" "Toggle between compact fields and inline rows.",
        Sidebar "Theme::sidebar" "Resize the preview above its top border, close the library and open it again.",
    }
    "Navigation" "folder" {
        Item "Theme::item" "Select a row. The choice remains active after the pointer leaves.",
        List "navigation::List" "Select channels with the mouse or arrows. Delete removes the selection.",
        VirtualRows "navigation::virtual_rows" "Jump to the end of 10,000 rows, then scroll back to inspect individual channels.",
        ChevronMenu "Tree::render_with" "Open nested folders. The plus action selects a leaf without toggling its parent.",
        FileTree "navigation::FileIndex::tree" "Search nested paths and double-click a file to activate its full path.",
        Navigation "Theme::navigation" "Drag icons vertically to reorder. Click to toggle the drawer or resize it at its edge.",
        Search "menu::search" "Type glas or a partial word to narrow the results.",
        NavigationSection "Theme::navigation_section" "Choose an instrument from the titled section.",
        NavigationFooter "Theme::navigation_footer" "Drag above the preview to resize it. Escape cancels.",
        CatalogPanel "Theme::catalog_panel" "Filter the sound catalogue and click a match to preview it.",
        ChevronBranch "Theme::chevron_branch" "Collapse the branch, or add a new take with the independent plus action.",
        TaskManager "Theme::task_manager" "Scrub the render progress or cancel a queued or running task.",
        FileBrowser "navigation::FilePicker" "Select one or many files, a folder or a save name. Choose displays the request without writing to disk.",
    }
    "Color and signals" "waveform" {
        ColorWheel "ColorWheel::render" "Drag the selector to change hue and saturation.",
        ColorPicker "ColorWheel::picker" "Drag hue and brightness or double-click the hex value to replace it.",
        ColorRamp "mapping::Points::ramp" "Click to insert a stop. Drag, remove, or double-click its hex color to edit.",
        CurveMapping "mapping::Points::curve" "Add and drag points along a 120-frame curve. Press Escape to cancel a move.",
        PointHandle "mapping::point_handle" "Drag the handle in two dimensions to inspect normalized coordinates.",
        LevelMeter "plot::level" "Set the signal level and inspect its peak mark.",
        Spectrum "plot::spectra" "Scroll to zoom, drag to pan. The slider moves the frequency bands.",
        Scope "plot::scope" "Scroll to zoom, drag to pan. The slider changes the frequency.",
        TextOverlay "Theme::text_overlay" "Move across the simulated price history. The marker, closing price and volume snap to the same day.",
        RunOverlay "Theme::overlays · Theme::run_overlay" "Run switches between two local stills. Move across the image to inspect its position above the filename.",
        Plot2D "Theme::plot_axes" "Scroll to zoom, drag to pan. The slider shifts the second series.",
        Plot3D "OrbitCamera::controls" "Drag to rotate, scroll to zoom, Option/Alt-drag to pan. The slider changes the radius.",
    }
    "Graph" "node" {
        Canvas "graph::Scene + paint_connections" "Drag between ports. Shift-drag to select. Right-click for commands. Scroll to zoom.",
        Placed "graph::Scene::viewport" "Pan or scroll to zoom across 1,000 objects, or switch to moving one object.",
        Node "node::NodeFrame" "Select the node to inspect the frame and resize mark.",
        NodeAction "node::action" "Click the header action to switch between the add and remove icons.",
        NodeHeader "node::header" "Use the header action to toggle the node title.",
        NodeSection "Theme::node_section" "Collapse the input fields with the header. The action stays available.",
        Port "graph::paint_port" "Adjust zoom to inspect the connected and unconnected port plates.",
        Wires "graph::paint_connections" "Move the destination vertically. Inspect both wire endpoints.",
        Annotation "node::Annotation" "Switch between a section, title and note.",
        Marker "node::draggable_marker" "Move the marker or change its polarity. Escape cancels a drag.",
        NodeField "Theme::control_field" "Edit the number in a single zoomable node row.",
        Mark "Theme::mark" "Click the status symbol to cycle through diagnostics.",
        Preview "node::preview" "Switch preview size, then narrow the available space.",
        Readout "Theme::readout" "Scrub a value displayed with a trailing icon.",
        Summary "Theme::summary" "Change the frame count and inspect the grouped totals.",
    }
    "Media" "picture" {
        DragSource "DragSource · Media library" "Drag a file onto the viewer or timeline. Click a file to preview it. Escape cancels a drag.",
        DropTarget "DropTarget · Compare" "Drop a file on either side of the wipe, or onto the timeline. Drag inside the viewer to move the divider.",
        ModelViewer "ModelView::viewport · 3D" "Drag to orbit, scroll to zoom and click an axis to snap or flip. Open or drop a GLB, FBX or OBJ file.",
        PictureSurface "Theme::picture_surface" "Switch between fitting and cropping the picture.",
        PanelStrip "Theme::panel_strip" "Select a picture or scroll horizontally.",
        TimingIndicator "Theme::timing_indicator" "Scrub the elapsed fraction.",
        MediaPreview "media::viewer" "Switch among a decoded frame, empty, loading and error states.",
        Stage "media::Stage::interactive" "Scroll to zoom at the pointer, drag to pan, or fit the image.",
        MediaCompare "media::compare" "Drag anywhere on the picture to wipe, or choose Split to compare the shots side by side.",
        MediaTransport "media::transport" "Play the bundled animation and drag the playhead.",
        MediaPlayhead "media::seek_bar" "Drag the seek position or click to jump.",
        Clock "Theme::clock" "Scrub the elapsed time display.",
        Waveform "media::waveform" "Drag to seek, scroll to zoom and Option/Alt-drag to pan.",
        Media "Theme::media" "Inspect a decoded frame with an overlay. Scrub to change frames.",
        Expanded "Theme::expanded" "Close the full preview and reopen it from the thumbnail.",
        Choice "Theme::media_choice" "Select a point or remove it with the adjacent action.",
        Placer "media::Stage::placer" "Click or drag on the image. The marker follows image coordinates when resized.",
        MuteButton "Theme::mute_button" "Toggle the mute request. The example movie is silent.",
        PlayButton "Theme::play_button" "Start and stop the local clock.",
        StageGrip "media::Stage::grip" "Drag the magnified preview to pan. Escape cancels.",
        VideoPlayer "media::Player" "Compare Center and Rail on a decoded animation. Play, scrub and toggle mute.",
    }
    "Timeline" "film" {
        TimelineRuler "timeline::ruler" "Click or drag along the frame scale to seek.",
        TimelinePlayhead "timeline::playhead" "Drag on the ruler to move the line across the track.",
        TrackLane "timeline::track" "Compare grid subdivisions. TrackTimeline shows a synchronized scrollable stack.",
        ClipBlock "timeline::editable_clip" "Move, trim or Option-drag to slip. Set fades below the clip. The edges always trim.",
        KeyLane "timeline::key_lane" "Move a key in time and value. Press Escape to cancel.",
        ClipWaveform "timeline::clip_waveform" "Adjust the amplitude of the Pulse 01 recording.",
        Timecode "Theme::timecode" "Scrub the time display at 24 fps.",
        RulerUnits "Theme::ruler_units" "Switch the ruler between frames and seconds.",
        ClipStack "timeline::clip_stack" "Scrub two overlapping sources. Watch the upper clip fade in and out.",
        TimeScale "timeline::time_scale" "Compare frame ticks with seconds at 24 fps.",
        PlaybackRange "timeline::playback_range" "Drag the in and out marks. The range stays at least one frame wide.",
        FrameField "timeline::frame_field" "Scrub the frame number or double-click to enter a frame.",
        InOutReadout "Theme::in_out_readout" "Change the loop points and switch between frames and seconds.",
        PlaybackControls "Theme::playback_controls" "Jump to a boundary, step by one frame or play at 24 fps.",
        PlaybackMode "Theme::playback_mode" "Choose Once or Loop, then play through the end.",
        TrackTimeline "timeline::TrackTimeline" "Drag to move or trim. Option slips. Shift skips snap. Choose Range for fades. Scroll the ruler to zoom.",
        ClipFilmstrip "timeline::clip_filmstrip" "Drag the slider to sample different parts of the animation.",
        TrackHeader "Theme::track_header" "Select a track or toggle its mute state.",
    }
    "Workspace" "stack" {
        Gutter "region::gutter" "Drag the space between the two panes. Escape restores the starting split.",
        View "region::View" "A single view fills its region by default. Drag the slider to adjust its value.",
        Region "region::workspace" "Drag the gutter to resize. Bass and Drums share a region, so you can switch tabs. Both regions stay in place.",
        Workspace "region::restore_layout" "Save the workspace, resize the bottom dock or move a tab, then restore.",
        KeyedView "View::keyed" "Save the layout, switch Preview tabs and rename the second. Restore keeps each edit and the new title.",
        RegionActions "Theme::region_actions" "Use the dock actions to change the visible channel.",
        RegionTab "Theme::region_tab" "Compare a tab strip, vertical rail and tabless region.",
    }
    "Data" "columns" {
        Table "navigation::Table" "Sort by shot or progress. Select a shot and reverse the order to follow it by its key.",
        VariableRows "navigation::variable_rows" "Expand an entry to inspect its details. Jump to the first or last of 10,000 entries or drag the scrollbar.",
        Sparkbars "plot::sparkbars" "Compare the peaks across all three channels. Choose a shorter window to see individual bars.",
        Sparkline "plot::sparkline" "Compare recent measurements in a small space. Switch the time window to examine the latest samples.",
    }
}
