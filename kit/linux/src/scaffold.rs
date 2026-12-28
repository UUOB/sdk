//! The frames every app is built in, taken from Calendar's (docs/design.md):
//! the sidebar (open or closed) under one header row, the toolbar, the detail card and the
//! editor, the empty state, list rows, the quiet tints, and the keys every
//! app answers to. Each app puts its own rows inside.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use relm4::adw::prelude::*;
use relm4::{adw, gtk, gtk::glib};
use serde_json::Value;

use crate::{btn, icon, icon_btn};

pub(crate) const CSS: &str = "
.sidebar-col { background: @uuob_rail; }
/* P25: one header row at the window's top, $HEADER high, over the sidebar and the content alike: the
   sidebar toggle first at its left, the page's actions, the window's buttons; its controls ($TOP_CONTROL,
   P28) centred in it. The page's title row starts $UNDER_HEADER under it, the first sidebar row $SIDEBAR_TOP. */
.sidebar-col headerbar, .sidebar-peek headerbar, .scaffold-content toolbarview > .top-bar headerbar { min-height: $HEADER; padding-top: 0; padding-bottom: 0; }
.sidebar-col headerbar > windowhandle > box, .sidebar-peek headerbar > windowhandle > box, .scaffold-content toolbarview > .top-bar headerbar > windowhandle > box { min-height: $HEADER; padding: 0 6px; }
.scaffold-lead windowcontrols { margin: 0 6px 0 5px; }
.scaffold-lead windowcontrols button, .scaffold-content toolbarview > .top-bar headerbar windowcontrols button { min-height: 24px; min-width: 24px; padding-top: 0; padding-bottom: 0; margin-top: 0; margin-bottom: 0; }
/* the header row's own controls: $TOP_CONTROL (the toggle, an icon button, the round +, a segmented control) */
button.icon-btn.top, .scaffold-content toolbarview > .top-bar headerbar button.icon-btn, .scaffold-content toolbarview > .top-bar headerbar button.plus-btn, .scaffold-content toolbarview > .top-bar headerbar menubutton > button { min-width: $TOP_CONTROL; min-height: $TOP_CONTROL; }
.scaffold-content toolbarview > .top-bar headerbar .segmented { padding: 2px; min-height: 29px; }
.scaffold-content toolbarview > .top-bar headerbar .segmented > button { min-height: 29px; font-size: $TEXT; }
/* a text button on the header row (Today, an update): $TOP_CONTROL with $TEXT text, over .sm (P31) */
.scaffold-content toolbarview > .top-bar headerbar button.btn, .scaffold-lead button.btn { min-height: $TOP_CONTROL; padding: 0 12px; font-size: $TEXT; }
/* P27: the first sidebar row 24 under the toggle's foot ($SIDEBAR_TOP under the header row), room to breathe */
.sidebar-inner { padding: $SIDEBAR_TOP 10px 10px; }
.sidebar-foot { margin: 0 10px 10px; }
.sidebar-col headerbar, .sidebar-peek headerbar { background: none; box-shadow: none; }
.sidebar-peek { box-shadow: 0 0 24px rgba(0,0,0,0.3); }
/* Under the narrow peek sidebar: the page dimmed, so the sidebar reads as on top (a click on it closes the peek). */
button.peek-dim { background: rgba(0,0,0,0.32); border-radius: 0; box-shadow: none; border: none; }
button.peek-dim:hover, button.peek-dim:active { background: rgba(0,0,0,0.32); }
/* Rows $ROW apart, 10 in from the sidebar's sides; the icon ($GLYPH, or a $SIDE_TILE tile) centred in a 24 column. */
button.sidebar-row { min-height: $ROW; padding: 0 8px; border-radius: 8px; background: none; box-shadow: none; }
button.sidebar-row:hover { background: alpha(@window_fg_color, 0.06); }
button.sidebar-row.selected { background: alpha(@window_fg_color, 0.1); }
button.sidebar-row .sidebar-title { font-size: $TEXT; font-weight: 500; }
button.sidebar-row.selected .sidebar-title { font-weight: 600; }
button.sidebar-row .dim-label { font-size: $SECONDARY; }
.toolbar-title { font-size: $TITLE; font-weight: 700; letter-spacing: -0.75px; }
.toolbar-title.compact, .page-column.narrow .toolbar-title { font-size: $TITLE_NARROW; letter-spacing: -0.6px; }
/* a page's title on the header row (`set_bar_title`): the compact size */
.scaffold-bar-title .toolbar-title { font-size: $TITLE_NARROW; letter-spacing: -0.6px; }
.page-toolbar { margin-bottom: 16px; }
.page-toolbar.compact, .page-column.narrow .page-toolbar { margin-bottom: 12px; }
/* The page column (`page_column`): $SIDE at the sides, 48 at the bottom; $SIDE_NARROW in a narrow window.
   Its title row starts $UNDER_HEADER under the header row. */
