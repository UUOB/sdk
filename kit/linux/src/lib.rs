//! What every UUOB app's Linux window shares, as `ui/Gate.svelte` and
//! friends are for the web version: the connect screen (until the app is
//! connected to UUOB), the "waiting for UUOB" note, UUOB's logo and the
//! update button. Any app can use it; nothing in it is about one app.
//!
//! ```ignore
//! let gate = Gate::new(info, client.clone(), move || show_the_app());
//! window.set_content(Some(gate.widget()));
//! gate.set_content(&my_app_widget);
//! ```

use std::f64::consts::PI;
use std::rc::Rc;

use relm4::adw::prelude::*;
use relm4::{adw, gtk};
// The connect screen, the update button, Settings and the time field need
// the client (feature `client`, on by default). The rest is UI only, for UUOB itself.
#[cfg(feature = "client")]
mod gate;
mod scaffold;
mod shortcuts;
#[cfg(feature = "client")]
pub use gate::*;
pub use scaffold::*;
pub use shortcuts::*;

/// Who the app is, for its connect screen.
#[derive(Clone)]
pub struct AppInfo {
    pub id: String,
    pub name: String,
    /// What the app keeps, as in "your photos".
    pub noun: String,
    /// A symbolic icon name for the app's tile.
    pub icon: String,
    /// One of the calendar colours (`blue`, `orange`, …).
    pub color: String,
    pub version: String,
}

/// The calendar colours every app shares (tokens.css), as RGB.
pub fn color(name: &str) -> (f64, f64, f64) {
    // The light or dark value, as the theme is now (drawing reads it each time).
    let dark = adw::StyleManager::default().is_dark();
    let hex = match (name, dark) {
        ("red", true) => 0xFF453A,
        ("red", false) => 0xFF3B30,
        ("orange", true) => 0xFF9F0A,
        ("orange", false) => 0xFF9500,
        ("yellow", true) => 0xFFD60A,
        ("yellow", false) => 0xFFCC00,
        ("green", true) => 0x30D158,
        ("green", false) => 0x34C759,
        ("teal", true) => 0x40C8E0,
        ("teal", false) => 0x30B0C7,
        ("purple", true) => 0xBF5AF2,
        ("purple", false) => 0xAF52DE,
        ("pink", true) => 0xFF375F,
        ("pink", false) => 0xFF2D55,
        (_, true) => 0x0A84FF,
        (_, false) => 0x007AFF,
    };
    (((hex >> 16) & 255) as f64 / 255.0, ((hex >> 8) & 255) as f64 / 255.0, (hex & 255) as f64 / 255.0)
}

fn css_text() -> &'static str {
    ".uuob-gate { padding: 32px 20px; }
         .uuob-gate .title-1 { margin-top: 28px; }
         .uuob-lead { margin-top: 12px; }
         .uuob-note { padding: 12px 20px; border-radius: 999px; background: @dialog_bg_color; border: 1px solid alpha(@window_fg_color, 0.14); box-shadow: 0 8px 28px rgba(0,0,0,0.25); margin: 24px; font-size: $TEXT; font-weight: 500; }
         .uuob-note.warning { color: @warning_color; }
         .uuob-dot { min-width: 8px; min-height: 8px; border-radius: 4px; background: @success_color; }
         .uuob-code { font-size: 18px; }
         .uuob-segmented button { min-width: 68px; }"
}

/// The sizes every app shares (P28, the middle between the first sizes and
/// P24's dense ones): px at 1x. The kit's CSS writes them as `$NAME` (e.g.
/// `font-size: $TEXT;`); an app's own CSS can too, through [`tokens`]. Use
/// the numbers in code (an icon's size, a box's spacing).
pub mod size {
    /// Body text, and a sidebar row's name.
    pub const TEXT: i32 = 14;
    /// Second lines, counts, section labels.
    pub const SECONDARY: i32 = 12;
    /// A page's title, and in a narrow window.
    pub const TITLE: i32 = 30;
    pub const TITLE_NARROW: i32 = 24;
    /// A sheet's title.
    pub const SHEET_TITLE: i32 = 20;
    /// A row of the sidebar: its pitch.
    pub const ROW: i32 = 34;
    /// Buttons, the segmented control, fields, an icon button's target.
    pub const CONTROL: i32 = 32;
    pub const CONTROL_SM: i32 = 28;
    /// A control on the header row (the toggle, the page's actions).
    pub const TOP_CONTROL: i32 = 33;
    /// An icon in a button or a row.
    pub const GLYPH: i32 = 18;
    /// A sidebar row's tile (a list's colour).
    pub const SIDE_TILE: i32 = 24;
    /// A tile row's tile (a device, an app).
    pub const TILE: i32 = 32;
    /// The header row at the window's top: the sidebar toggle, the page's
    /// actions and the window's buttons, the controls centred in it.
    pub const HEADER: i32 = 52;
    /// The page's title row starts this far under it.
    pub const UNDER_HEADER: i32 = 16;
    /// A header-row control's top: centred, rounded down as GTK centres it (9 of the 19 spare).
    pub const TOP_INSET: i32 = (HEADER - TOP_CONTROL) / 2;
    /// The first sidebar row starts this far under it: 24 under the toggle's foot (P27).
    pub const SIDEBAR_TOP: i32 = 24 - (HEADER - TOP_CONTROL - TOP_INSET);
    /// A page's sides (16 in a narrow window).
    pub const SIDE: i32 = 24;
    pub const SIDE_NARROW: i32 = 16;
    /// The spacing scale: 28, 24, 20, 16, 12, 8 (from 32, 28, 22, 18, 12, 8).
    pub const SPACE: [i32; 6] = [28, 24, 20, 16, 12, 8];
}

/// `css` with the kit's `$NAME` sizes (see [`size`]) filled in, for an app's own styles.
pub fn tokens(css: &str) -> String {
    let mut all = [
        ("TITLE_NARROW", size::TITLE_NARROW),
        ("SHEET_TITLE", size::SHEET_TITLE),
        ("UNDER_HEADER", size::UNDER_HEADER),
        ("SIDEBAR_TOP", size::SIDEBAR_TOP),
        ("TOP_CONTROL", size::TOP_CONTROL),
        ("CONTROL_SM", size::CONTROL_SM),
        ("SIDE_NARROW", size::SIDE_NARROW),
        ("SIDE_TILE", size::SIDE_TILE),
        ("SECONDARY", size::SECONDARY),
        ("CONTROL", size::CONTROL),
        ("HEADER", size::HEADER),
        ("TITLE", size::TITLE),
        ("GLYPH", size::GLYPH),
        ("TEXT", size::TEXT),
        ("TILE", size::TILE),
        ("SIDE", size::SIDE),
        ("ROW", size::ROW),
    ];
    // Longest first, so $TITLE never eats $TITLE_NARROW.
    all.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    let mut out = css.to_string();
    for (name, v) in all {
        out = out.replace(&format!("${name}"), &format!("{v}px"));
    }
    out
}

/// The calendar colours, in the order things take them.
pub const COLORS: [&str; 8] = ["blue", "red", "orange", "yellow", "green", "teal", "purple", "pink"];

