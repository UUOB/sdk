//! The frames every app is built in, taken from Calendar's (docs/design.md):
//! the sidebar that folds to a rail, the toolbar, the detail card and the
//! editor, the empty state, list rows, the quiet tints, and the keys every
//! app answers to. Each app puts its own rows inside.

use std::cell::Cell;
use std::rc::Rc;

use relm4::adw::prelude::*;
use relm4::{adw, gtk, gtk::glib};
use serde_json::Value;

use crate::{btn, icon, icon_btn};

pub(crate) const CSS: &str = "
.sidebar-col { background: @uuob_rail; }
/* The sidebar's and the rail's top (under the header bar) and sides: the same in every app. */
/* P19, less forehead: the header bars over the sidebar and the content are 28 high (the window
   buttons, 24, centre 14 down), so the page's title row starts 32 down on a wide window (29 on a
   narrow one: it stays under the header bar's buttons) and the sidebar's first row centres on it. */
.sidebar-col headerbar, .sidebar-peek headerbar, .scaffold-content toolbarview > .top-bar headerbar { min-height: 28px; padding-top: 0; padding-bottom: 0; }
.sidebar-col headerbar > windowhandle > box, .sidebar-peek headerbar > windowhandle > box, .scaffold-content toolbarview > .top-bar headerbar > windowhandle > box { min-height: 28px; padding-top: 0; padding-bottom: 0; }
.sidebar-col headerbar button, .sidebar-col headerbar menubutton > button, .scaffold-content toolbarview > .top-bar headerbar button, .scaffold-content toolbarview > .top-bar headerbar menubutton > button { min-height: 24px; min-width: 24px; padding-top: 0; padding-bottom: 0; margin-top: 0; margin-bottom: 0; }
.sidebar-inner { padding: 5px 12px 12px; }
.rail-inner { padding-top: 5px; }
/* narrow: the title row is lower (28) and smaller (36 high, from 33), so the rail starts right under
   a header bar 2 lower than the content's: its first item (40) then centres on the title row (50.5) */
.sidebar-col.rail.narrow .rail-inner { padding-top: 0; }
.sidebar-col.rail.narrow headerbar, .sidebar-col.rail.narrow headerbar > windowhandle > box { min-height: 26px; }
.sidebar-col headerbar, .sidebar-peek headerbar { background: none; box-shadow: none; }
.sidebar-col.rail { min-width: 64px; }
.sidebar-peek { box-shadow: 0 0 24px rgba(0,0,0,0.3); }
/* Under the narrow peek sidebar: the page dimmed, so the sidebar reads as on top (a click on it closes the peek). */
button.peek-dim { background: rgba(0,0,0,0.32); border-radius: 0; box-shadow: none; border: none; }
button.peek-dim:hover, button.peek-dim:active { background: rgba(0,0,0,0.32); }
button.sidebar-row { min-height: 36px; padding: 0 10px; border-radius: 10px; background: none; box-shadow: none; }
button.sidebar-row:hover { background: alpha(@window_fg_color, 0.06); }
button.sidebar-row.selected { background: alpha(@window_fg_color, 0.1); }
button.sidebar-row .sidebar-title { font-size: 15px; font-weight: 500; }
button.sidebar-row.selected .sidebar-title { font-weight: 600; }
button.rail-btn { min-width: 40px; min-height: 40px; padding: 0; border-radius: 12px; background: none; box-shadow: none; color: @uuob_text2; }
button.rail-btn:hover { background: alpha(@window_fg_color, 0.06); }
button.rail-btn.selected { background: alpha(@window_fg_color, 0.1); color: @window_fg_color; }
.toolbar-title { font-size: 34px; font-weight: 700; letter-spacing: -0.85px; }
.toolbar-title.compact, .page-column.narrow .toolbar-title { font-size: 28px; }
.page-toolbar { margin-bottom: 18px; }
.page-toolbar.compact, .page-column.narrow .page-toolbar { margin-bottom: 12px; }
/* The page column (`page_column`): 28 at the sides, 48 at the bottom; 16 in a narrow window.
   The header bar above it makes up the rest of the title's room from the window's top. */
.page-column { padding: 3px 28px 48px; }
.page-column.narrow { padding: 0 16px 48px; }
button.plus-btn { min-width: 36px; min-height: 36px; padding: 0; border-radius: 999px; background: @uuob_accent; color: white; }
/* hover: lighter, over whatever tint the app gives it */
button.plus-btn:hover { background-image: linear-gradient(alpha(white, 0.14), alpha(white, 0.14)); }
.sheet-title { font-size: 22px; font-weight: 600; letter-spacing: -0.44px; }
/* A sheet's title: its first line centred on the 36 buttons beside it (`sheet_head`). */
.sheet-head > .sheet-title { margin-top: 4px; }
entry.sheet-title-edit { font-size: 22px; font-weight: 600; letter-spacing: -0.44px; background: none; border: none; box-shadow: none; outline: none; padding: 0; min-height: 40px; }
.empty-tile { min-width: 60px; min-height: 60px; border-radius: 18px; background: @uuob_surface2; }
.empty-headline { font-size: 17px; font-weight: 600; color: @uuob_text2; }
.empty-detail { font-size: 15px; color: @uuob_text2; }
.item-row { border-radius: 10px; }
.item-row:hover { background: alpha(@window_fg_color, 0.04); }
.item-line { padding: 11px 8px; }
.item-lead { margin-top: 2px; }
.item-divider { background: @uuob_line; min-height: 1px; }
.item-title { font-size: 17px; }
.item-title.done { color: @uuob_text3; text-decoration: line-through; }
.item-detail { font-size: 13px; color: @uuob_text2; }
.key-cap { font-size: 14px; font-weight: 500; color: @uuob_text2; background: @uuob_surface2; border-radius: 6px; padding: 2px 8px; }
";