.page-column { padding: $UNDER_HEADER $SIDE 48px; }
.page-column.narrow { padding: $UNDER_HEADER $SIDE_NARROW 48px; }
button.plus-btn { min-width: $CONTROL; min-height: $CONTROL; padding: 0; border-radius: 999px; background: @uuob_accent; color: white; }
/* hover: lighter, over whatever tint the app gives it */
button.plus-btn:hover { background-image: linear-gradient(alpha(white, 0.14), alpha(white, 0.14)); }
.sheet-title { font-size: $SHEET_TITLE; font-weight: 600; letter-spacing: -0.4px; }
/* A sheet's title: its first line centred on the $CONTROL buttons beside it (`sheet_head`). */
.sheet-head > .sheet-title { margin-top: 2px; }
/* P34: a sheet with ✕: the title's capitals 40 under the sheet's top (SHEET_TOP 12 + 23 + the 20 px title's
   5 above its capitals; the 32 title field's text has 9), and ✕ (with any action before it) in the top-right
   corner, its 32 box 10 in from both edges (the head starts SHEET_TOP down, 20 in). */
.sheet-head.with-close > .sheet-title { margin-top: 23px; }
.sheet-head.with-close > entry.sheet-title-edit { margin-top: 19px; }
.sheet-corner { margin-top: -2px; margin-right: -10px; }
entry.sheet-title-edit { font-size: $SHEET_TITLE; font-weight: 600; letter-spacing: -0.4px; background: none; border: none; box-shadow: none; outline: none; padding: 0; min-height: $CONTROL; }
.empty-tile { min-width: 52px; min-height: 52px; border-radius: 15px; background: @uuob_surface2; }
.empty-headline { font-size: 16px; font-weight: 600; color: @uuob_text2; }
.empty-detail { font-size: $TEXT; color: @uuob_text2; }
.item-row { border-radius: 8px; }
.item-row:hover { background: alpha(@window_fg_color, 0.04); }
/* the shade covers the row hairline to hairline: the row's own hairline hides under it */
.item-row:hover > .item-divider { opacity: 0; }
.item-line { padding: 9px 8px; }
/* P23: the leading mark (20) in a 44 click area round it; the margin takes the 12 back, so nothing moves */
.item-lead { min-width: 20px; padding: 12px; margin: -12px; }
.item-divider { background: @uuob_line; min-height: 1px; }
/* P29: a list row's title 16, its grey lines (notes, date and list) 14; 4 under the title, 3 between grey lines */
.item-title { font-size: 16px; }
.item-title.done { color: @uuob_text3; text-decoration: line-through; }
.item-detail { font-size: 14px; color: @uuob_text2; }
.item-title + .item-detail { margin-top: 4px; }
.item-detail + .item-detail { margin-top: 3px; }
/* a sheet's Cancel / Save row: 34 (P28) */
.sheet-actions > button.btn, button.btn.sheet-btn { min-height: 34px; }
.key-cap { font-size: 13px; font-weight: 500; color: @uuob_text2; background: @uuob_surface2; border-radius: 6px; padding: 2px 7px; }
";

// ---- Sidebar ----------------------------------------------------------------

/// The sidebar and the rest of the window, under one header row (P25).
/// The sidebar is open or closed, nothing between:
/// - open: 180 to 400 (220 at first), its edge drags; dragged narrower than
///   half of 180 it closes when let go;
/// - closed: the content takes the window; the left edge drags it back out.
///
/// The toggle (Ctrl+Alt+S) is the first thing at the left of the header row,
/// in the same spot open or closed. The header row over the content holds
/// the page's actions (`set_start`, `set_center`, `set_end`) by the window's
/// buttons. Below 600 wide the sidebar starts closed, and the toggle shows it
/// over the content. What was chosen is kept in the app's config folder.
pub struct SidebarScaffold {
    root: gtk::Overlay,
    toggle: Rc<dyn Fn()>,
    close: Rc<dyn Fn()>,
    footer: gtk::Box,
    header_start: gtk::Box,
    start: gtk::Box,
    center: gtk::Box,
    end: gtk::Box,
    bar: Rc<RefCell<Option<BarTitle>>>,
}