/// The priority of the kit's styles, and of an app's own: over the user's
/// `~/.config/gtk-4.0/gtk.css`. A compact desktop sets sizes there for every
/// button, row and header bar; half of them over ours made the spacing uneven.
pub const PRIORITY: u32 = gtk::STYLE_PROVIDER_PRIORITY_USER + 1;

/// The styles the kit's widgets use; call once. Also gives Libadwaita UUOB's
/// own colours (ui/tokens.css), light and dark, and the web version's
/// building blocks as classes: `btn` (`primary`, `danger`, `ghost`, `lg`, `sm`),
/// `field`, `segmented`, `section-label`, `large-title`, `sheet-title`, the
/// popover menu (`web-menu-pop` with `web-menu-item` buttons), `switch` and `check`.
pub fn style() {
    let display = gtk::gdk::Display::default().expect("display");
    let base = gtk::CssProvider::new();
    let mut colors = String::new();
    for name in COLORS {
        let (r, g, b) = color(name);
        let rgb = format!("rgb({},{},{})", (r * 255.0).round() as u8, (g * 255.0).round() as u8, (b * 255.0).round() as u8);
        // The palette's colour, light or dark as the theme is (see LIGHT and DARK).
        let _ = rgb;
        colors.push_str(&format!(".uuob-c-{name} {{ background: @uuob_{name}; color: white; }} .uuob-fg-{name} {{ color: @uuob_{name}; }}\n"));
        // A page tinted with `set_tint`.
        colors.push_str(&format!(".uuob-tint-{name} button.plus-btn, .uuob-tint-{name} button.btn.primary {{ background: @uuob_{name}; }} .uuob-tint-{name} .uuob-tint-fg {{ color: @uuob_{name}_text; }}\n"));
        // Text in the colour (≥ 4.5:1 in every look), and a badge in it.
        colors.push_str(&format!(".uuob-text-{name} {{ color: @uuob_{name}_text; }} .tag.tag-{name} {{ color: @uuob_{name}_text; background: alpha(@uuob_{name}, 0.1); }}\n"));
    }
    base.load_from_string(&tokens(&format!("{}{colors}{}{}", css_text(), WEB_CSS, scaffold::CSS)));
    gtk::style_context_add_provider_for_display(&display, &base, PRIORITY);
    // The palette follows light and dark mode, and the look the user chose.
    let palette = gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(&display, &palette, PRIORITY);
    PALETTE.with(|p| *p.borrow_mut() = Some(palette));
    adw::StyleManager::default().connect_dark_notify(|_| load_palette());
    set_appearance(&APPEARANCE.with(|a| a.borrow().clone()));
}

thread_local! {
    static PALETTE: std::cell::RefCell<Option<gtk::CssProvider>> = const { std::cell::RefCell::new(None) };
    static APPEARANCE: std::cell::RefCell<String> = std::cell::RefCell::new("system".into());
}

fn load_palette() {
    let dark = adw::StyleManager::default().is_dark();
    let oled = APPEARANCE.with(|a| *a.borrow() == "oled");
    PALETTE.with(|p| {
        if let Some(p) = &*p.borrow() {
            p.load_from_string(if !dark { LIGHT } else if oled { OLED } else { DARK });
        }
    });
}

/// How the apps look, as the user chose in Settings (kept in UUOB, for this
/// device): "system" (light or dark as the desktop is), "light", "dark" (a
/// soft dark grey) or "oled" (dark on true black). `UUOB_APPEARANCE` in the
/// environment wins (for screenshots).
pub fn set_appearance(choice: &str) {
    let env = std::env::var("UUOB_APPEARANCE").ok();
    let c = env.as_deref().unwrap_or(choice);
    let c = if ["system", "light", "dark", "oled"].contains(&c) { c } else { "system" };
    APPEARANCE.with(|a| *a.borrow_mut() = c.to_string());
    // Before style() there is no display yet: style() applies it.
    if PALETTE.with(|p| p.borrow().is_none()) {
        return;
    }
    adw::StyleManager::default().set_color_scheme(match c {
        "light" => adw::ColorScheme::ForceLight,
        "dark" | "oled" => adw::ColorScheme::ForceDark,
        _ => adw::ColorScheme::Default,
    });
    load_palette();
}

/// The look chosen with `set_appearance`.
pub fn appearance() -> String {
    APPEARANCE.with(|a| a.borrow().clone())
}

const LIGHT: &str = "
@define-color card_fg_color rgba(0,0,6,0.8); @define-color popover_fg_color rgba(0,0,6,0.8); @define-color dialog_fg_color rgba(0,0,6,0.8);
@define-color window_bg_color #f5f5f7; @define-color window_fg_color #1d1d1f;
@define-color view_bg_color #ffffff; @define-color view_fg_color #1d1d1f;
@define-color card_bg_color #ffffff; @define-color headerbar_bg_color #f5f5f7; @define-color headerbar_fg_color #1d1d1f;
@define-color sidebar_bg_color #ffffff; @define-color sidebar_fg_color #1d1d1f;
@define-color popover_bg_color #ffffff; @define-color dialog_bg_color #ffffff;
@define-color accent_bg_color #007aff; @define-color accent_color #0066d6; @define-color accent_fg_color #ffffff;
@define-color destructive_bg_color #ff3b30; @define-color destructive_color #ff3b30; @define-color success_color #34c759; @define-color error_color #ff3b30;
@define-color uuob_blue #007aff; @define-color uuob_red #ff3b30; @define-color uuob_orange #ff9500; @define-color uuob_yellow #ffcc00; @define-color uuob_green #34c759; @define-color uuob_teal #30b0c7; @define-color uuob_purple #af52de; @define-color uuob_pink #ff2d55;
@define-color uuob_surface2 #f0f0f3; @define-color uuob_line rgba(0,0,0,0.11); @define-color uuob_text2 rgba(29,29,31,0.72); @define-color uuob_text3 rgba(29,29,31,0.63);
@define-color uuob_rail #ececf0;
@define-color uuob_accent #007aff;
@define-color uuob_red_text #d70015; @define-color uuob_blue_text #0066d6; @define-color uuob_orange_text #c93400; @define-color uuob_yellow_text #8a6b00; @define-color uuob_green_text #1e7b34; @define-color uuob_teal_text #0e7490; @define-color uuob_purple_text #8e3fc0; @define-color uuob_pink_text #d30f45;
@define-color uuob_seg_on #ffffff; @define-color uuob_switch_off rgba(0,0,0,0.431);
";