// ---- Sidebar ----------------------------------------------------------------

/// The sidebar and the rest of the window. Its edge drags:
/// - wide: 180 to 400 (240 at first), names and sections (`sidebar`);
/// - rail: 64 wide, icons only (`rail`); dragged narrower than the wide
///   sidebar, it snaps to this;
/// - hidden: dragged on past half the rail, nothing; the toggle then sits at
///   the top left, and the left edge drags it back out.
/// The toggle at the bottom (Ctrl+Alt+S) folds wide to the rail and back, and
/// brings a hidden sidebar back as it was. All of it is kept in the app's
/// config folder. Below 600 wide the rail shows by itself (or nothing, when
/// hidden), and the toggle opens the wide sidebar over the content.
pub struct SidebarScaffold {
    root: gtk::Overlay,
    toggle: Rc<dyn Fn()>,
    close: Rc<dyn Fn()>,
    footer: gtk::Box,
    rail_footer: gtk::Box,
    header_start: gtk::Box,
    apply: Rc<dyn Fn()>,
}

impl SidebarScaffold {
    /// `app`: the app's id, for where the folded state is kept. `sidebar` and
    /// `rail` are just their rows: the scaffold gives them the header bar on
    /// top, their top and side room, and scrolls them.
    pub fn new(app: &str, sidebar: &impl IsA<gtk::Widget>, rail: &impl IsA<gtk::Widget>, content: &impl IsA<gtk::Widget>) -> SidebarScaffold {
        let dir = glib::user_config_dir().join(format!("app.uuob.{app}"));
        let file = dir.join("sidebar-folded");
        let hidden_file = dir.join("sidebar-hidden");
        let width_file = dir.join("sidebar-width");
        let folded = Rc::new(Cell::new(file.exists()));
        let hidden = Rc::new(Cell::new(hidden_file.exists()));
        let wide = Rc::new(Cell::new(std::fs::read_to_string(&width_file).ok().and_then(|t| t.trim().parse::<i32>().ok()).unwrap_or(240).clamp(MIN_WIDE, MAX_WIDE)));
        // The shape while the edge is dragged; kept only when it's let go.
        let live: Rc<Cell<Option<Fold>>> = Rc::new(Cell::new(None));
        let narrow = Rc::new(Cell::new(false));
        let peek = Rc::new(Cell::new(false));

        let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(false).css_classes(["sidebar-col", "expanded"]).build();
        // The sidebar's header bar, level with the content's (the window's
        // buttons are on the content's side); `set_header` puts a button in it.
        let header = adw::HeaderBar::builder().show_title(false).show_end_title_buttons(false).build();
        let header_start = gtk::Box::builder().spacing(6).build();
        header.pack_start(&header_start);
        column.append(&header);
        let side_inner = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["sidebar-inner"]).build();
        side_inner.append(sidebar);
        let rail_inner = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["rail-inner"]).build();
        rail_inner.append(rail);
        let stack = gtk::Stack::builder().vexpand(true).hhomogeneous(false).transition_type(gtk::StackTransitionType::Crossfade).transition_duration(120).build();
        // `External`: the sidebar is exactly 240 (the rail 64), whatever its rows would like.
        let side_scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::External).width_request(240).child(&side_inner).build();
        let rail_scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::External).width_request(64).child(&rail_inner).build();
        stack.add_named(&side_scroll, Some("expanded"));
        stack.add_named(&rail_scroll, Some("rail"));
        column.append(&stack);
        let toggle_btn = icon_btn("sidebar", 18, "Toggle sidebar (Ctrl+Alt+S)");
        toggle_btn.set_valign(gtk::Align::Center);
        // The rail's foot (`set_rail_footer`), above the toggle.
        let rail_footer = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(6).halign(gtk::Align::Center).margin_bottom(6).build();
        column.append(&rail_footer);
        // The toggle's line: the expanded sidebar's foot (`set_footer`) on the left, with the width the toggle leaves.
        let footer = gtk::Box::builder().hexpand(true).valign(gtk::Align::Center).build();
        let foot = gtk::Box::builder().spacing(8).margin_bottom(12).build();
        foot.append(&footer);
        foot.append(&toggle_btn);
        column.append(&foot);

        let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        row.append(&column);
        let line = gtk::Separator::new(gtk::Orientation::Vertical);
        row.append(&line);
        // The content can be narrower than it would like, so the window can always
        // shrink to where the rail takes over (it scrolls sideways rather than holding the window wide).
        content.as_ref().set_hexpand(true);
        let holder = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::External).vscrollbar_policy(gtk::PolicyType::Never).hexpand(true).child(content).css_classes(["scaffold-content"]).build();
        row.append(&holder);
        let root = gtk::Overlay::builder().child(&row).build();

        // The expanded sidebar over the content, in a narrow window.
        let dim = gtk::Button::builder().css_classes(["flat"]).hexpand(true).vexpand(true).build();
        dim.add_css_class("peek-dim");
        let peek_col = gtk::Box::builder().orientation(gtk::Orientation::Vertical).halign(gtk::Align::Start).css_classes(["sidebar-col", "expanded", "sidebar-peek"]).build();
        // An empty header bar, so the rows start where they do in the sidebar.
        let peek_header = adw::HeaderBar::builder().show_title(false).show_start_title_buttons(false).show_end_title_buttons(false).build();
        peek_col.append(&peek_header);
        // The peek's own toggle line; the app's footer moves here while the peek shows.
        let peek_toggle = icon_btn("sidebar", 18, "Toggle sidebar (Ctrl+Alt+S)");
        peek_toggle.set_valign(gtk::Align::Center);
        peek_toggle.set_margin_end(12);
        let peek_foot = gtk::Box::builder().spacing(8).margin_start(12).margin_bottom(12).build();
        peek_foot.append(&peek_toggle);
        peek_col.append(&peek_foot);
        // Hidden: the toggle at the bottom left, where it sits on the rail.
        // (The button is 36 wide, centred on the 64 rail.)
        let corner_toggle = icon_btn("sidebar", 18, "Toggle sidebar (Ctrl+Alt+S)");
        corner_toggle.set_halign(gtk::Align::Start);
        corner_toggle.set_valign(gtk::Align::End);
        corner_toggle.set_margin_start((RAIL - 36) / 2);
        corner_toggle.set_margin_bottom(12);
        root.add_overlay(&corner_toggle);
        // The edge to drag: a strip over the line, moved with the sidebar. The drag
        // itself is the window's (`root`'s), so it goes on when the sidebar snaps.
        let edge = gtk::Box::builder().width_request(8).halign(gtk::Align::Start).vexpand(true).build();
        edge.set_cursor_from_name(Some("col-resize"));
        root.add_overlay(&edge);
        root.add_overlay(&dim);
        root.add_overlay(&peek_col);
        dim.set_visible(false);
        peek_col.set_visible(false);

        let apply: Rc<dyn Fn()> = {
            let (column, stack, toggle_btn, side_scroll, peek_col, dim, footer, foot, rail_footer, peek_foot) =
                (column.clone(), stack.clone(), toggle_btn.clone(), side_scroll.clone(), peek_col.clone(), dim.clone(), footer.clone(), foot.clone(), rail_footer.clone(), peek_foot.clone());
            let (header, header_start, peek_header) = (header.clone(), header_start.clone(), peek_header.clone());
            let (line, edge, corner_toggle, root) = (line.clone(), edge.clone(), corner_toggle.clone(), root.clone());
            let (folded, hidden, wide, live, narrow, peek) = (folded.clone(), hidden.clone(), wide.clone(), live.clone(), narrow.clone(), peek.clone());
            Rc::new(move || {
                let shape = live.get().unwrap_or_else(|| settled(hidden.get(), folded.get(), narrow.get(), wide.get(), root.width()));
                let expanded = matches!(shape, Fold::Wide(_));
                let width = shape.width();
                column.set_visible(shape != Fold::Hidden);
                line.set_visible(shape != Fold::Hidden);
                edge.set_margin_start((width - 4).max(0));
                corner_toggle.set_visible(shape == Fold::Hidden && !(narrow.get() && peek.get()));
                stack.set_visible_child_name(if expanded { "expanded" } else { "rail" });
                column.set_css_classes(&["sidebar-col", if expanded { "expanded" } else { "rail" }]);
                if narrow.get() {
                    column.add_css_class("narrow");
                }
                column.set_width_request(width);
                if expanded || side_scroll.parent().is_some_and(|p| p == peek_col.clone().upcast::<gtk::Widget>()) {
                    side_scroll.set_width_request(if expanded && !(narrow.get() && peek.get()) { width } else { 240 });
                }
                toggle_btn.set_halign(if expanded { gtk::Align::End } else { gtk::Align::Center });
                toggle_btn.set_margin_end(if expanded { 12 } else { 0 });
                foot.set_margin_start(if expanded { 12 } else { 0 });
                toggle_btn.set_hexpand(!expanded);
                rail_footer.set_visible(!expanded && rail_footer.first_child().is_some());
                let show_peek = narrow.get() && peek.get();
                // The header's button needs the wide sidebar's room, so it goes with the sidebar into the overlay.
                if show_peek && !header_start.is_ancestor(&peek_header) {
                    header.remove(&header_start);
                    peek_header.pack_start(&header_start);
                } else if !show_peek && header_start.is_ancestor(&peek_header) {
                    peek_header.remove(&header_start);
                    header.pack_start(&header_start);
                }
                header_start.set_visible(expanded || show_peek);
                // The one sidebar moves into the overlay while it is shown there.
                if show_peek && side_scroll.parent().is_some_and(|p| p != peek_col.clone().upcast::<gtk::Widget>()) {
                    stack.remove(&side_scroll);
                    peek_col.insert_child_after(&side_scroll, Some(&peek_header));
                    side_scroll.set_vexpand(true);
                } else if !show_peek && side_scroll.parent().is_some_and(|p| p == peek_col.clone().upcast::<gtk::Widget>()) {
                    peek_col.remove(&side_scroll);
                    stack.add_named(&side_scroll, Some("expanded"));
                    stack.set_visible_child_name(if expanded { "expanded" } else { "rail" });
                }
                // The footer goes with the sidebar: on the peek's toggle line while it shows.
                if show_peek && footer.parent().is_some_and(|p| p == foot.clone().upcast::<gtk::Widget>()) {
                    foot.remove(&footer);
                    peek_foot.prepend(&footer);
                } else if !show_peek && footer.parent().is_some_and(|p| p == peek_foot.clone().upcast::<gtk::Widget>()) {
                    peek_foot.remove(&footer);
                    foot.prepend(&footer);
                }
                footer.set_visible(expanded || show_peek);
                peek_col.set_visible(show_peek);
                dim.set_visible(show_peek);
            })
        };
        let toggle: Rc<dyn Fn()> = {
            let (folded, hidden, narrow, peek, apply, file, hidden_file) = (folded.clone(), hidden.clone(), narrow.clone(), peek.clone(), apply.clone(), file.clone(), hidden_file.clone());
            Rc::new(move || {
                if narrow.get() {
                    peek.set(!peek.get());
                } else if hidden.get() {
                    hidden.set(false);
                    mark(&hidden_file, false);
                } else {
                    folded.set(!folded.get());
                    mark(&file, folded.get());
                }
                apply();
            })
        };
        {
            let t = toggle.clone();
            toggle_btn.connect_clicked(move |_| t());
            let t = toggle.clone();
            peek_toggle.connect_clicked(move |_| t());
            let t = toggle.clone();
            corner_toggle.connect_clicked(move |_| t());
            let (peek, apply) = (peek.clone(), apply.clone());
            dim.connect_clicked(move |_| {
                peek.set(false);
                apply();
            });
        }
        // Dragging the edge: the pointer's distance from the window's left is the
        // shape, kept when it's let go (a narrow window's rail leaves the wide
        // window's choice as it was).
        {
            let drag = gtk::GestureDrag::new();
            let start = Rc::new(Cell::new(0.0));
            {
                let (start, edge, apply) = (start.clone(), edge.clone(), apply.clone());
                drag.connect_drag_begin(move |g, x, _| {
                    let at = edge.margin_start() as f64;
                    if x < at - 2.0 || x > at + 10.0 {
                        g.set_state(gtk::EventSequenceState::Denied);
                        return;
                    }
                    g.set_state(gtk::EventSequenceState::Claimed);
                    start.set(x);
                    let _ = &apply;
                });
            }
            {
                let (start, live, narrow, root, apply) = (start.clone(), live.clone(), narrow.clone(), root.clone(), apply.clone());
                drag.connect_drag_update(move |_, dx, _| {
                    live.set(Some(fold_at(start.get() + dx, narrow.get(), root.width())));
                    apply();
                });
            }
            {
                let (live, folded, hidden, wide, narrow, apply) = (live.clone(), folded.clone(), hidden.clone(), wide.clone(), narrow.clone(), apply.clone());
                let (file, hidden_file, width_file) = (file.clone(), hidden_file.clone(), width_file.clone());
                drag.connect_drag_end(move |_, _, _| {
                    let Some(shape) = live.take() else { return };
                    match shape {
                        Fold::Hidden => hidden.set(true),
                        Fold::Rail => {
                            hidden.set(false);
                            if !narrow.get() {
                                folded.set(true);
                            }
                        }
                        Fold::Wide(w) => {
                            hidden.set(false);
                            folded.set(false);
                            wide.set(w);
                            let _ = std::fs::create_dir_all(width_file.parent().unwrap_or(std::path::Path::new(".")));
                            let _ = std::fs::write(&width_file, w.to_string());
                        }
                    }
                    mark(&hidden_file, hidden.get());
                    mark(&file, folded.get());
                    apply();
                });
            }
            root.add_controller(drag);
        }
        // Below 600 wide the rail shows by itself.
        {
            let (narrow, peek, apply) = (narrow.clone(), peek.clone(), apply.clone());
            root.add_tick_callback(move |w, _| {
                let n = w.width() > 0 && w.width() < NARROW;
                if n != narrow.get() {
                    narrow.set(n);
                    if !n {
                        peek.set(false);
                    }
                    apply();
                }
                glib::ControlFlow::Continue
            });
        }
        let close: Rc<dyn Fn()> = {
            let (peek, apply) = (peek.clone(), apply.clone());
            Rc::new(move || {
                if peek.get() {
                    peek.set(false);
                    apply();
                }
            })
        };
        apply();
        SidebarScaffold { root, toggle, close, footer, rail_footer, header_start, apply }
    }

    pub fn widget(&self) -> gtk::Widget {
        self.root.clone().upcast()
    }

    /// The expanded sidebar's foot, on the toggle's line and left of it, with
    /// the width the toggle leaves: a `sidebar_row` (Settings) lines up with the
    /// rows above, a note sits under their icons.
    pub fn set_footer(&self, widget: &impl IsA<gtk::Widget>) {
        put(&self.footer, widget);
    }

    /// A button at the start of the sidebar's header bar (the Update button);
    /// shown while the sidebar is wide.
    pub fn set_header(&self, widget: &impl IsA<gtk::Widget>) {
        put(&self.header_start, widget);
    }

    /// The rail's foot, above the toggle: a `rail_button`, a small mark.
    pub fn set_rail_footer(&self, widget: &impl IsA<gtk::Widget>) {
        put(&self.rail_footer, widget);
        (self.apply)();
    }

    /// Folds or unfolds the sidebar (the Toggle Sidebar shortcut).
    pub fn toggle(&self) {
        (self.toggle)()
    }

    /// The same, for a shortcut or a button elsewhere.
    pub fn toggler(&self) -> Rc<dyn Fn()> {
        self.toggle.clone()
    }

    /// Closes the sidebar shown over the content in a narrow window, e.g.
    /// after a row there was picked; nothing otherwise.
    pub fn closer(&self) -> Rc<dyn Fn()> {
        self.close.clone()
    }
}