/// A page's title that goes up on the header row when there is room (`set_bar_title`).
struct BarTitle {
    title: gtk::Widget,
    home: gtk::Box,
    hexpand: bool,
    on_change: Box<dyn Fn(bool)>,
}

/// The content width from which a page's title sits on the header row (sidebar open).
// shortcut: fixed 720 threshold, measure the parts if titles get longer
pub const TITLE_ON_BAR: i32 = 720;

/// Where the toggle sits: as far from the window's left edge as from its top
/// edge (P27), centred in the header row as GTK centres: (52 − 33) / 2 = 9.
const TOGGLE_X: i32 = crate::size::TOP_INSET;
/// The header bars' own padding at their sides (`padding: 0 6px`).
const HEAD_PAD: i32 = 6;

impl SidebarScaffold {
    /// `app`: the app's id, for where the choice is kept. `sidebar` is just its
    /// rows: the scaffold gives it the header row on top, its top and side room,
    /// and scrolls it. `content` is the page under the header row.
    pub fn new(app: &str, sidebar: &impl IsA<gtk::Widget>, content: &impl IsA<gtk::Widget>) -> SidebarScaffold {
        let dir = glib::user_config_dir().join(format!("app.uuob.{app}"));
        // (A `sidebar-folded` file from before P25, when there was a rail, is no longer read: such a sidebar opens.)
        let hidden_file = dir.join("sidebar-hidden");
        let width_file = dir.join("sidebar-width");
        let hidden = Rc::new(Cell::new(hidden_file.exists()));
        let wide = Rc::new(Cell::new(std::fs::read_to_string(&width_file).ok().and_then(|t| t.trim().parse::<i32>().ok()).unwrap_or(220).clamp(MIN_WIDE, MAX_WIDE)));
        // The shape while the edge is dragged; kept only when it's let go.
        let live: Rc<Cell<Option<Fold>>> = Rc::new(Cell::new(None));
        let narrow = Rc::new(Cell::new(false));
        let peek = Rc::new(Cell::new(false));

        // The toggle and the app's header button (Update) after it: one overlay at
        // the window's top left, over whichever header bar is there. `room` is how far
        // they reach from the window's left, and 8 more: the sidebar is never narrower,
        // and with it closed the content's header bar keeps that clear (`content_reserve`).
        // The desktop may keep the window's buttons on the left: they come first then, the
        // toggle 14 after them, and the header button joins the page's actions, as on the Mac (`place`).
        let controls = gtk::WindowControls::builder().side(gtk::PackType::Start).valign(gtk::Align::Center).build();
        let toggle_btn = icon_btn("sidebar", crate::size::GLYPH, "Toggle sidebar (Ctrl+Alt+S)");
        toggle_btn.add_css_class("top");
        let header_start = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).build();
        let lead = gtk::Box::builder().spacing(8).css_classes(["scaffold-lead"]).halign(gtk::Align::Start).valign(gtk::Align::Start).margin_start(TOGGLE_X).margin_top(crate::size::TOP_INSET).build();
        lead.append(&controls);
        lead.append(&toggle_btn);
        lead.append(&header_start);
        let room = Rc::new(Cell::new(TOGGLE_X + crate::size::TOP_CONTROL + 8));