// Dark: a soft grey, and text a little less bright, so it is gentler on the eyes.
const DARK: &str = "
@define-color card_fg_color #ffffff; @define-color popover_fg_color #ffffff; @define-color dialog_fg_color #ffffff;
@define-color window_bg_color #1c1c1e; @define-color window_fg_color #e8e8eb;
@define-color view_bg_color #252528; @define-color view_fg_color #e8e8eb;
@define-color card_bg_color #2b2b2e; @define-color headerbar_bg_color #1c1c1e; @define-color headerbar_fg_color #e8e8eb;
@define-color sidebar_bg_color #252528; @define-color sidebar_fg_color #e8e8eb;
@define-color popover_bg_color #36363a; @define-color dialog_bg_color #252528;
@define-color accent_bg_color #0a84ff; @define-color accent_color #5aa5ff; @define-color accent_fg_color #ffffff;
@define-color destructive_bg_color #ff453a; @define-color destructive_color #ff453a; @define-color success_color #30d158; @define-color error_color #ff453a;
@define-color uuob_blue #0a84ff; @define-color uuob_red #ff453a; @define-color uuob_orange #ff9f0a; @define-color uuob_yellow #ffd60a; @define-color uuob_green #30d158; @define-color uuob_teal #40c8e0; @define-color uuob_purple #bf5af2; @define-color uuob_pink #ff375f;
@define-color uuob_surface2 #36363a; @define-color uuob_line rgba(255,255,255,0.11); @define-color uuob_text2 rgba(232,232,235,0.74); @define-color uuob_text3 rgba(232,232,235,0.6);
@define-color uuob_rail #212124;
@define-color uuob_accent #0a84ff;
@define-color uuob_red_text #ff776c; @define-color uuob_blue_text #5aa5ff; @define-color uuob_orange_text #ff9f0a; @define-color uuob_yellow_text #ffd60a; @define-color uuob_green_text #30d158; @define-color uuob_teal_text #40c8e0; @define-color uuob_purple_text #d187f2; @define-color uuob_pink_text #ff6e8b;
@define-color uuob_seg_on #5a5a5e; @define-color uuob_switch_off rgba(255,255,255,0.361);
";

// OLED: true black, with near-black cards.
const OLED: &str = "
@define-color card_fg_color #ffffff; @define-color popover_fg_color #ffffff; @define-color dialog_fg_color #ffffff;
@define-color window_bg_color #000000; @define-color window_fg_color #f5f5f7;
@define-color view_bg_color #0c0c0e; @define-color view_fg_color #f5f5f7;
@define-color card_bg_color #111113; @define-color headerbar_bg_color #000000; @define-color headerbar_fg_color #f5f5f7;
@define-color sidebar_bg_color #0c0c0e; @define-color sidebar_fg_color #f5f5f7;
@define-color popover_bg_color #1a1a1d; @define-color dialog_bg_color #0c0c0e;
@define-color accent_bg_color #0a84ff; @define-color accent_color #5aa5ff; @define-color accent_fg_color #ffffff;
@define-color destructive_bg_color #ff453a; @define-color destructive_color #ff453a; @define-color success_color #30d158; @define-color error_color #ff453a;
@define-color uuob_blue #0a84ff; @define-color uuob_red #ff453a; @define-color uuob_orange #ff9f0a; @define-color uuob_yellow #ffd60a; @define-color uuob_green #30d158; @define-color uuob_teal #40c8e0; @define-color uuob_purple #bf5af2; @define-color uuob_pink #ff375f;
@define-color uuob_surface2 #1a1a1d; @define-color uuob_line rgba(255,255,255,0.11); @define-color uuob_text2 rgba(245,245,247,0.62); @define-color uuob_text3 rgba(245,245,247,0.5);
@define-color uuob_rail #050506;
@define-color uuob_accent #0a84ff;
@define-color uuob_red_text #ff776c; @define-color uuob_blue_text #5aa5ff; @define-color uuob_orange_text #ff9f0a; @define-color uuob_yellow_text #ffd60a; @define-color uuob_green_text #30d158; @define-color uuob_teal_text #40c8e0; @define-color uuob_purple_text #d187f2; @define-color uuob_pink_text #ff6e8b;
@define-color uuob_seg_on #2c2c2e; @define-color uuob_switch_off rgba(255,255,255,0.361);
";

/// The web version's elements (ui/tokens.css), as GTK classes.
const WEB_CSS: &str = "
/* The parts of GTK the kit leaves as Libadwaita draws them, at Libadwaita's own sizes: the user's gtk.css
   often sets others for every one of them, and these are drawn next to ours (see PRIORITY). */
headerbar { min-height: 47px; padding: 0; }
headerbar > windowhandle > box { min-height: 0; padding: 6px 7px; }
headerbar button, headerbar entry { margin: 0; }
windowcontrols > button { min-width: 24px; min-height: 24px; padding: 5px; }
dialog { padding: 0; border-radius: 0; }
popover > contents { padding: 8px; border-radius: 15px; }
popover.emoji-picker > contents { padding: 0; }
popover.emoji-completion > contents { padding: 6px 6px 4px; }
.solid-csd popover > contents { border-radius: 0; }
list.boxed-list > row:not(.expander) { min-height: 0; padding: 2px; }
entry { min-height: 34px; padding: 0 9px; border-radius: 9px; }
calendar > header > button { min-height: 24px; padding: 5px; border-radius: 0; }
spinbutton:not(.vertical) > button { min-height: 16px; min-width: 22px; padding: 0 5px; border-radius: 0; }
spinbutton:not(.vertical) > button:last-child { border-radius: 0 9px 9px 0; }
/* a button that stays as Libadwaita draws it, in a menu or a sheet */
button.plain { min-height: 24px; padding: 5px 10px; border-radius: 9px; }
button.plain.text-button { padding: 5px 17px; }
window, .background { font-size: $TEXT; }
.large-title { font-size: $TITLE; font-weight: 700; letter-spacing: -0.75px; }
.section-label { font-size: $SECONDARY; font-weight: 600; color: @uuob_text3; letter-spacing: 0.4px; }
.secondary { color: @uuob_text2; }
.caption-web { font-size: $SECONDARY; color: @uuob_text2; }
button.btn { min-height: $CONTROL; padding: 0 16px; border-radius: 8px; background: @uuob_surface2; color: @window_fg_color; font-size: $TEXT; font-weight: 600; box-shadow: none; border: 0; }
button.btn:hover { background: mix(@uuob_surface2, @window_fg_color, 0.08); }
button.btn.primary { background: @accent_bg_color; color: white; }
button.btn.primary:hover { background: mix(@accent_bg_color, white, 0.12); }
button.btn.danger { background: alpha(@destructive_color, 0.12); color: @destructive_color; }
button.btn.ghost { background: none; color: @accent_color; }
button.btn.ghost:hover { background: alpha(@accent_color, 0.12); }
/* the big one: a sheet's stacked answers (P7), 40 */
button.btn.lg { min-height: 40px; padding: 0 24px; font-size: 15px; border-radius: 10px; }
button.btn.sm { min-height: $CONTROL_SM; padding: 0 12px; font-size: 13px; }
button.btn:disabled { opacity: 0.45; }
button.icon-btn { min-width: $CONTROL; min-height: $CONTROL; padding: 0; border-radius: 999px; background: none; color: @uuob_text2; box-shadow: none; }
button.icon-btn:hover { background: alpha(@window_fg_color, 0.06); color: @window_fg_color; }
/* An icon button at a row's or a sheet's edge: its visible glyph (not its round 32) lines up with the inset.
   (32 − 18) / 2 = 7 to the glyph's box, and the line icons leave about 2 inside that box: 9. */