const MIN_WIDE: i32 = 180;
const MAX_WIDE: i32 = 400;
const RAIL: i32 = 64;

#[derive(Clone, Copy, PartialEq)]
enum Fold {
    Hidden,
    Rail,
    Wide(i32),
}

impl Fold {
    fn width(self) -> i32 {
        match self {
            Fold::Hidden => 0,
            Fold::Rail => RAIL,
            Fold::Wide(w) => w,
        }
    }
}

/// The wide sidebar's width, never leaving the content less than 360.
fn clamp_wide(w: i32, window: i32) -> i32 {
    let most = if window > 0 { (window - 360).min(MAX_WIDE) } else { MAX_WIDE };
    w.min(most).max(MIN_WIDE)
}

/// What's kept: hidden, the rail, or the wide sidebar; only the rail or nothing below 600.
fn settled(hidden: bool, folded: bool, narrow: bool, wide: i32, window: i32) -> Fold {
    if hidden {
        Fold::Hidden
    } else if narrow || folded {
        Fold::Rail
    } else {
        Fold::Wide(clamp_wide(wide, window))
    }
}

/// The pointer's distance from the window's left, as a shape: past half the
/// rail it's nothing, short of halfway to the wide sidebar the rail.
fn fold_at(x: f64, narrow: bool, window: i32) -> Fold {
    let x = x.round() as i32;
    if x < RAIL / 2 {
        Fold::Hidden
    } else if narrow || x < (RAIL + MIN_WIDE) / 2 {
        Fold::Rail
    } else {
        Fold::Wide(clamp_wide(x, window))
    }
}

