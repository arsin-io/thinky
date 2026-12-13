# Tangere for Thinky

Source: https://github.com/ftonneau/tangere-terminal/blob/main/install/install.md#static-installation

The foreground and all sixteen ANSI entries (indices 0–15) are exact upstream Tangere values, not OKLCH reconstructions. The palette background is overridden to #FFFFFF (light) or #000000 (dark). The application shell is neutral #F8F8F8 (light) or #141414 (dark); the dark shell must not use upstream blue-gray. ANSI 15 remains unchanged as palette data, not an automatic UI background.

The `ui` section assigns Thinky-specific semantic roles. Its neutral chrome surfaces are deliberate additions; do not tint them blue-gray or introduce another accent palette. Bind UI to these roles from a centralized theme. The files are authoritative; if duplicated in Rust, use a clear check to prevent drift. Follow system appearance by default. No runtime theme editor.