button.icon-btn.edge-end, menubutton.icon-btn.edge-end { margin-right: -9px; }
button.icon-btn.edge-start, menubutton.icon-btn.edge-start { margin-left: -9px; }
/* A back link (a ghost button with the back chevron) whose chevron sits on the title's edge: 16 padding + the chevron's 5 inside its 18. */
button.btn.ghost.edge-start { margin-left: -21px; }
menubutton.icon-btn > button { min-width: $CONTROL; min-height: $CONTROL; padding: 0; border-radius: 999px; background: none; box-shadow: none; }
menubutton.icon-btn > button:hover, menubutton.icon-btn > button:checked { background: alpha(@window_fg_color, 0.06); }
entry.field, .field { min-height: $CONTROL; border-radius: 8px; background: @uuob_surface2; border: 1px solid @uuob_line; padding: 0 12px; font-size: $TEXT; box-shadow: none; outline: none; }
entry.field { font-size: $TEXT; }
entry.field:focus-within, .field:focus-within { border-color: @accent_bg_color; box-shadow: 0 0 0 3px alpha(@accent_bg_color, 0.16); background: @view_bg_color; }
entry.field.field-title, entry.field.field-title:focus-within { font-size: $SHEET_TITLE; font-weight: 650; background: none; border: 0; box-shadow: none; padding: 0 2px; min-height: 40px; }
/* 32 in all: a track of 3 round segments of 26 */
.segmented { padding: 3px; border-radius: 9px; background: @uuob_surface2; min-height: 26px; }
.segmented > button { min-height: 26px; padding: 0 12px; border-radius: 6px; font-size: $TEXT; font-weight: 560; background: none; box-shadow: none; color: @uuob_text2; }
.segmented > button:not(:checked):hover { background: alpha(@window_fg_color, 0.06); }
.segmented > button:checked { background: @uuob_seg_on; color: @window_fg_color; box-shadow: 0 1px 3px rgba(0,0,0,0.25); }
.web-rows > .web-row { min-height: 48px; padding: 8px 16px; }
.web-rows > .web-row:not(:first-child) { border-top: 1px solid @uuob_line; }
.web-row-title { font-size: $TEXT; font-weight: 600; }
/* Rows as the event card draws them: an icon, the content, a hairline under it; no boxes. */
/* P35: 48 between the lines (a 32 control has 8 above and below) */
.icon-row { min-height: 44px; padding: 2px 0; border-bottom: 1px solid @uuob_line; }
.icon-row.last { border-bottom: none; }
/* Controls in a row are flat, as on the card: the lines are enough. */
.icon-row .field, .icon-row entry.field, .icon-row textview.field, .icon-row menubutton.field > button, .icon-row dropdown.field > button { background: transparent; border: none; box-shadow: none; outline: none; }
.icon-row .field:focus-within { background: @uuob_surface2; }
.icon-row-title { font-size: $TEXT; }
/* A small heading over rows (a sheet's group): the section label, 18 above it, 6 below. */
.rows-label { margin-top: 18px; margin-bottom: 6px; }
/* P35: a sheet's group label (not the sidebar's) 24 above, 4 below */
.rows-label:not(.sidebar-label) { margin-top: 24px; margin-bottom: 4px; }
.sidebar-label { letter-spacing: 0; }
/* A heading over a group of a page's list (a day, a month): the section label, 24 above it. */
.section-head { margin: 24px 0 8px; }
/* The page's first one: no 24 over it, the toolbar's 16 is the room (`first_section`). */
.section-head.first { margin-top: 0; }
/* Toast: 14 medium, 18 by 10, a capsule with a line and a shadow, 24 from the bottom. */
toast { background: @dialog_bg_color; color: @window_fg_color; border: 1px solid alpha(@window_fg_color, 0.14); border-radius: 999px; box-shadow: 0 8px 28px rgba(0,0,0,0.25); padding: 10px 10px 10px 18px; margin: 24px; font-size: $TEXT; font-weight: 500; }
toast > button.circular { background: none; color: @uuob_text3; min-width: 24px; min-height: 24px; margin: -4px 0; padding: 0; border-radius: 999px; }
toast .toast-warning { color: @warning_color; }
/* The switch: 44 by 26 in all (it fits a 32 row), green when on, a round knob of 22. (GTK gives
   the knob half the width, 20; the margin on the side away from the edge lets it reach 22.) */
/* The keyboard focus ring (P18): 2 wide, 2 outside the control, following its corners.
   Rows fill their card, so theirs sits 2 inside instead of being cut off by the card. */
button:focus-visible, menubutton > button:focus-visible, dropdown > button:focus-visible, switch:focus-visible, checkbutton:focus-visible > check { outline: 2px solid alpha(@accent_bg_color, 0.6); outline-offset: 2px; }
row:focus-visible { outline: 2px solid alpha(@accent_bg_color, 0.6); outline-offset: -2px; }
/* The off track is 3:1 against the surface it sits on (`uuob_switch_off`). */
switch { min-width: 40px; min-height: 22px; border-radius: 999px; padding: 2px; background: @uuob_switch_off; border: none; }
switch:checked { background: @success_color; }
switch slider { min-width: 20px; min-height: 22px; border-radius: 999px; background: white; box-shadow: 0 1px 3px rgba(0,0,0,0.3); margin: 0 -2px 0 0; }
switch:checked slider { margin: 0 0 0 -2px; }
/* Checks: round. A check box's 18 in all (padding and border included), and the tick of a list row (`button.check`, 20, filled when `.done`). */
checkbutton check { min-width: 12px; min-height: 12px; -gtk-icon-size: 12px; padding: 3px; border-radius: 999px; }
button.check { min-width: 16px; min-height: 16px; padding: 0; border-radius: 999px; border: 2px solid alpha(@window_fg_color, 0.35); box-shadow: none; transition: background 220ms, border-color 220ms; }
button.check:not(.done) { background: none; }
/* Done: filled, with a white tick in it (12, centred). */
button.check.done { border-color: transparent; background-image: -gtk-icontheme('object-select-symbolic'); background-size: 12px 12px; background-position: center; background-repeat: no-repeat; color: white; }
button.check.done.accent-fill { background-color: @accent_bg_color; }
/* A popover menu: rows 34 high, at least 170 wide. */
popover.web-menu-pop > contents { background: @uuob_surface2; border: 1px solid alpha(@window_fg_color, 0.14); border-radius: 12px; padding: 6px; box-shadow: 0 12px 32px rgba(0,0,0,0.2); }
button.web-menu-item { min-height: $ROW; min-width: 170px; padding: 0 12px; border-radius: 8px; background: none; box-shadow: none; font-size: $TEXT; font-weight: 500; }
button.web-menu-item > label { margin: 0; }
button.web-menu-item:hover { background: alpha(@window_fg_color, 0.06); }
/* Colour swatches: 28, 10 apart, a ring round the chosen one. */
button.swatch { min-width: 28px; min-height: 28px; padding: 0; border-radius: 999px; box-shadow: none; }
button.swatch.on { box-shadow: 0 0 0 3px @dialog_bg_color, 0 0 0 5px @window_fg_color; }
.fg-text { color: @window_fg_color; } .fg-text2 { color: @uuob_text2; } .fg-text3 { color: @uuob_text3; } .fg-accent { color: @accent_color; } .fg-danger { color: @destructive_color; }
dialog.web-sheet sheet, dialog.web-sheet .dialog-contents { background: @dialog_bg_color; }
dropdown.field > button, menubutton.field > button { background: none; box-shadow: none; border: 0; min-height: $CONTROL; padding: 0; font-weight: 400; }
/* In a sheet's icon rows a field's text starts on the text column and ends on the trailing edge (no field padding). */
/* Inline fields keep their text on the column (464 in a sheet) but get 8 of room either side for their focus
   background and ring: padding 8, pulled back out by a margin of -8. */