/// Keeps a yes/no in the config folder as a file that's there or not.
fn mark(file: &std::path::Path, on: bool) {
    if on {
        let _ = std::fs::create_dir_all(file.parent().unwrap_or(std::path::Path::new(".")));
        let _ = std::fs::write(file, b"1");
    } else {
        let _ = std::fs::remove_file(file);
    }
}

/// Replaces what `holder` shows with `widget`.
fn put(holder: &gtk::Box, widget: &impl IsA<gtk::Widget>) {
    while let Some(c) = holder.first_child() {
        holder.remove(&c);
    }
    holder.append(widget);
}

/// Gives a page the colour of what it shows (a list, a calendar): its +, its
/// Save and Add, and anything with the `uuob-tint-fg` class take that colour
/// instead of the blue accent. None (or "blue") is the accent again.
pub fn set_tint(page: &impl IsA<gtk::Widget>, color: Option<&str>) {
    for c in crate::COLORS {
        page.remove_css_class(&format!("uuob-tint-{c}"));
    }
    if let Some(c) = color.filter(|c| crate::COLORS.contains(c)) {
        page.add_css_class(&format!("uuob-tint-{c}"));
    }
}

/// A row of the expanded sidebar: `leading` (an icon, a dot, a check), the
/// name, `trailing` (a count, a mark); the chosen one raised.
pub fn sidebar_row(leading: Option<&gtk::Widget>, title: &str, trailing: Option<&gtk::Widget>, selected: bool) -> gtk::Button {
    let line = gtk::Box::builder().spacing(10).build();
    let slot = gtk::Box::builder().width_request(22).valign(gtk::Align::Center).build();
    if let Some(l) = leading {
        slot.append(l);
    }
    line.append(&slot);
    line.append(&gtk::Label::builder().label(title).xalign(0.0).hexpand(true).ellipsize(gtk::pango::EllipsizeMode::End).css_classes(["sidebar-title"]).build());
    if let Some(t) = trailing {
        t.add_css_class("dim-label");
        line.append(t);
    }
    let b = gtk::Button::builder().child(&line).css_classes(["sidebar-row"]).build();
    if selected {
        b.add_css_class("selected");
    }
    b
}

