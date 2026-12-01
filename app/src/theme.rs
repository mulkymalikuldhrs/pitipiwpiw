//! Token tampilan PITIPIWPIW. Kontrak visual: docs/design.md.
//! Satu aksen, tanpa gradient, tanpa emoji; gerak hanya untuk feedback.
#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub bg: &'static str,
    pub fg: &'static str,
    pub muted: &'static str,
    pub surface: &'static str,
    pub border: &'static str,
    pub accent: &'static str,
    pub success: &'static str,
    pub warning: &'static str,
    pub error: &'static str,
}

pub const DARK_WARM_MONO: Theme = Theme {
    bg: "#101014",
    fg: "#e8e8ec",
    muted: "#9a9aa4",
    surface: "#17171d",
    border: "#2a2a33",
    accent: "#d97706",
    success: "#22c55e",
    warning: "#eab308",
    error: "#ef4444",
};

pub fn css_vars(t: &Theme) -> String {
    format!(
        ":root {{ --bg:{bg}; --fg:{fg}; --muted:{muted}; --surface:{surface}; \
         --border:{border}; --accent:{accent}; --success:{success}; \
         --warning:{warning}; --error:{error}; }}",
        bg = t.bg,
        fg = t.fg,
        muted = t.muted,
        surface = t.surface,
        border = t.border,
        accent = t.accent,
        success = t.success,
        warning = t.warning,
        error = t.error,
    )
}

pub fn base_style(t: &Theme) -> String {
    format!(
        "background:{};color:{};font:14px system-ui,sans-serif;padding:24px;height:100vh;box-sizing:border-box;overflow-y:auto;",
        t.bg, t.fg
    )
}