.icon-row menubutton.field, .icon-row dropdown.field, .icon-row button.field, .icon-row entry.field { padding-left: 8px; padding-right: 8px; margin-left: -8px; margin-right: -8px; border-radius: 8px; }
.icon-row textview.field { padding: 6px 8px; margin-left: -8px; margin-right: -8px; border-radius: 8px; }
.icon-row menubutton.field > button:focus-visible, .icon-row dropdown.field > button:focus-visible { outline: 2px solid alpha(@accent_bg_color, 0.6); outline-offset: 6px; }
.icon-row checkbutton { padding: 0; }
/* A badge by a name (APP, PERSON): 12 semibold, round corners; colour it with `tag-<colour>`. */
.tag { font-size: $SECONDARY; font-weight: 600; padding: 2px 6px; border-radius: 6px; color: @accent_color; background: alpha(@accent_bg_color, 0.1); }
/* GTK's own menus (a menu button's) look like the kit's popover menu. */
popover.menu > contents { background: @uuob_surface2; border: 1px solid alpha(@window_fg_color, 0.14); border-radius: 12px; padding: 6px; box-shadow: 0 12px 32px rgba(0,0,0,0.2); }
popover.menu modelbutton { min-height: $ROW; min-width: 170px; padding: 0 12px; border-radius: 8px; font-size: $TEXT; font-weight: 500; }
popover.menu modelbutton:hover { background: alpha(@window_fg_color, 0.06); }
textview.field { padding: 8px 4px; }
textview.field > text { background: none; }
";

pub(crate) fn rounded(cr: &gtk::cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, 1.5 * PI);
    cr.close_path();
}

/// UUOB's logo (Mesh), as ui/Logo.svelte draws it.
pub fn logo(size: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder().content_width(size).content_height(size).valign(gtk::Align::Center).build();
    area.set_draw_func(|_, cr, w, _| {
        let w = w as f64;
        rounded(cr, 0.0, 0.0, w, w, w * 0.28);
        cr.set_source_rgb(0.0, 0.0, 0.0);
        let _ = cr.fill();
        cr.save().ok();
        cr.translate(w / 2.0, w / 2.0);
        cr.scale(w / 1024.0 * 1.08, w / 1024.0 * 1.08);
        cr.translate(-512.0, -512.0);
        cr.set_source_rgb(1.0, 1.0, 1.0);
        cr.set_line_cap(gtk::cairo::LineCap::Round);
        let line = |x1: f64, y1: f64, x2: f64, y2: f64, sw: f64| {
            cr.set_line_width(sw);
            cr.move_to(x1, y1);
            cr.line_to(x2, y2);
            let _ = cr.stroke();
        };
        let dot = |x: f64, y: f64, r: f64| {
            cr.arc(x, y, r, 0.0, 2.0 * PI);
            let _ = cr.fill();
        };
        let boxed = |x: f64, y: f64, bw: f64, bh: f64, r: f64| {
            cr.set_line_width(29.9);
            rounded(cr, x, y, bw, bh, r);
            let _ = cr.stroke();
        };
        line(430.5, 429.3, 349.1, 579.2, 22.0);
        dot(389.8, 504.3, 34.0);
        line(593.5, 429.3, 672.2, 574.3, 22.0);
        dot(632.8, 501.8, 34.0);
        line(435.5, 724.4, 582.9, 724.4, 22.0);
        dot(509.2, 724.4, 34.0);
        boxed(411.2, 192.4, 201.6, 134.4, 19.6);
        line(374.8, 360.4, 649.2, 360.4, 29.9);
        boxed(208.7, 612.4, 123.2, 224.0, 28.0);
        dot(270.3, 788.8, 15.4);
        boxed(647.3, 623.6, 212.8, 86.8, 19.6);
        boxed(647.3, 738.4, 212.8, 86.8, 19.6);
        dot(812.5, 667.0, 12.6);
        dot(812.5, 781.8, 12.6);
        cr.restore().ok();
    });
    area
}

/// An app's tile: its colour and its icon.
pub fn tile(info: &AppInfo, size: i32) -> gtk::Widget {
    let (r, g, b) = color(&info.color);
    let area = gtk::DrawingArea::builder().content_width(size).content_height(size).valign(gtk::Align::Center).build();
    area.set_draw_func(move |_, cr, w, _| {
        let w = w as f64;
        rounded(cr, 0.0, 0.0, w, w, w * 0.28);
        cr.set_source_rgb(r, g, b);
        let _ = cr.fill();
    });
    let icon = gtk::Image::builder().icon_name(&info.icon).pixel_size(size / 2).css_classes(["uuob-tile-icon"]).build();
    icon.add_css_class("white");
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&area));
    overlay.add_overlay(&icon);
    overlay.upcast()
}

/// Linked buttons, one of them on, like a segmented control.
pub fn segmented(options: &[&str], selected: usize, on_select: impl Fn(usize) + 'static) -> gtk::Box {
    let row = gtk::Box::builder().css_classes(["segmented"]).spacing(2).valign(gtk::Align::Center).build();
    let on_select = Rc::new(on_select);
    let mut first: Option<gtk::ToggleButton> = None;
    for (i, label) in options.iter().enumerate() {
        let b = gtk::ToggleButton::builder().label(*label).active(i == selected).build();
        if let Some(f) = &first {
            b.set_group(Some(f));
        } else {
            first = Some(b.clone());
        }
        let f = on_select.clone();
        b.connect_toggled(move |b| {
            if b.is_active() {
                f(i)
            }
        });
        row.append(&b);
    }
    row
}

/// A row of Settings: its title on the left, a control on the right (`Trailing` on the web).
pub fn setting_row(title: &str, control: &impl IsA<gtk::Widget>) -> gtk::Widget {
    let row = gtk::Box::builder().spacing(14).css_classes(["web-row"]).build();
    row.append(&gtk::Label::builder().label(title).xalign(0.0).hexpand(true).wrap(true).css_classes(["web-row-title"]).build());
    control.set_valign(gtk::Align::Center);
    row.append(control);
    row.upcast()
}

/// A row as the event card draws them: a grey icon (or room for one), then
/// `content`. Put rows in a box with the `icon-rows` class for the hairlines.
pub fn icon_row(icon_name: Option<&str>, content: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = gtk::Box::builder().spacing(12).css_classes(["icon-row"]).build();
    // The icon by the first line (a row of notes grows downwards).
    let slot = gtk::Box::builder().width_request(size::GLYPH).valign(gtk::Align::Start).margin_top(13).build();
    if let Some(n) = icon_name {
        slot.append(&icon(n, size::GLYPH, 1.8, text2()));
    }
    row.append(&slot);
    content.set_hexpand(true);
    row.append(content);
    row
}