/// An icon of the rail: 40 square, a soft tile when chosen, the name as a tooltip.
pub fn rail_button(mark: &impl IsA<gtk::Widget>, tooltip: &str, selected: bool) -> gtk::Button {
    let b = gtk::Button::builder().child(mark).tooltip_text(tooltip).css_classes(["rail-btn"]).halign(gtk::Align::Center).build();
    if selected {
        b.add_css_class("selected");
    }
    b
}

/// A rail button with an icon.
/// The sidebar's "add" row: at the end of the list, a + in the icon column
/// and a label ("New list", "Add calendar…"), 36 high like the other rows.
/// With a `menu`, a click opens it under the row instead (e.g. new,
/// subscribe, import); without one, the app connects `clicked`.
pub fn sidebar_add_row(label: &str, menu: Option<&gtk::Popover>) -> gtk::Button {
    let b = sidebar_row(Some(icon("plus", 20, 2.0, "text2").upcast_ref()), label, None, false);
    b.add_css_class("sidebar-add");
    b.set_margin_top(6);
    if let Some(pop) = menu {
        pop.set_parent(&b);
        pop.set_position(gtk::PositionType::Bottom);
        let pop = pop.clone();
        b.connect_clicked(move |_| pop.popup());
    }
    b
}

pub fn rail_icon(name: &str, tooltip: &str, selected: bool) -> gtk::Button {
    rail_button(&icon(name, 20, 1.75, "currentColor"), tooltip, selected)
}

