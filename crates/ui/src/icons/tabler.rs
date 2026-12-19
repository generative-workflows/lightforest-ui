//! Outline paths from Tabler Icons (MIT, see assets/Tabler-LICENSE).
//! <https://github.com/tabler/tabler-icons/tree/main/icons/outline>

icon_set! {
    pub enum Tabler {
        ArrowRight("arrowRight") = outline!("M5 12l14 0 M13 18l6 -6 M13 6l6 6"),
        Book("book") = outline!(
            "M3 19a9 9 0 0 1 9 0a9 9 0 0 1 9 0 M3 6a9 9 0 0 1 9 0a9 9 0 0 1 9 0 M3 6l0 13 M12 \
            6l0 13 M21 6l0 13"
        ),
        Brush("brush") = outline!(
            "M3 21v-4a4 4 0 1 1 4 4h-4 M21 3a16 16 0 0 0 -12.8 10.2 M21 3a16 16 0 0 1 -10.2 \
            12.8 M10.6 9a9 9 0 0 1 4.4 4.4"
        ),
        Check("check") = outline!("M5 12l5 5l10 -10"),
        ChevronDown("chevronDown") = outline!("M6 9l6 6l6 -6"),
        ChevronRight("chevronRight") = outline!("M9 6l6 6l-6 6"),
        ChevronUp("chevronUp") = outline!("M6 15l6 -6l6 6"),
        Close("close") = outline!("M18 6l-12 12 M6 6l12 12"),
        Columns("columns") = outline!(
            "M4 6a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2l0 -12 \
            M12 4l0 16"
        ),
        Download("download") = outline!(
            "M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-2 M7 11l5 5l5 -5 M12 4l0 12"
        ),
        Eraser("eraser") = outline!(
            "M19 20h-10.5l-4.21 -4.3a1 1 0 0 1 0 -1.41l10 -10a1 1 0 0 1 1.41 0l5 5a1 1 0 0 1 \
            0 1.41l-9.2 9.3 M18 13.3l-6.3 -6.3"
        ),
        Error("error") = outline!("M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0 M12 9v4 M12 16v.01"),
        Exchange("exchange") = outline!("M7 10h14l-4 -4 M17 14h-14l4 4"),
        Expand("expand") = outline!("M16 4l4 0l0 4 M14 10l6 -6 M8 20l-4 0l0 -4 M4 20l6 -6"),
        Filter("filter") = outline!(
            "M4 4h16v2.172a2 2 0 0 1 -.586 1.414l-4.414 4.414v7l-6 2v-8.5l-4.48 -4.928a2 2 0 \
            0 1 -.52 -1.345v-2.227"
        ),
        Folder("folder") = outline!(
            "M3 7a2 2 0 0 1 2 -2h4l3 3h7a2 2 0 0 1 2 2v7a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2z"
        ),
        Grid("grid") = outline!(
            "M4 5a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -4 M14 \
            5a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -4 M4 \
            15a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -4 M14 \
            15a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -4"
        ),
        Info("info") = outline!("M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0 M12 9h.01 M11 12h1v4h1"),
        Loader("loader") = outline!(
            "M12 6l0 -3 M16.25 7.75l2.15 -2.15 M18 12l3 0 M16.25 16.25l2.15 2.15 M12 18l0 3 \
            M7.75 16.25l-2.15 2.15 M6 12l-3 0 M7.75 7.75l-2.15 -2.15"
        ),
        Map("map") = outline!("M3 7l6 -3l6 3l6 -3v13l-6 3l-6 -3l-6 3v-13 M9 4v13 M15 7v13"),
        Minus("minus") = outline!("M5 12l14 0"),
        More("more") = outline!(
            "M4 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0 M11 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0 M18 12a1 \
            1 0 1 0 2 0a1 1 0 1 0 -2 0"
        ),
        Mute("mute") = outline!(
            "M15 8a5 5 0 0 1 1.912 4.934m-1.377 2.602a5 5 0 0 1 -.535 .464 M17.7 5a9 9 0 0 1 \
            2.362 11.086m-1.676 2.299a9 9 0 0 1 -.686 .615 M9.069 5.054l.431 -.554a.8 .8 0 0 \
            1 1.5 .5v2m0 4v8a.8 .8 0 0 1 -1.5 .5l-3.5 -4.5h-2a1 1 0 0 1 -1 -1v-4a1 1 0 0 1 1 \
            -1h2l1.294 -1.664 M3 3l18 18"
        ),
        Note("note") = outline!(
            "M13 20l7 -7 M13 20v-6a1 1 0 0 1 1 -1h6v-7a2 2 0 0 0 -2 -2h-12a2 2 0 0 0 -2 \
            2v12a2 2 0 0 0 2 2h7"
        ),
        Pause("pause") = outline!(
            "M6 6a1 1 0 0 1 1 -1h2a1 1 0 0 1 1 1v12a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -12 M14 6a1 1 \
            0 0 1 1 -1h2a1 1 0 0 1 1 1v12a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -12"
        ),
        Pencil("pencil") = outline!(
            "M4 20h4l10.5 -10.5a2.828 2.828 0 1 0 -4 -4l-10.5 10.5v4 M13.5 6.5l4 4"
        ),
        Play("play") = outline!("M7 4v16l13 -8l-13 -8"),
        Plus("plus") = outline!("M12 5l0 14 M5 12l14 0"),
        Provider("provider") = outline!(
            "M3 21l18 0 M5 21v-14l8 -4v18 M19 21v-10l-6 -4 M9 9l0 .01 M9 12l0 .01 M9 15l0 .01 \
            M9 18l0 .01"
        ),
        Rows("rows") = outline!(
            "M4 6a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2l0 -12 \
            M4 12l16 0"
        ),
        Search("search") = outline!("M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0 M21 21l-6 -6"),
        Section("section") = outline!(
            "M8 8h8v8h-8l0 -8 M4 6a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 \
            0 0 1 -2 -2l0 -12"
        ),
        Settings("settings") = outline!(
            "M10.325 4.317c.426 -1.756 2.924 -1.756 3.35 0a1.724 1.724 0 0 0 2.573 1.066c1.543 -.94 \
            3.31 .826 2.37 2.37a1.724 1.724 0 0 0 1.065 2.572c1.756 .426 1.756 2.924 0 3.35a1.724 \
            1.724 0 0 0 -1.066 2.573c.94 1.543 -.826 3.31 -2.37 2.37a1.724 1.724 0 0 0 -2.572 1.065\
            c-.426 1.756 -2.924 1.756 -3.35 0a1.724 1.724 0 0 0 -2.573 -1.066c-1.543 .94 -3.31 -.826 \
            -2.37 -2.37a1.724 1.724 0 0 0 -1.065 -2.572c-1.756 -.426 -1.756 -2.924 0 -3.35a1.724 \
            1.724 0 0 0 1.066 -2.573c-.94 -1.543 .826 -3.31 2.37 -2.37c1 .608 2.296 .07 2.572 -1.065 \
            M9 12a3 3 0 1 0 6 0a3 3 0 0 0 -6 0"
        ),
        Sort("sort") = outline!("M3 9l4 -4l4 4m-4 -4v14 M21 15l-4 4l-4 -4m4 4v-14"),
        Stack("stack") = outline!("M12 4l-8 4l8 4l8 -4l-8 -4 M4 12l8 4l8 -4 M4 16l8 4l8 -4"),
        Title("title") = outline!(
            "M3 7v-2h13v2 M10 5v14 M12 19h-4 M15 13v-1h6v1 M18 12v7 M17 19h2"
        ),
        Trash("trash") = outline!(
            "M4 7l16 0 M10 11l0 6 M14 11l0 6 M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2 -2l1 -12 \
            M9 7v-3a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v3"
        ),
        Volume("volume") = outline!(
            "M15 8a5 5 0 0 1 0 8 M17.7 5a9 9 0 0 1 0 14 M6 15h-2a1 1 0 0 1 -1 -1v-4a1 1 0 0 1 \
            1 -1h2l3.5 -4.5a.8 .8 0 0 1 1.5 .5v14a.8 .8 0 0 1 -1.5 .5l-3.5 -4.5"
        ),
        Warning("warning") = outline!(
            "M12 9v4 M10.363 3.591l-8.106 13.534a1.914 1.914 0 0 0 1.636 2.871h16.214a1.914 \
            1.914 0 0 0 1.636 -2.87l-8.106 -13.536a1.914 1.914 0 0 0 -3.274 0 M12 16h.01"
        ),
    }
}