/// An icon row with a title on the left and a control on the right.
pub fn icon_setting_row(icon_name: Option<&str>, title: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let inner = gtk::Box::builder().spacing(12).build();
    inner.append(&gtk::Label::builder().label(title).xalign(0.0).hexpand(true).css_classes(["icon-row-title"]).build());
    control.set_valign(gtk::Align::Center);
    inner.append(control);
    icon_row(icon_name, &inner)
}

/// A label over a group of sidebar rows ("My lists"): sentence case, as a Mac's.
pub fn sidebar_label(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).css_classes(["section-label", "rows-label", "sidebar-label"]).build()
}

/// A small grey heading over a few rows ("Views").
pub fn rows_label(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text.to_uppercase()).xalign(0.0).css_classes(["section-label", "rows-label"]).build()
}

/// A heading over a group of a page's list, such as a day of tasks or a month
/// of photos: the section label (13, capitals, grey), 28 above it.
pub fn section_label(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text.to_uppercase()).xalign(0.0).css_classes(["section-label", "section-head"]).build()
}

/// Marks the page's first `section_label` (or takes the mark away): it gets no
/// 28 above it, since the toolbar's room is already there.
pub fn first_section(label: &gtk::Label, first: bool) {
    if first {
        label.add_css_class("first");
    } else {
        label.remove_css_class("first");
    }
}

/// A yes/no setting: the kit's switch (44 by 26). Put it in an `icon_setting_row`.
pub fn switch(on: bool, on_change: impl Fn(bool) + 'static) -> gtk::Switch {
    let s = gtk::Switch::builder().active(on).valign(gtk::Align::Center).build();
    s.connect_active_notify(move |s| on_change(s.is_active()));
    s
}

/// The calendar colours to pick one from: round swatches, 28 across and 10
/// apart, the chosen one ringed. `on_pick` gets the colour's name.
pub fn color_swatches(selected: &str, on_pick: impl Fn(&'static str) + 'static) -> gtk::Box {
    let row = gtk::Box::builder().spacing(10).margin_top(8).margin_bottom(8).build();
    let on_pick = Rc::new(on_pick);
    let all: Rc<std::cell::RefCell<Vec<gtk::Button>>> = Rc::default();
    for c in COLORS {
        let b = gtk::Button::builder().tooltip_text(c).css_classes(["swatch", &format!("uuob-c-{c}")]).valign(gtk::Align::Center).build();
        if c == selected {
            b.add_css_class("on");
        }
        let (f, all2) = (on_pick.clone(), all.clone());
        b.connect_clicked(move |b| {
            for o in all2.borrow().iter() {
                o.remove_css_class("on");
            }
            b.add_css_class("on");
            f(c);
        });
        all.borrow_mut().push(b.clone());
        row.append(&b);
    }
    row
}

/// `Toast`: a short message at the bottom ("Copied", "Saved…"), as every app
/// shows them (the look is the kit's `toast` style). Add it to the window's
/// `adw::ToastOverlay`.
pub fn toast(text: &str) -> adw::Toast {
    adw::Toast::builder().title(gtk::glib::markup_escape_text(text).as_str()).timeout(5).build()
}

/// A toast about something that went wrong, its text in the warning colour.
pub fn warning_toast(text: &str) -> adw::Toast {
    let label = gtk::Label::builder().label(text).wrap(true).css_classes(["toast-warning"]).build();
    adw::Toast::builder().custom_title(&label).timeout(5).build()
}

/// A row with a segmented choice.
pub fn choice_row(title: &str, options: &[&str], selected: usize, on_select: impl Fn(usize) + 'static) -> gtk::Widget {
    setting_row(title, &segmented(options, selected, on_select))
}

/// A group of Settings (`.group` on the web): a small label, rows on a
/// white card with a hairline between them, a note under the card.
pub struct Group {
    pub title: String,
    pub note: String,
    pub rows: Vec<gtk::Widget>,
}

pub fn group(title: &str, note: &str, rows: Vec<gtk::Widget>) -> Group {
    Group { title: title.into(), note: note.into(), rows }
}

/// A group in the event card's style: a small heading, then rows with a
/// hairline between them; no card, no note (the rows say enough).
#[cfg_attr(not(feature = "client"), allow(dead_code))]
pub(crate) fn group_box(g: &Group) -> gtk::Box {
    let b = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    if !g.title.is_empty() {
        b.append(&rows_label(&g.title));
    }
    let rows = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["icon-rows"]).build();
    for (i, r) in g.rows.iter().enumerate() {
        if i == g.rows.len() - 1 {
            r.add_css_class("last");
        }
        rows.append(r);
    }
    b.append(&rows);
    b
}


// ---- Icons (ui/Icon.svelte) ----------------------------------------------------