// ---- Page ---------------------------------------------------------------------

/// Under this width a window is narrow: the sidebar folds to the rail, pages
/// take their narrow margins and the smaller title.
pub const NARROW: i32 = 600;

/// Whether the window `w` is in is narrow (under 600 wide).
pub fn is_narrow(w: &impl IsA<gtk::Widget>) -> bool {
    w.root().map(|r| r.width()).is_some_and(|width| width > 0 && width < NARROW)
}

/// A page's side margin in the window `w` is in: 28, or 16 when narrow.
pub fn page_side(w: &impl IsA<gtk::Widget>) -> i32 {
    if is_narrow(w) { 16 } else { 28 }
}

/// The column a page sits in, the same in every app: `child` at most
/// `max_width` wide and centred, 28 at the sides and 48 at the bottom, the
/// title (the kit's `toolbar`) 56 from the window's top counting the header
/// bar. In a narrow window: 16 at the sides, the title 28 and 12 under it.
/// Put it in a `ScrolledWindow` when the page scrolls.
pub fn page_column(max_width: i32, child: &impl IsA<gtk::Widget>) -> adw::Clamp {
    let clamp = adw::Clamp::builder().maximum_size(max_width).tightening_threshold(max_width).child(child).css_classes(["page-column"]).build();
    clamp.add_tick_callback(|c, _| {
        let narrow = is_narrow(c);
        if narrow != c.has_css_class("narrow") {
            if narrow { c.add_css_class("narrow") } else { c.remove_css_class("narrow") }
        }
        glib::ControlFlow::Continue
    });
    clamp
}

// ---- Toolbar ----------------------------------------------------------------

/// The top of a page: the title (markup, so a grey part can follow it), the
/// page's controls, the round +. The title gives way first (ellipsized).
pub fn toolbar(title_markup: &str, compact: bool, controls: &[gtk::Widget], add: Option<&gtk::Button>) -> (gtk::Box, gtk::Label) {
    // 18 under it (12 when compact, or in a narrow window's page column).
    let bar = gtk::Box::builder().spacing(14).css_classes(["page-toolbar"]).build();
    let title = gtk::Label::builder().xalign(0.0).hexpand(true).ellipsize(gtk::pango::EllipsizeMode::End).css_classes(["toolbar-title"]).build();
    if compact {
        title.add_css_class("compact");
        bar.add_css_class("compact");
    }
    title.set_markup(title_markup);
    bar.append(&title);
    for c in controls {
        c.set_valign(gtk::Align::Center);
        bar.append(c);
    }
    if let Some(a) = add {
        bar.append(a);
    }
    (bar, title)
}

/// The round blue + (New event, New task, Add photos).
pub fn plus_button(tooltip: &str) -> gtk::Button {
    gtk::Button::builder().child(&icon("plus", 20, 2.2, "#ffffff")).tooltip_text(tooltip).css_classes(["plus-btn"]).valign(gtk::Align::Center).build()
}

// ---- Detail card and editor ----------------------------------------------------

/// The detail card (Calendar's event card): the title with `actions` and ✕,
/// then a box for the app's lines and icon rows. 460 wide; Esc closes.
pub fn detail_sheet(title: &str, actions: &[gtk::Widget]) -> (adw::Dialog, gtk::Box) {
    let d = adw::Dialog::builder().content_width(460).build();
    let col = sheet_column();
    let close = icon_btn("close", 19, "Close (Esc)");
    {
        let d = d.clone();
        close.connect_clicked(move |_| {
            d.close();
        });
    }
    col.append(&sheet_head(&sheet_title(title), actions, Some(&close)));
    let body = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    col.append(&body);
    let scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).max_content_height(640).child(&col).build();
    d.set_child(Some(&scroll));
    // Read-only: a click outside closes it, as a menu does.
    crate::close_on_outside_click(&d);
    crate::no_ring_on_open(&d);
    (d, body)
}

/// The editor (Calendar's event editor): the title big and editable with ✕,
/// a line under it (`under`, e.g. the calendar), a box for icon rows, then
/// Delete on the left and Save on the right. Esc cancels, Enter in the title
/// or Ctrl+Enter anywhere saves (`on_save` returns whether to close).
pub struct EditSheet {
    pub dialog: adw::Dialog,
    pub title: gtk::Entry,
    pub under: gtk::Box,
    pub body: gtk::Box,
    pub save: gtk::Button,
    pub delete: Option<gtk::Button>,
}