        let column = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(false).css_classes(["sidebar-col"]).build();
        let header = adw::HeaderBar::builder().show_title(false).show_start_title_buttons(false).show_end_title_buttons(false).build();
        column.append(&header);
        let side_inner = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["sidebar-inner"]).build();
        side_inner.append(sidebar);
        // `External`: the sidebar is exactly as wide as chosen, whatever its rows would like.
        let side_scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::External).vexpand(true).width_request(220).child(&side_inner).build();
        column.append(&side_scroll);
        // The sidebar's foot (`set_footer`): Settings, a note.
        let footer = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["sidebar-foot"]).build();
        column.append(&footer);

        // The content under its header row: the page's actions, the window's buttons.
        let start = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).build();
        let center = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).build();
        let end = gtk::Box::builder().spacing(6).valign(gtk::Align::Center).build();
        let content_reserve = gtk::Box::builder().width_request(room.get() - HEAD_PAD).build();
        let start_line = gtk::Box::builder().spacing(0).build();
        start_line.append(&content_reserve);
        // The page's title, when it is up here: at the page's left margin over a full-width page
        // column, 12 clear of the centred controls (the bar's own 6 and 6 more).
        // (2 down: a centred line box puts the capitals 1 high; this centres them on the row.)
        let bar_title = gtk::Box::builder().valign(gtk::Align::Center).margin_top(2).margin_start(crate::size::SIDE - HEAD_PAD).margin_end(6).css_classes(["scaffold-bar-title"]).visible(false).build();
        start_line.append(&bar_title);
        start_line.append(&start);
        let content_header = adw::HeaderBar::builder().show_start_title_buttons(false).title_widget(&center).build();
        content_header.pack_start(&start_line);
        let end_line = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        end_line.append(&end);
        content_header.pack_end(&end_line);
        let view = adw::ToolbarView::new();
        view.add_top_bar(&content_header);
        view.set_content(Some(content));

        let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        row.append(&column);
        let line = gtk::Separator::new(gtk::Orientation::Vertical);
        row.append(&line);
        // The content can be narrower than it would like, so the window can always
        // shrink (it scrolls sideways rather than holding the window wide).
        view.set_hexpand(true);
        let holder = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::External).vscrollbar_policy(gtk::PolicyType::Never).hexpand(true).child(&view).css_classes(["scaffold-content"]).build();
        row.append(&holder);
        let root = gtk::Overlay::builder().child(&row).build();

        // The sidebar over the content, in a narrow window.
        let dim = gtk::Button::builder().css_classes(["flat"]).hexpand(true).vexpand(true).build();
        dim.add_css_class("peek-dim");
        let peek_col = gtk::Box::builder().orientation(gtk::Orientation::Vertical).halign(gtk::Align::Start).css_classes(["sidebar-col", "sidebar-peek"]).build();
        let peek_header = adw::HeaderBar::builder().show_title(false).show_start_title_buttons(false).show_end_title_buttons(false).build();
        peek_col.append(&peek_header);
        let peek_foot = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        peek_col.append(&peek_foot);
        // The edge to drag: a strip over the line, moved with the sidebar. The drag
        // itself is the window's (`root`'s), so it goes on past the strip.
        let edge = gtk::Box::builder().width_request(8).halign(gtk::Align::Start).vexpand(true).build();
        edge.set_cursor_from_name(Some("col-resize"));
        root.add_overlay(&edge);
        root.add_overlay(&dim);
        root.add_overlay(&peek_col);
        root.add_overlay(&lead);
        dim.set_visible(false);
        peek_col.set_visible(false);

        let apply: Rc<dyn Fn()> = {
            let (column, side_scroll, peek_col, dim, footer, peek_foot) = (column.clone(), side_scroll.clone(), peek_col.clone(), dim.clone(), footer.clone(), peek_foot.clone());
            let (line, edge, root, content_reserve) = (line.clone(), edge.clone(), root.clone(), content_reserve.clone());
            let (hidden, wide, live, narrow, peek, room) = (hidden.clone(), wide.clone(), live.clone(), narrow.clone(), peek.clone(), room.clone());
            Rc::new(move || {
                let shape = live.get().unwrap_or_else(|| settled(hidden.get(), narrow.get(), wide.get(), root.width()));
                let open = shape != Fold::Hidden;
                let width = if open { shape.width().max(room.get()) } else { 0 };
                column.set_visible(open);
                line.set_visible(open);
                // Closed, the content's header row starts at the window's left: it keeps the toggle's room.
                content_reserve.set_visible(!open);
                content_reserve.set_width_request(room.get() - HEAD_PAD);
                edge.set_margin_start((width - 4).max(0));
                column.set_width_request(width);
                let show_peek = narrow.get() && peek.get();
                side_scroll.set_width_request(if show_peek { wide.get().min(root.width() - 48).max(MIN_WIDE).max(room.get()) } else { width.max(MIN_WIDE) });
                // The one sidebar moves into the overlay while it is shown there, its foot with it.
                let in_peek = side_scroll.parent().is_some_and(|p| p == peek_col.clone().upcast::<gtk::Widget>());
                if show_peek && !in_peek {
                    column.remove(&side_scroll);
                    peek_col.insert_child_after(&side_scroll, peek_col.first_child().as_ref());
                    column.remove(&footer);
                    peek_foot.append(&footer);
                } else if !show_peek && in_peek {
                    peek_col.remove(&side_scroll);
                    column.insert_child_after(&side_scroll, column.first_child().as_ref());
                    peek_foot.remove(&footer);
                    column.append(&footer);
                }
                peek_col.set_visible(show_peek);
                dim.set_visible(show_peek);
            })
        };
        // The window's buttons on the left, on the right or on both sides, as the desktop has them.
        let place: Rc<dyn Fn()> = {
            let (controls, lead, header_start, end_line) = (controls.clone(), lead.clone(), header_start.clone(), end_line.clone());
            Rc::new(move || {
                let left = !controls.is_empty();
                let layout = controls.settings().gtk_decoration_layout().unwrap_or_default();
                let right = layout.split_once(':').is_some_and(|(_, r)| r.split(',').any(|b| matches!(b.trim(), "minimize" | "maximize" | "close")));
                controls.set_visible(left);
                // With buttons on both sides there is no room for it by the page's actions.
                let home = if left && !right { &end_line } else { &lead };
                if header_start.parent().as_ref() != Some(home.upcast_ref()) {
                    if let Some(p) = header_start.parent().and_downcast::<gtk::Box>() {
                        p.remove(&header_start);
                    }
                    if home == &end_line { home.prepend(&header_start) } else { home.append(&header_start) }
                }
                // None on the right: the actions are as far from the window's edge as from its top.
                end_line.set_margin_end(if right { 0 } else { TOGGLE_X - HEAD_PAD });
            })
        };
        place();
        let p = place.clone();
        controls.connect_empty_notify(move |_| p());
        controls.settings().connect_gtk_decoration_layout_notify(move |_| place());
        // The header button (Update) and the window's buttons come and go.
        {
            let (lead, header_start, end, room, apply) = (lead.clone(), header_start.clone(), end.clone(), room.clone(), apply.clone());
            root.add_tick_callback(move |_, _| {
                header_start.set_visible(header_start.first_child().is_some_and(|c| c.get_visible()));
                let by_actions = header_start.parent().as_ref() != Some(lead.upcast_ref()) && end.width() > 0;
                header_start.set_margin_end(if by_actions { 6 } else { 0 });
                let r = TOGGLE_X + lead.width() + 8;
                if lead.width() > 0 && room.replace(r) != r {
                    apply();
                }
                glib::ControlFlow::Continue
            });
        }
        let toggle: Rc<dyn Fn()> = {
            let (hidden, narrow, peek, apply, hidden_file) = (hidden.clone(), narrow.clone(), peek.clone(), apply.clone(), hidden_file.clone());
            Rc::new(move || {
                if narrow.get() {
                    peek.set(!peek.get());
                } else {
                    hidden.set(!hidden.get());
                    mark(&hidden_file, hidden.get());
                }
                apply();
            })
        };
        {
            let t = toggle.clone();
            toggle_btn.connect_clicked(move |_| t());
            let (peek, apply) = (peek.clone(), apply.clone());
            dim.connect_clicked(move |_| {
                peek.set(false);
                apply();
            });
        }
        // Dragging the edge (wide windows): the pointer's distance from the window's
        // left is the width, kept when it's let go.
        {
            let drag = gtk::GestureDrag::new();
            let start_x = Rc::new(Cell::new(0.0));
            {
                let (start_x, edge, narrow) = (start_x.clone(), edge.clone(), narrow.clone());
                drag.connect_drag_begin(move |g, x, _| {
                    let at = edge.margin_start() as f64;
                    if narrow.get() || x < at - 2.0 || x > at + 10.0 {
                        g.set_state(gtk::EventSequenceState::Denied);
                        return;
                    }
                    g.set_state(gtk::EventSequenceState::Claimed);
                    start_x.set(x);
                });
            }
            {
                let (start_x, live, root, apply) = (start_x.clone(), live.clone(), root.clone(), apply.clone());
                drag.connect_drag_update(move |_, dx, _| {
                    live.set(Some(fold_at(start_x.get() + dx, root.width())));
                    apply();
                });
            }
            {
                let (live, hidden, wide, apply) = (live.clone(), hidden.clone(), wide.clone(), apply.clone());
                let (hidden_file, width_file) = (hidden_file.clone(), width_file.clone());
                drag.connect_drag_end(move |_, _, _| {
                    let Some(shape) = live.take() else { return };
                    match shape {
                        Fold::Hidden => hidden.set(true),
                        Fold::Open(w) => {
                            hidden.set(false);
                            wide.set(w);
                            let _ = std::fs::create_dir_all(width_file.parent().unwrap_or(std::path::Path::new(".")));
                            let _ = std::fs::write(&width_file, w.to_string());
                        }
                    }
                    mark(&hidden_file, hidden.get());
                    apply();
                });
            }
            root.add_controller(drag);
        }
        // Below 600 wide the sidebar is closed (the toggle shows it over the content).
        {
            let (narrow, peek, apply) = (narrow.clone(), peek.clone(), apply.clone());
            root.add_tick_callback(move |w, _| {
                let n = w.width() > 0 && w.width() < NARROW;
                if n != narrow.get() {
                    narrow.set(n);
                    peek.set(false);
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
        // The page's title on the header row while the sidebar is open (not over the content, not
        // closed) and the content is at least TITLE_ON_BAR wide; back in its own row otherwise.
        let bar: Rc<RefCell<Option<BarTitle>>> = Rc::new(RefCell::new(None));
        {
            let (bar, column, holder) = (bar.clone(), column.clone(), holder.clone());
            let on_bar = Cell::new(false);
            root.add_tick_callback(move |_, _| {
                let fits = column.is_visible() && holder.width() >= TITLE_ON_BAR;
                if fits != on_bar.get()
                    && let Some(b) = bar.borrow().as_ref()
                {
                    on_bar.set(fits);
                    if let Some(p) = b.title.parent().and_downcast::<gtk::Box>() {
                        p.remove(&b.title);
                    }
                    if fits {
                        b.title.set_hexpand(false);
                        bar_title.append(&b.title);
                    } else {
                        b.title.set_hexpand(b.hexpand);
                        b.home.append(&b.title);
                    }
                    bar_title.set_visible(fits);
                    (b.on_change)(fits);
                }
                glib::ControlFlow::Continue
            });
        }
        apply();
        SidebarScaffold { root, toggle, close, footer, header_start, start, center, end, bar }
    }

    pub fn widget(&self) -> gtk::Widget {
        self.root.clone().upcast()
    }

    /// The sidebar's foot: a `sidebar_row` (Settings) lines up with the rows
    /// above, a note sits under their icons.
    pub fn set_footer(&self, widget: &impl IsA<gtk::Widget>) {
        put(&self.footer, widget);
        // A button there (Settings) closes the sidebar shown over the content, as a row does.
        fn each_button(w: &gtk::Widget, close: &Rc<dyn Fn()>) {
            if let Some(b) = w.downcast_ref::<gtk::Button>() {
                let close = close.clone();
                b.connect_clicked(move |_| close());
            }
            let mut c = w.first_child();
            while let Some(x) = c {
                each_button(&x, close);
                c = x.next_sibling();
            }
        }
        each_button(widget.as_ref(), &self.close);
    }

    /// A button right after the toggle (the Update button), open or closed.
    pub fn set_header(&self, widget: &impl IsA<gtk::Widget>) {
        put(&self.header_start, widget);
    }

    /// The page's actions in the header row: after the toggle (`set_start`),
    /// centred over the content (`set_center`, e.g. a view switcher) and at
    /// the right by the window's buttons (`set_end`, e.g. the round +). Each
    /// replaces what was there; call again when the page changes. A page with
    /// none passes an empty box.
    pub fn set_start(&self, widget: &impl IsA<gtk::Widget>) {
        put(&self.start, widget);
    }

    pub fn set_center(&self, widget: &impl IsA<gtk::Widget>) {
        put(&self.center, widget);
    }

    pub fn set_end(&self, widget: &impl IsA<gtk::Widget>) {
        put(&self.end, widget);
    }

    /// Lets the page's `title` (a `toolbar-title`, the only child of `home`, its
    /// place in the page) go up to the header row's left end, at the compact
    /// size, while the sidebar is open and the content is at least
    /// `TITLE_ON_BAR` wide. `on_change(true)` says it is up there, so the page
    /// can drop its own title row; `on_change(false)` that it is back in `home`.
    pub fn set_bar_title(&self, title: &impl IsA<gtk::Widget>, home: &gtk::Box, on_change: impl Fn(bool) + 'static) {
        let title = title.clone().upcast::<gtk::Widget>();
        let hexpand = title.hexpands();
        *self.bar.borrow_mut() = Some(BarTitle { title, home: home.clone(), hexpand, on_change: Box::new(on_change) });
    }

    /// Opens or closes the sidebar (the Toggle Sidebar shortcut).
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

#[derive(Clone, Copy, PartialEq)]
enum Fold {
    Hidden,
    Open(i32),
}

impl Fold {
    fn width(self) -> i32 {
        match self {
            Fold::Hidden => 0,
            Fold::Open(w) => w,
        }
    }
}

/// The sidebar's width, never leaving the content less than 360.
fn clamp_wide(w: i32, window: i32) -> i32 {
    let most = if window > 0 { (window - 360).min(MAX_WIDE) } else { MAX_WIDE };
    w.min(most).max(MIN_WIDE)
}

/// What's kept: closed, or open as wide as chosen; closed below 600.
fn settled(hidden: bool, narrow: bool, wide: i32, window: i32) -> Fold {
    if hidden || narrow {
        Fold::Hidden
    } else {
        Fold::Open(clamp_wide(wide, window))
    }
}

/// The pointer's distance from the window's left, as a shape: short of half
/// the narrowest sidebar it's closed.
fn fold_at(x: f64, window: i32) -> Fold {
    let x = x.round() as i32;
    if x < MIN_WIDE / 2 {
        Fold::Hidden
    } else {
        Fold::Open(clamp_wide(x, window))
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
    // 24: a list's coloured tile (24) or a line icon (18), centred on one line.
    let slot = gtk::Box::builder().orientation(gtk::Orientation::Vertical).width_request(crate::size::SIDE_TILE).valign(gtk::Align::Center).build();
    if let Some(l) = leading {
        l.set_halign(gtk::Align::Center);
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

/// The sidebar's "add" row: at the end of the list, a + in the icon column
/// and a label ("New list", "Add calendar…"), a row like the others.
/// With a `menu`, a click opens it under the row instead (e.g. new,
/// subscribe, import); without one, the app connects `clicked`.
pub fn sidebar_add_row(label: &str, menu: Option<&gtk::Popover>) -> gtk::Button {
    let b = sidebar_row(Some(icon("plus", crate::size::GLYPH, 2.0, "text2").upcast_ref()), label, None, false);
    b.add_css_class("sidebar-add");
    if let Some(pop) = menu {
        pop.set_parent(&b);
        pop.set_position(gtk::PositionType::Bottom);
        let pop = pop.clone();
        b.connect_clicked(move |_| pop.popup());
    }
    b
}

// ---- Page ---------------------------------------------------------------------

/// Under this width a window is narrow: the sidebar starts closed, pages
/// take their narrow margins and the smaller title.
pub const NARROW: i32 = 600;

/// Whether the window `w` is in is narrow (under 600 wide).
pub fn is_narrow(w: &impl IsA<gtk::Widget>) -> bool {
    w.root().map(|r| r.width()).is_some_and(|width| width > 0 && width < NARROW)
}

/// A page's side margin in the window `w` is in: 24, or 16 when narrow.
pub fn page_side(w: &impl IsA<gtk::Widget>) -> i32 {
    if is_narrow(w) { crate::size::SIDE_NARROW } else { crate::size::SIDE }
}

/// The column a page sits in, the same in every app: `child` at most
/// `max_width` wide and centred, 24 at the sides and 48 at the bottom, the
/// title row (the kit's `toolbar`) 16 under the header row. In a narrow
/// window: 16 at the sides, the title 24 and 12 under it.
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
    // 16 under it (12 when compact, or in a narrow window's page column).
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
    gtk::Button::builder().child(&icon("plus", crate::size::GLYPH, 2.2, "#ffffff")).tooltip_text(tooltip).css_classes(["plus-btn"]).valign(gtk::Align::Center).build()
}

// ---- Detail card and editor ----------------------------------------------------

/// The detail card (Calendar's event card): the title with `actions` and ✕,
/// then a box for the app's lines and icon rows. 460 wide; Esc closes.
pub fn detail_sheet(title: &str, actions: &[gtk::Widget]) -> (adw::Dialog, gtk::Box) {
    let d = adw::Dialog::builder().content_width(460).build();
    let col = sheet_column();
    let close = icon_btn("close", crate::size::GLYPH, "Close (Esc)");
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
    // The title field's capitals 40 under the sheet's top and ✕ in its corner: `sheet_head` with a close (P34).
    col.set_margin_top(SHEET_TOP);
    let entry = gtk::Entry::builder().placeholder_text(placeholder).text(title).hexpand(true).css_classes(["sheet-title-edit"]).build();
    let close = icon_btn("close", crate::size::GLYPH, "Cancel (Esc)");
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

/// How far a sheet's column starts from its top: the title line is centred
/// on the 32 buttons beside it, so its capitals land about 20 from the edge,
/// like the 20 at the sides (P28).
pub const SHEET_TOP: i32 = 12;

/// A sheet's column: 20 at the sides and the bottom, `SHEET_TOP` at the top.
pub fn sheet_column() -> gtk::Box {
    gtk::Box::builder().orientation(gtk::Orientation::Vertical).margin_top(SHEET_TOP).margin_bottom(20).margin_start(20).margin_end(20).build()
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
    // With ✕ (P34): the title lower, ✕ and the actions before it in the sheet's top-right corner.
    let corner = match close {
        Some(_) => {
            head.add_css_class("with-close");
            let c = gtk::Box::builder().spacing(4).valign(gtk::Align::Start).css_classes(["sheet-corner"]).build();
            head.append(&c);
            c
        }
        None => head.clone(),
    };
    for a in actions {
        a.set_valign(gtk::Align::Start);
        corner.append(a);
    }
    if let Some(c) = close {
        c.set_valign(gtk::Align::Start);
        corner.append(c);
    }
    head
}

/// An edit or form sheet's buttons (40 high), 18 under the content:
/// `delete` alone on the left, Cancel then the primary on the right.
pub fn sheet_actions(delete: Option<&gtk::Button>, cancel: Option<&gtk::Button>, primary: &gtk::Button) -> gtk::Box {
    let row = gtk::Box::builder().spacing(10).margin_top(16).css_classes(["sheet-actions"]).build();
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
    let col = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).margin_top(16).build();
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
    let b = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(10).halign(gtk::Align::Center).margin_top(48).margin_bottom(48).build();
    let tile = gtk::Box::builder().halign(gtk::Align::Center).css_classes(["empty-tile"]).build();
    let i = icon(icon_name, 24, 1.75, color);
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
/// `body`, `trailing`; 9 above and below, 8 at the sides, and a hairline
/// under it from where the body starts (none with `last`).
pub fn list_row(leading: Option<&gtk::Widget>, body: &impl IsA<gtk::Widget>, trailing: Option<&gtk::Widget>, last: bool) -> gtk::Box {
    let row = gtk::Box::builder().orientation(gtk::Orientation::Vertical).css_classes(["item-row"]).build();
    let line = gtk::Box::builder().spacing(12).css_classes(["item-line"]).build();
    let slot = leading.map(|l| {
        // A 44 click area round the mark (P23): a click beside it is a click on it.
        let slot = gtk::Box::builder().orientation(gtk::Orientation::Vertical).valign(gtk::Align::Center).css_classes(["item-lead"]).build();
        l.set_halign(gtk::Align::Center);
        l.set_valign(gtk::Align::Center);
        slot.append(l);
        let click = gtk::GestureClick::new();
        let mark = l.clone();
        click.connect_released(move |g, _, x, y| {
            let on_mark = g.widget().and_then(|w| w.pick(x, y, gtk::PickFlags::DEFAULT)).is_some_and(|p| p == mark || p.is_ancestor(&mark));
            if !on_mark && mark.is_sensitive() {
                mark.activate();
            }
        });
        slot.add_controller(click);
        line.append(&slot);
        slot
    });
    body.set_hexpand(true);
    line.append(body);
    // The mark centres on the body when it is up to 44 high (a title and a grey line),
    // else on the title's first line (P23, as P1's tile).
    if let Some(slot) = slot {
        let body = body.clone().upcast::<gtk::Widget>();
        line.add_tick_callback(move |_, _| {
            let h = body.height();
            if h > 0 {
                let first = if h <= 44 { None } else { Some(first_line_height(&body).unwrap_or(20)) };
                let (valign, top) = match first {
                    None => (gtk::Align::Center, 0),
                    Some(lh) => (gtk::Align::Start, (((lh - 20) as f64 / 2.0).round() as i32).max(0)),
                };
                if slot.valign() != valign || slot.margin_top() != top {
                    slot.set_valign(valign);
                    slot.set_margin_top(top);
                }
            }
            glib::ControlFlow::Continue
        });
    }
    if let Some(tr) = trailing {
        tr.set_valign(gtk::Align::Center);
        line.append(tr);
    }
    row.append(&line);
    if !last {
        // From the body's start: 8 + the 20 leading + 16.
        row.append(&gtk::Separator::builder().margin_start(if leading.is_some() { 40 } else { 8 }).css_classes(["item-divider"]).build());
    }
    row
}

/// The height of the first line of the body's title (its first `item-title` label).
fn first_line_height(w: &gtk::Widget) -> Option<i32> {
    if let Some(l) = w.downcast_ref::<gtk::Label>() {
        if l.has_css_class("item-title") {
            return l.layout().line_readonly(0).map(|line| line.pixel_extents().1.height());
        }
    }
    let mut c = w.first_child();
    while let Some(x) = c {
        if let Some(h) = first_line_height(&x) {
            return Some(h);
        }
        c = x.next_sibling();
    }
    None
}

/// A list row with a title (17) and an optional grey line (13) as its body.
pub fn item_row(leading: Option<&gtk::Widget>, title: &str, detail: &str, done: bool, trailing: Option<&gtk::Widget>, last: bool) -> gtk::Box {
    // The gaps between the lines are the CSS's (4 under the title, 3 between grey lines).
    let text = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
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