/// The line icons of ui/Icon.svelte: a 24 grid, round ends.
pub fn icon_path(name: &str) -> &'static str {
    match name {
        "tasks" => "M9 6h11M9 12h11M9 18h11M4 6l1 1 2-2M4 12l1 1 2-2M4 18l1 1 2-2",
        "calendar" => "M4 7a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2zM4 10h16M8 3v4M16 3v4",
        "plus" => "M12 5v14M5 12h14",
        "trash" => "M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3",
        "link" => "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
        "close" => "M6 6l12 12M18 6L6 18",
        "check" => "M5 12l4 4 10-10",
        "download" => "M12 4v11M7 10l5 5 5-5M5 20h14",
        "lock" => "M6 11h12v9H6zM8 11V8a4 4 0 0 1 8 0v3",
        "chevron" => "M9 6l6 6-6 6",
        "back" | "left" => "M15 6l-6 6 6 6",
        "right" => "M9 6l6 6-6 6",
        "edit" => "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
        "settings" => "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
        "sun" => "M12 8a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.4 1.4M17.6 17.6 19 19M5 19l1.4-1.4M17.6 6.4 19 5",
        "list" => "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01",
        "inbox" => "M4 13l2-8h12l2 8M4 13v6h16v-6M4 13h5l1 2h4l1-2h5",
        "menu" => "M4 7h16M4 12h16M4 17h16",
        "people" => "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20a6.5 6.5 0 0 1 13 0M16 4.2a3.5 3.5 0 0 1 0 6.6M18 14.3a6.5 6.5 0 0 1 3.5 5.7",
        "share" => "M12 15V3M8 7l4-4 4 4M7 11H5a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-8a1 1 0 0 0-1-1h-2",
        "photo" => "M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2zM4 16l4.5-4.5 3.5 3.5 3-3 5 5M9 9h.01",
        "play" => "M8 5l11 7-11 7z",
        "bell" => "M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15zM10 20.5a2 2 0 0 0 4 0",
        "place" => "M12 21s-7-6.2-7-11.5a7 7 0 0 1 14 0C19 14.8 12 21 12 21zM12 12a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z",
        "video" => "M3 7a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM16 10l5-3v10l-5-3",
        "repeat" => "M17 2l4 4-4 4M3 11V9a3 3 0 013-3h15M7 22l-4-4 4-4M21 13v2a3 3 0 01-3 3H3",
        "clock" => "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2",
        "notes" => "M5 7h14M5 12h14M5 17h9",
        "apps" => "M5 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM15 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM5 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1zM15 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z",
        "person" => "M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.5 21a7.5 7.5 0 0 1 15 0",
        "ai" => "M12 3l1.8 4.7L18.5 9.5l-4.7 1.8L12 16l-1.8-4.7L5.5 9.5l4.7-1.8zM19 15l.8 2.2 2.2.8-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z",
        "question" => "M9.1 9a3 3 0 0 1 5.8 1c0 2-3 2.5-3 4.5M12 18h.01",
        "server" => "M5 4h14a1 1 0 0 1 1 1v5H4V5a1 1 0 0 1 1-1zM4 14h16v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1zM8 7h.01M8 17h.01",
        "phone" => "M8 3h8a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM11 18h2",
        "laptop" => "M4 6a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v9H4zM2 18h20",
        "shield" => "M12 3l7 3v5c0 4.5-3 8.3-7 10-4-1.7-7-5.5-7-10V6zM9 12l2 2 4-4",
        "network" => "M14.5 5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM7.5 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM21.5 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM10.8 7.2L6.2 15.8M13.2 7.2l4.6 8.6M7.5 18h9",
        "keyboard" => "M3 7h18v10H3zM7 11h.01M11 11h.01M15 11h.01M8 14h8",
        "search" => "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-4-4",
        "sidebar" => "M4 5h16v14H4zM9 5v14",
        "copy" => "M9 9h10v10a1 1 0 0 1-1 1H10a1 1 0 0 1-1-1zM5 15V5a1 1 0 0 1 1-1h9",
        "info" => "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 8h.01",
        "at" => "M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM16 12v1.5a2.5 2.5 0 0 0 5 0V12a9 9 0 1 0-3.5 7.1",
        _ => "",
    }
}

/// The colour name for icons drawn in `--text-2` (see `icon`).
pub fn text2() -> &'static str {
    "text2"
}

/// An icon of ui/Icon.svelte, `size` pixels, its line `stroke` wide on the
/// 24 grid. `color`: "currentColor" (the colour around it, as on the web),
/// a token ("text", "text2", "text3", "accent", "danger"), a calendar colour
/// ("red", "blue", …) or any CSS colour ("#ffffff"). Tokens and calendar
/// colours follow light and dark as the theme changes, since the icon is
/// drawn each time in its widget's current colour.
pub fn icon(name: &str, size: i32, stroke: f64, color: &str) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder().content_width(size).content_height(size).valign(gtk::Align::Center).halign(gtk::Align::Center).css_classes(["uuob-icon"]).build();
    let fixed = match color {
        "currentColor" | "" => None,
        "text" | "text2" | "text3" | "accent" | "danger" => {
            area.add_css_class(&format!("fg-{color}"));
            None
        }
        c if COLORS.contains(&c) => {
            area.add_css_class(&format!("uuob-fg-{c}"));
            None
        }
        c => gtk::gdk::RGBA::parse(c).ok(),
    };
    let d = icon_path(name);
    area.set_draw_func(move |a, cr, w, h| {
        let rgba = fixed.unwrap_or_else(|| a.color());
        cr.set_source_rgba(rgba.red() as f64, rgba.green() as f64, rgba.blue() as f64, rgba.alpha() as f64);
        let k = (w.min(h) as f64) / 24.0;
        cr.translate((w as f64 - 24.0 * k) / 2.0, (h as f64 - 24.0 * k) / 2.0);
        cr.scale(k, k);
        svg_path(cr, d);
        cr.set_line_width(stroke);
        cr.set_line_cap(gtk::cairo::LineCap::Round);
        cr.set_line_join(gtk::cairo::LineJoin::Round);
        let _ = cr.stroke();
    });
    area
}

/// Draws an icon with cairo's current colour, `size` across at (x, y): for
/// pictures drawn by hand, like a calendar's events.
pub fn draw_icon(cr: &gtk::cairo::Context, name: &str, x: f64, y: f64, size: f64, stroke: f64) {
    cr.save().ok();
    cr.translate(x, y);
    cr.scale(size / 24.0, size / 24.0);
    svg_path(cr, icon_path(name));
    cr.set_line_width(stroke);
    cr.set_line_cap(gtk::cairo::LineCap::Round);
    cr.set_line_join(gtk::cairo::LineJoin::Round);
    let _ = cr.stroke();
    cr.restore().ok();
}

/// Draws SVG path data (M L H V C S Q A Z, absolute and relative) as the
/// current cairo path. Arcs are circles, as all the icons' are.
fn svg_path(cr: &gtk::cairo::Context, d: &str) {
    let b = d.as_bytes();
    let mut i = 0;
    let skip = |i: &mut usize| {
        while *i < b.len() && (b[*i] == b' ' || b[*i] == b',') {
            *i += 1;
        }
    };
    let num = |i: &mut usize| -> f64 {
        skip(i);
        let start = *i;
        if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') {
            *i += 1;
        }
        let mut dot = false;
        while *i < b.len() && (b[*i].is_ascii_digit() || (b[*i] == b'.' && !dot)) {
            if b[*i] == b'.' {
                dot = true;
            }
            *i += 1;
        }
        d[start..*i].parse().unwrap_or(0.0)
    };
    // An arc's flags are single digits ("013-3" is 0, 1 and 3).
    let flag = |i: &mut usize| -> bool {
        skip(i);
        let f = *i < b.len() && b[*i] == b'1';
        if *i < b.len() {
            *i += 1;
        }
        f
    };
    let has_num = |i: &mut usize| -> bool {
        skip(i);
        *i < b.len() && (b[*i].is_ascii_digit() || b[*i] == b'-' || b[*i] == b'.' || b[*i] == b'+')
    };
    let (mut cx, mut cy, mut sx, mut sy, mut px, mut py) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut cmd = b'M';
    loop {
        skip(&mut i);
        if i >= b.len() {
            break;
        }
        if b[i].is_ascii_alphabetic() {
            cmd = b[i];
            i += 1;
        } else if !has_num(&mut i) {
            i += 1;
            continue;
        }
        let rel = cmd.is_ascii_lowercase();
        let (bx, by) = if rel { (cx, cy) } else { (0.0, 0.0) };
        match cmd.to_ascii_uppercase() {
            b'M' => {
                cx = bx + num(&mut i);
                cy = by + num(&mut i);
                cr.move_to(cx, cy);
                (sx, sy) = (cx, cy);
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                cx = bx + num(&mut i);
                cy = by + num(&mut i);
                cr.line_to(cx, cy);
            }
            b'H' => {
                cx = (if rel { cx } else { 0.0 }) + num(&mut i);
                cr.line_to(cx, cy);
            }
            b'V' => {
                cy = (if rel { cy } else { 0.0 }) + num(&mut i);
                cr.line_to(cx, cy);
            }
            b'C' => {
                let (x1, y1) = (bx + num(&mut i), by + num(&mut i));
                let (x2, y2) = (bx + num(&mut i), by + num(&mut i));
                cx = bx + num(&mut i);
                cy = by + num(&mut i);
                cr.curve_to(x1, y1, x2, y2, cx, cy);
                (px, py) = (x2, y2);
            }
            b'S' => {
                let (x1, y1) = (2.0 * cx - px, 2.0 * cy - py);
                let (x2, y2) = (bx + num(&mut i), by + num(&mut i));
                cx = bx + num(&mut i);
                cy = by + num(&mut i);
                cr.curve_to(x1, y1, x2, y2, cx, cy);
                (px, py) = (x2, y2);
            }
            b'Q' => {
                let (qx, qy) = (bx + num(&mut i), by + num(&mut i));
                let (ex, ey) = (bx + num(&mut i), by + num(&mut i));
                cr.curve_to(cx + 2.0 / 3.0 * (qx - cx), cy + 2.0 / 3.0 * (qy - cy), ex + 2.0 / 3.0 * (qx - ex), ey + 2.0 / 3.0 * (qy - ey), ex, ey);
                (cx, cy, px, py) = (ex, ey, qx, qy);
            }
            b'A' => {
                let r = num(&mut i);
                let _ry = num(&mut i);
                let _rot = num(&mut i);
                let large = flag(&mut i);
                let sweep = flag(&mut i);
                let (ex, ey) = (bx + num(&mut i), by + num(&mut i));
                arc_to(cr, (cx, cy), (ex, ey), r, large, sweep);
                (cx, cy) = (ex, ey);
            }
            b'Z' => {
                cr.close_path();
                (cx, cy) = (sx, sy);
            }
            _ => {}
        }
    }
}