pub fn edit_sheet(placeholder: &str, title: &str, is_new: bool, on_save: impl Fn() -> bool + 'static, on_delete: Option<Box<dyn Fn()>>) -> EditSheet {
    let dialog = adw::Dialog::builder().content_width(460).build();
    let col = sheet_column();
    // The title field is 40 high, its text centred: 2 above the ✕ keeps the two on one line, and the column starts 3 higher.
    col.set_margin_top(SHEET_TOP - 3);
    let entry = gtk::Entry::builder().placeholder_text(placeholder).text(title).hexpand(true).css_classes(["sheet-title-edit"]).build();
    let close = icon_btn("close", 19, "Cancel (Esc)");
    close.set_margin_top(2);
    {
        let d = dialog.clone();
        close.connect_clicked(move |_| {
            d.close();
        });
    }
    col.append(&sheet_head(&entry, &[], Some(&close)));
    let under = gtk::Box::builder().spacing(6).margin_top(4).margin_bottom(8).build();
    col.append(&under);
    let body = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
    col.append(&body);
    let on_save: Rc<dyn Fn() -> bool> = Rc::new(on_save);
    let delete = match (on_delete, is_new) {
        (Some(f), false) => {
            let b = btn("Delete", None, &["danger"]);
            let d = dialog.clone();
            b.connect_clicked(move |_| {
                d.close();
                f();
            });
            Some(b)
        }
        _ => None,
    };
    let cancel = btn("Cancel", None, &[]);
    {
        let d = dialog.clone();
        cancel.connect_clicked(move |_| {
            d.close();
        });
    }
    let save = btn(if is_new { "Add" } else { "Save" }, None, &["primary"]);
    let run = {
        let (d, f) = (dialog.clone(), on_save.clone());
        Rc::new(move || {
            if f() {
                d.close();
            }
        })
    };
    {
        let r = run.clone();
        save.connect_clicked(move |_| r());
        let r = run.clone();
        entry.connect_activate(move |_| r());
    }
    col.append(&sheet_actions(delete.as_ref(), Some(&cancel), &save));
    // Ctrl+Enter saves from anywhere in the editor.
    let keys = gtk::ShortcutController::new();
    {
        let r = run.clone();
        keys.add_shortcut(gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string("<Control>Return"),
            Some(gtk::CallbackAction::new(move |_, _| {
                r();
                glib::Propagation::Stop
            })),
        ));
    }
    col.add_controller(keys);
    let scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).max_content_height(640).child(&col).build();
    dialog.set_child(Some(&scroll));
    crate::no_ring_on_open(&dialog);
    EditSheet { dialog, title: entry, under, body, save, delete }
}

// ---- Sheet parts ------------------------------------------------------------------

/// How far a sheet's column starts from its top: the title line is as tall as
/// the 36 buttons beside it, so its capitals land 22 from the edge, like the
/// 22 at the sides.
pub const SHEET_TOP: i32 = 14;

/// A sheet's column: 22 at the sides and the bottom, `SHEET_TOP` at the top.
pub fn sheet_column() -> gtk::Box {
    gtk::Box::builder().orientation(gtk::Orientation::Vertical).margin_top(SHEET_TOP).margin_bottom(22).margin_start(22).margin_end(22).build()
}

/// A sheet's title (22 semibold, wraps).
pub fn sheet_title(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).wrap(true).wrap_mode(gtk::pango::WrapMode::WordChar).css_classes(["sheet-title"]).build()
}

/// A sheet's title line: `title`, then `actions` (36 icon buttons) and the ✕,
/// all on the title's first line however many lines it wraps to; the ✕'s
/// glyph on the sheet's 22 edge.
pub fn sheet_head(title: &impl IsA<gtk::Widget>, actions: &[gtk::Widget], close: Option<&gtk::Button>) -> gtk::Box {
    let head = gtk::Box::builder().spacing(4).css_classes(["sheet-head"]).build();
    title.set_valign(gtk::Align::Start);
    title.set_hexpand(true);
    head.append(title);
    for a in actions {
        a.set_valign(gtk::Align::Start);
        head.append(a);
    }
    if let Some(c) = close {
        c.set_valign(gtk::Align::Start);
        c.add_css_class("edge-end");
        head.append(c);
    }
    head
}

/// An edit or form sheet's buttons (40 high), 18 under the content:
/// `delete` alone on the left, Cancel then the primary on the right.
pub fn sheet_actions(delete: Option<&gtk::Button>, cancel: Option<&gtk::Button>, primary: &gtk::Button) -> gtk::Box {
    let row = gtk::Box::builder().spacing(10).margin_top(18).build();
    if let Some(d) = delete {
        row.append(d);
    }
    row.append(&gtk::Box::builder().hexpand(true).build());
    if let Some(c) = cancel {
        row.append(c);
    }
    row.append(primary);
    row
}

