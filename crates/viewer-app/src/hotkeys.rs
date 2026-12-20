/// Single source of truth for all viewer hotkeys, used by both keyboard dispatch
/// and the `?` / `F1` Hotkeys glass overlay.
#[derive(Debug, Clone, Copy)]
pub struct HotkeyBinding {
    pub category: &'static str,
    pub keys: &'static str,
    pub description: &'static str,
}

pub const HOTKEY_BINDINGS: &[HotkeyBinding] = &[
    HotkeyBinding {
        category: "Navigation",
        keys: "Left / Right",
        description: "Previous / Next image in folder",
    },
    HotkeyBinding {
        category: "Navigation",
        keys: "Home / End",
        description: "Jump to first / last image",
    },
    HotkeyBinding {
        category: "Navigation",
        keys: "R",
        description: "Jump to random image",
    },
    HotkeyBinding {
        category: "Navigation",
        keys: "O / Ctrl+O",
        description: "Open image file",
    },
    HotkeyBinding {
        category: "View & Zoom",
        keys: "Wheel / + / -",
        description: "Zoom smoothly toward cursor",
    },
    HotkeyBinding {
        category: "View & Zoom",
        keys: "0 / F0 / Dbl-Click",
        description: "Fit image to window",
    },
    HotkeyBinding {
        category: "View & Zoom",
        keys: "1",
        description: "Actual pixels (1:1 zoom)",
    },
    HotkeyBinding {
        category: "View & Zoom",
        keys: "2",
        description: "Fill window viewport",
    },
    HotkeyBinding {
        category: "Transform",
        keys: "[ / ]",
        description: "Rotate 90° CCW / CW (non-destructive)",
    },
    HotkeyBinding {
        category: "Transform",
        keys: "H / V",
        description: "Flip horizontal / vertical",
    },
    HotkeyBinding {
        category: "Transform",
        keys: "Ctrl+Z / Ctrl+Y",
        description: "Undo / Redo image edits",
    },
    HotkeyBinding {
        category: "Transform",
        keys: "E",
        description: "Quick crop & rotate export copy",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "Ctrl+C / Ctrl+V",
        description: "Copy image / paste image from clipboard",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "Ctrl+Shift+C",
        description: "Copy full file path",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "Ctrl+S / Ctrl+W",
        description: "Save copy / close current image",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "Ctrl+Shift+S",
        description: "Resize & convert / compress copy",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "A / D",
        description: "Color grading panel / annotate & privacy blur",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "P",
        description: "Toggle Favorite / Pick flag on current image",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "F2",
        description: "Rename current file",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "Delete",
        description: "Move file safely to Recycle Bin",
    },
    HotkeyBinding {
        category: "Actions",
        keys: "Ctrl+E",
        description: "Reveal file in Windows Explorer",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "I",
        description: "Toggle Inspector & Histogram drawer",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "K",
        description: "Toggle Eyedropper color picker & pixel loupe",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "G / M",
        description: "Folder Grid Gallery / Split Before-After Compare",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "F5 / Ctrl+T",
        description: "Slideshow / Pin window Always on Top",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "B",
        description: "Toggle bottom filmstrip",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "T",
        description: "Cycle transparent PNG backdrop",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "S / ,",
        description: "Open Settings panel",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "F / F11",
        description: "Toggle Fullscreen mode",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "? / F1",
        description: "Toggle this Hotkeys overlay",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "Space",
        description: "Pause / resume GIF or WebP animation",
    },
    HotkeyBinding {
        category: "Interface",
        keys: "Esc",
        description: "Close modal / exit fullscreen",
    },
];