/// A circular arc from `a` to `b` with SVG's flags.
fn arc_to(cr: &gtk::cairo::Context, a: (f64, f64), b: (f64, f64), radius: f64, large: bool, sweep: bool) {
    let (dx, dy) = ((b.0 - a.0) / 2.0, (b.1 - a.1) / 2.0);
    let d = (dx * dx + dy * dy).sqrt();
    if d == 0.0 {
        return;
    }
    let r = radius.max(d);
    let h = (r * r - d * d).max(0.0).sqrt();
    let sign = if large == sweep { -1.0 } else { 1.0 };
    let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let (ox, oy) = (mx + sign * h * (-dy / d), my + sign * h * (dx / d));
    let (s, e) = ((a.1 - oy).atan2(a.0 - ox), (b.1 - oy).atan2(b.0 - ox));
    // SVG's sweep 1 goes clockwise on screen, which is cairo's positive direction.
    if sweep { cr.arc(ox, oy, r, s, e) } else { cr.arc_negative(ox, oy, r, s, e) }
}

/// `.sheet` for a question: a title, a line of text and the answers as big
/// full-width buttons, one under the other (`confirm_actions`). Each button is
/// (label, extra classes such as "primary" or "danger", the answer it gives),
/// the primary first; `cancel` adds a quiet Cancel last. Present it with
/// `.present(Some(window))`.
pub fn confirm_sheet(title: &str, text: &str, buttons: &[(&str, &[&str], &str)], cancel: bool, on_pick: impl Fn(&str) + 'static) -> adw::Dialog {
    let d = adw::Dialog::builder().content_width(460).build();
    let col = sheet_column();
    col.append(&sheet_head(&sheet_title(title), &[], None));
    col.append(&gtk::Label::builder().label(text).xalign(0.0).wrap(true).margin_top(8).css_classes(["secondary"]).build());
    let on_pick = Rc::new(on_pick);
    let mut all = vec![];
    for (label, classes, answer) in buttons {
        let b = btn(label, None, classes);
        let (d, f, answer) = (d.clone(), on_pick.clone(), answer.to_string());
        b.connect_clicked(move |_| {
            d.close();
            f(&answer);
        });
        all.push(b);
    }
    if cancel {
        let c = btn("Cancel", None, &[]);
        let d2 = d.clone();
        c.connect_clicked(move |_| {
            d2.close();
        });
        all.push(c);
    }
    col.append(&confirm_actions(&all));
    d.set_child(Some(&col));
    no_ring_on_open(&d);
    d
}

/// A sheet opened with the mouse shows no focus ring on its first button
/// (the keyboard brings the ring back as soon as it is used).
pub fn no_ring_on_open(d: &adw::Dialog) {
    d.connect_map(|d| {
        if let Some(w) = d.root().and_downcast::<gtk::Window>() {
            w.set_focus_visible(false);
        }
    });
}

/// `.btn`: a pill with an optional icon before its text. `kind`: "", "primary", "danger", "ghost"; add "lg" for the big one.
pub fn btn(text: &str, icon_name: Option<&str>, classes: &[&str]) -> gtk::Button {
    let b = gtk::Button::builder().css_classes(["btn"]).build();
    for c in classes {
        b.add_css_class(c);
    }
    match icon_name {
        Some(i) => {
            // The icon takes the button's own text colour, as on the web.
            let color = if classes.contains(&"plain") { "text2" } else { "currentColor" };
            let row = gtk::Box::builder().spacing(8).halign(gtk::Align::Center).build();
            row.append(&icon(i, size::GLYPH, 2.0, color));
            row.append(&gtk::Label::new(Some(text)));
            b.set_child(Some(&row));
        }
        None => b.set_label(text),
    }
    b
}

/// `.icon-btn`: a round 32 button with a grey icon, the kit's glyph (18;
/// `size` only makes it smaller).
pub fn icon_btn(name: &str, size: i32, tooltip: &str) -> gtk::Button {
    gtk::Button::builder().child(&icon(name, size.min(size::GLYPH), 1.75, "currentColor")).tooltip_text(tooltip).css_classes(["icon-btn"]).valign(gtk::Align::Center).build()
}


/// A read-only sheet that a click outside it closes (on the window it covers),
/// as a menu does; not while one of its fields holds typed text. Not for an
/// editor, whose changes that would lose.
pub fn close_on_outside_click(d: &adw::Dialog) {
    // The dialog covers the window while it shows (the dimmed part too); its
    // child is the card. A press on the dialog outside the card closes it.
    let click = gtk::GestureClick::builder().button(0).propagation_phase(gtk::PropagationPhase::Capture).build();
    {
        let d = d.clone();
        click.connect_pressed(move |g, _, x, y| {
            let Some(card) = d.child() else { return };
            // Not while something is typed in one of its fields (a half-typed code stays).
            if let Some(t) = d.root().and_then(|r| r.focus()).and_then(|f| f.downcast::<gtk::Text>().ok()) {
                if !t.text().is_empty() && t.is_ancestor(&d) {
                    return;
                }
            }
            if card.compute_bounds(&d).is_some_and(|b| !b.contains_point(&gtk::graphene::Point::new(x as f32, y as f32))) {
                g.set_state(gtk::EventSequenceState::Claimed);
                d.close();
            }
        });
    }
    d.add_controller(click);
}