/// A question's buttons, 18 under the text: full width, 50 high, one under
/// the other, the primary first and Cancel (a quiet 50 button) last.
pub fn confirm_actions(buttons: &[gtk::Button]) -> gtk::Box {
    let col = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).margin_top(18).build();
    for b in buttons {
        b.add_css_class("lg");
        b.set_hexpand(true);
        col.append(b);
    }
    col
}

// ---- Empty state and list rows ---------------------------------------------------

/// An empty list or library: an icon in a soft tile, a line, maybe one button.
pub fn empty_state(icon_name: &str, headline: &str, color: &str, action: Option<&gtk::Button>) -> gtk::Box {
    empty_state_with(icon_name, headline, "", color, action)
}

/// `empty_state` with a line under the headline that says what to do.
pub fn empty_state_with(icon_name: &str, headline: &str, detail: &str, color: &str, action: Option<&gtk::Button>) -> gtk::Box {
    let b = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).halign(gtk::Align::Center).margin_top(56).margin_bottom(56).build();
    let tile = gtk::Box::builder().halign(gtk::Align::Center).css_classes(["empty-tile"]).build();
    let i = icon(icon_name, 28, 1.75, color);
    i.set_hexpand(true);
    i.set_vexpand(true);
    tile.append(&i);
    // An explicit no, so the icon's expand doesn't stretch the tile (or the page).
    tile.set_hexpand(false);
    tile.set_vexpand(false);
    b.append(&tile);
    b.append(&gtk::Label::builder().label(headline).css_classes(["empty-headline"]).build());
    if !detail.is_empty() {
        b.append(&gtk::Label::builder().label(detail).wrap(true).justify(gtk::Justification::Center).max_width_chars(40).css_classes(["empty-detail"]).build());
    }
    if let Some(a) = action {
        a.set_halign(gtk::Align::Center);
        a.set_margin_top(8);
        b.append(a);
    }
    b
}

/// A row of a list (Tasks' tasks): `leading` (a tick, a dot; 20 wide), then
/// `body`, `trailing`; 11 above and below, 8 at the sides, and a hairline
/// under it from where the body starts (none with `last`).
pub fn list_row(leading: Option<&gtk::Widget>, body: &impl IsA<gtk::Widget>, trailing: Option<&gtk::Widget>, last: bool) -> gtk::Box {
    let row = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["item-row"]).build();
    let line = gtk::Box::builder().spacing(16).css_classes(["item-line"]).build();
    if let Some(l) = leading {
        let slot = gtk::Box::builder().width_request(20).valign(gtk::Align::Start).css_classes(["item-lead"]).build();
        l.set_halign(gtk::Align::Center);
        slot.append(l);
        line.append(&slot);
    }
    body.set_hexpand(true);
    line.append(body);
    if let Some(tr) = trailing {
        tr.set_valign(gtk::Align::Center);
        line.append(tr);
    }
    row.append(&line);
    if !last {
        // From the body's start: 8 + the 20 leading + 16.
        row.append(&gtk::Separator::builder().margin_start(if leading.is_some() { 44 } else { 8 }).css_classes(["item-divider"]).build());
    }
    row
}

/// A list row with a title (17) and an optional grey line (13) as its body.
pub fn item_row(leading: Option<&gtk::Widget>, title: &str, detail: &str, done: bool, trailing: Option<&gtk::Widget>, last: bool) -> gtk::Box {
    let text = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(2).build();
    let t = gtk::Label::builder().label(title).xalign(0.0).wrap(true).lines(2).ellipsize(gtk::pango::EllipsizeMode::End).css_classes(["item-title"]).build();
    if done {
        t.add_css_class("done");
    }
    text.append(&t);
    if !detail.is_empty() {
        text.append(&gtk::Label::builder().label(detail).xalign(0.0).ellipsize(gtk::pango::EllipsizeMode::End).css_classes(["item-detail"]).build());
    }
    list_row(leading, &text, trailing, last)
}

// ---- Tints ------------------------------------------------------------------------

/// What kind of item something is, for a quiet shade of its colour.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct TintKind {
    pub repeating: bool,
    pub joinable: bool,
    pub all_day: bool,
    pub past: bool,
    pub declined: bool,
    pub tentative: bool,
}

impl TintKind {
    /// From the core's fields: repeats, join, past, answer, solid / row (all-day).
    pub fn of(e: &Value) -> TintKind {
        let t = |k: &str| e[k] == Value::Bool(true);
        TintKind {
            repeating: t("repeats"),
            joinable: t("join"),
            all_day: t("solid") || t("row"),
            past: t("past"),
            declined: e["answer"] == "no",
            tentative: e["answer"] == "maybe",
        }
    }
}

/// How much of the colour fills the item, how strong its edge is, how faded it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub fill: f64,
    pub edge: f64,
    pub fade: f64,
}

/// A meeting to join a little deeper, a repeating one lighter with a softer
/// edge, all-day a touch lighter, past and declined faded. Subtle on purpose.
pub fn tint(k: TintKind) -> Tint {
    let mut fill = if k.all_day { 0.22 } else { 0.24 };
    if k.joinable {
        fill += 0.08;
    } else if k.repeating {
        fill -= 0.09;
    }
    Tint { fill, edge: if k.repeating { 0.55 } else { 1.0 }, fade: if k.declined { 0.45 } else if k.past { 0.6 } else { 1.0 } }
}
