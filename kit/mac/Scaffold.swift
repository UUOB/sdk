// The frames every app is built in, taken from Calendar's (docs/design.md):
// the sidebar (open or closed), the toolbar, the detail card and the
// editor, the empty state, list rows and the quiet tints. Each app puts its
// own rows inside; the frame, spacing and behaviour are the same everywhere.

import SwiftUI

// MARK: - Sidebar

/// Posted by the Toggle Sidebar command (⌃⌘S); the sidebar opens or closes.
extension Notification.Name {
    static let uuobToggleSidebar = Notification.Name("uuob.toggleSidebar")
}

/// Where the window's buttons (close, minimise, zoom) sit, from the window's
/// top left: the zoom button's right edge, the buttons' centre line and foot.
/// Everything on their line (the sidebar's toggle, a page's toolbar) centres
/// on `centre`. The top row is twice `centre` tall (52 under the empty unified
/// toolbar, which itself reserves 66); the page starts 16 under it, the
/// sidebar 24 under the buttons' foot.
struct WindowButtonsLine: Equatable {
    var zoomEnd: CGFloat = 74
    var centre: CGFloat = 26
    var foot: CGFloat = 33
    /// The screen's pixels per point (1 on a plain monitor, 2 on Retina).
    var scale: CGFloat = 2
    /// The sidebar's toggle: a top-row control, 14 after the zoom button.
    var toggleStart: CGFloat { zoomEnd + 14 }
    var toggleEnd: CGFloat { toggleStart + Self.control }
    /// Controls on the buttons' line (the toggle, a page's actions): 33, text 14.
    static let control: CGFloat = 33
    /// The top row's foot: the buttons sit in its middle.
    var rowFoot: CGFloat { centre * 2 }
    /// Where a page's title row starts: 16 under the top row.
    var below: CGFloat { ceil(rowFoot) + 16 }
    /// Where the sidebar's first row starts: more room under the buttons.
    var sidebarTop: CGFloat { ceil(foot) + 24 }
    /// A control on the buttons' line is this far from the window's top;
    /// the last one on the line sits as far from the right edge.
    /// Whole pixels, so the top and right gaps match: 9.5 on Retina (exactly
    /// centred), 9 at 1x, where the buttons' drawn centre and the glyphs' meet.
    var corner: CGFloat { max(0, ((centre - Self.control / 2) * scale).rounded(.down) / scale) }
}

/// The sidebar and the rest of the window, as a Mac app's: open or closed,
/// nothing in between. Its edge drags, as Finder's: 180 to 400 points (220
/// at first); let go narrower than half of 180 and it closes. The toggle
/// sits on the window buttons' line, 14 after the zoom button, in the same
/// spot open or closed; it and ⌃⌘S open and close it. Kept per device.
/// Below 600 points it starts closed and the toggle opens it over the content.
/// The line also carries the page's toolbar (`uuobToolbar`): its middle part
/// centred over the content, its trailing part at the page's right margin.
/// The first sidebar row (or label) starts 24 under the buttons' foot, the
/// rows sit 10 in from the sidebar's sides; an app adds no spacer of its own.
struct SidebarScaffold<Side: View, Content: View, Footer: View>: View {
    @ViewBuilder var sidebar: () -> Side
    @ViewBuilder var content: () -> Content
    /// The sidebar's foot: a `SidebarRow` (Settings), lined up with the rows above.
    @ViewBuilder var footer: () -> Footer
    /// Closed (kept between launches, per device).
    @AppStorage("sidebar.hidden") private var hidden = false
    /// The open sidebar's width, as last dragged.
    @AppStorage("sidebar.open.width") private var openWidth: Double = 220
    /// The width while the edge is being dragged (0: closed); kept only when it's let go.
    @State private var live: CGFloat?
    /// The sidebar opened over the content in a narrow window.
    @State private var peek = false
    @State private var buttons = WindowButtonsLine()

    private static var minWide: CGFloat { 180 }
    private static var maxWide: CGFloat { 400 }

    var body: some View {
        GeometryReader { geo in
            let narrow = geo.size.width < 600
            let width = live ?? (narrow || hidden ? 0 : clamp(CGFloat(openWidth), window: geo.size.width))
            // shortcut: a fixed 720 for a title, the middle and the trailing part side by side; measure them if titles get longer.
            let titleOnBar = width > 0 && geo.size.width - width - 1 >= 720
            ZStack(alignment: .topLeading) {
                HStack(spacing: 0) {
                    if width > 0 {
                        column(width)
                        Rectangle().fill(Look.line).frame(width: 1)
                    }
                    content().frame(maxWidth: .infinity, maxHeight: .infinity)
                        .environment(\.uuobCompact, narrow)
                        .environment(\.uuobTop, buttons.below)
                        .environment(\.uuobBar, buttons.rowFoot)
                        .environment(\.uuobTitleOnBar, titleOnBar)
                        .overlayPreferenceValue(ToolbarKey.self, alignment: .top) { bar in
                            ToolbarLine(bar: bar, buttons: buttons, lead: width > 0 ? 0 : buttons.toggleEnd + 8, compact: narrow, title: titleOnBar)
                        }
                }
                // The edge to drag.
                Color.clear.frame(width: 8).frame(maxHeight: .infinity)
                    .background(ResizeCursor())
                    .contentShape(Rectangle())
                    .offset(x: max(0, width - 4))
                    .gesture(DragGesture(minimumDistance: 1, coordinateSpace: .named(Self.space))
                        .onChanged { live = $0.location.x < Self.minWide / 2 ? 0 : clamp($0.location.x, window: geo.size.width) }
                        .onEnded { _ in keep() })
                if narrow && peek {
                    Color.black.opacity(0.25).ignoresSafeArea().onTapGesture { withAnimation(.easeOut(duration: 0.2)) { peek = false } }
                    column(220).shadow(color: .black.opacity(0.25), radius: 18)
                        .transition(.move(edge: .leading))
                        // A row that goes somewhere closes it (`uuobClosePeek`).
                        .environment(\.uuobClosePeek) { withAnimation(.easeOut(duration: 0.2)) { peek = false } }
                }
                // The toggle, on the buttons' line, above all of it.
                IconButton("sidebar", help: width > 0 || peek ? "Hide sidebar (⌃⌘S)" : "Show sidebar (⌃⌘S)") {
                    NotificationCenter.default.post(name: .uuobToggleSidebar, object: nil)
                }
                .environment(\.uuobControl, WindowButtonsLine.control)
                .offset(x: buttons.toggleStart, y: buttons.corner)
            }
            .coordinateSpace(name: Self.space)
            .background(WindowButtons { buttons = $0 })
            .onChange(of: narrow) { if !narrow { peek = false } }
            .onReceive(NotificationCenter.default.publisher(for: .uuobToggleSidebar)) { _ in
                withAnimation(.easeOut(duration: 0.2)) { if narrow { peek.toggle() } else { hidden.toggle() } }
            }
        }
    }

    private static var space: String { "uuob.sidebar" }

    /// Never wider than leaves the content 360 points.
    private func clamp(_ w: CGFloat, window: CGFloat) -> CGFloat {
        min(max(w, Self.minWide), max(Self.minWide, min(Self.maxWide, window - 360)))
    }

    /// Lets go of a drag: closed, or open at that width.
    private func keep() {
        guard let w = live else { return }
        if w == 0 { hidden = true } else { hidden = false; openWidth = Double(w) }
        live = nil
    }

    private func column(_ width: CGFloat) -> some View {
        VStack(spacing: 0) {
            sidebar().padding(.horizontal, 10).padding(.top, buttons.sidebarTop).frame(maxHeight: .infinity, alignment: .top)
            footer().frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 10).padding(.bottom, 10)
        }
        .frame(width: width)
        .frame(maxHeight: .infinity)
        .background(Look.rail)
    }
}

/// The left-right arrows over the sidebar's edge (it takes no clicks itself).
private struct ResizeCursor: NSViewRepresentable {
    final class Area: NSView {
        override func resetCursorRects() { addCursorRect(bounds, cursor: .resizeLeftRight) }
        override func hitTest(_ point: NSPoint) -> NSView? { nil }
    }
    func makeNSView(context: Context) -> NSView { Area() }
    func updateNSView(_ nsView: NSView, context: Context) { nsView.window?.invalidateCursorRects(for: nsView) }
}

/// Reports where the window's buttons are (`WindowButtonsLine`). It also
/// gives the window the unified toolbar a Mac app's window has, empty: a
/// 52 point top row with the buttons in its middle, room for 33 point controls.
private struct WindowButtons: NSViewRepresentable {
    let report: (WindowButtonsLine) -> Void
    final class Probe: NSView {
        var report: (WindowButtonsLine) -> Void = { _ in }
        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if let window, window.toolbar == nil {
                let bar = NSToolbar(identifier: "uuob.window")
                bar.showsBaselineSeparator = false
                window.toolbar = bar
                window.toolbarStyle = .unified
                window.titleVisibility = .hidden
                window.titlebarAppearsTransparent = true
            }
            find()
        }
        /// Again after the window is laid out or resized: on first showing
        /// the buttons may not be in place yet.
        override func layout() {
            super.layout()
            find()
        }
        /// And on moving to a screen with other pixels (Retina or not).
        override func viewDidChangeBackingProperties() {
            super.viewDidChangeBackingProperties()
            find()
        }
        private var last: WindowButtonsLine?
        private func find() {
            // In full screen the buttons live in another window: keep the last reading.
            guard let window, let zoom = window.standardWindowButton(.zoomButton), zoom.window === window,
                  let bar = zoom.superview else { return }
            let r = bar.convert(zoom.frame, to: nil)
            // Window coordinates run up from the window's foot.
            let h = window.frame.height
            let found = WindowButtonsLine(zoomEnd: r.maxX, centre: h - r.midY, foot: h - r.minY, scale: window.backingScaleFactor)
            guard found != last, found.foot > 0, found.foot < 60 else { return }
            last = found
            DispatchQueue.main.async { [report] in report(found) }
        }
        override func hitTest(_ point: NSPoint) -> NSView? { nil }
    }
    func makeNSView(context: Context) -> Probe { let p = Probe(); p.report = report; return p }
    func updateNSView(_ nsView: Probe, context: Context) { nsView.report = report }
}

extension SidebarScaffold where Footer == EmptyView {
    init(@ViewBuilder sidebar: @escaping () -> Side, @ViewBuilder content: @escaping () -> Content) {
        self.init(sidebar: sidebar, content: content, footer: { EmptyView() })
    }
}

// MARK: - The toolbar on the buttons' line

/// What a page puts on the window buttons' line: its title (only while
/// `uuobTitleOnBar`), its middle (Calendar's Day / Week / Month) and its
/// trailing actions (a +, Edit, Share).
struct ToolbarItems {
    var leading: AnyView?
    var center: AnyView?
    var trailing: AnyView?
}

private struct ToolbarKey: PreferenceKey {
    static let defaultValue = ToolbarItems()
    /// The page shown last (the innermost) wins, part by part.
    static func reduce(value: inout ToolbarItems, nextValue: () -> ToolbarItems) {
        let n = nextValue()
        if n.leading != nil { value.leading = n.leading }
        if n.center != nil { value.center = n.center }
        if n.trailing != nil { value.trailing = n.trailing }
    }
}

extension View {
    /// Puts controls on the window buttons' line (`SidebarScaffold`): `center`
    /// over the middle of the content, `trailing` at the page's right margin.
    /// `leading`: the page's title, at its left margin, shown only while
    /// `uuobTitleOnBar` (the page then leaves out its own title row).
    func uuobToolbar<L: View, C: View, T: View>(@ViewBuilder leading: () -> L, @ViewBuilder center: () -> C, @ViewBuilder trailing: () -> T) -> some View {
        let l = leading(), c = center(), t = trailing()
        return preference(key: ToolbarKey.self, value: ToolbarItems(
            leading: L.self == EmptyView.self ? nil : AnyView(l),
            center: C.self == EmptyView.self ? nil : AnyView(c),
            trailing: T.self == EmptyView.self ? nil : AnyView(t)))
    }

    func uuobToolbar<C: View, T: View>(@ViewBuilder center: () -> C, @ViewBuilder trailing: () -> T) -> some View {
        uuobToolbar(leading: { EmptyView() }, center: center, trailing: trailing)
    }

    func uuobToolbar<T: View>(@ViewBuilder trailing: () -> T) -> some View {
        uuobToolbar(center: { EmptyView() }, trailing: trailing)
    }
}

/// The toolbar's line: 33 high, centred on the buttons' centre line; the
/// middle centred over the content (moved aside rather than under the
/// trailing part in a narrow window), the last control as far from the
/// window's right edge as from its top.
private struct ToolbarLine: View {
    let bar: ToolbarItems
    let buttons: WindowButtonsLine
    /// Room on the left (the toggle's, when the sidebar is closed).
    let lead: CGFloat
    let compact: Bool
    /// The page's title goes on the line (`uuobTitleOnBar`).
    let title: Bool

    var body: some View {
        BarLayout(lead: lead, trail: buttons.corner, side: PageFrame.side(compact: compact)) {
            // One subview each, whatever the page put in a slot; the title in the narrow window's size.
            HStack(spacing: 0) { if title, let l = bar.leading { l.fixedSize().environment(\.uuobCompact, true) } }
            HStack(spacing: 0) { if let c = bar.center { c.fixedSize() } }
            HStack(spacing: 0) { if let t = bar.trailing { t.fixedSize() } }
        }
        .frame(height: WindowButtonsLine.control)
        .padding(.top, buttons.corner)
        .buttonStyle(UuobButton())
        .environment(\.uuobControl, WindowButtonsLine.control)
    }
}

/// The title at the page's left margin (`side`), the middle part centred,
/// the trailing part at the right; the middle moves left (never past `lead`
/// or the title) rather than run under the trailing part.
private struct BarLayout: Layout {
    let lead: CGFloat
    let trail: CGFloat
    let side: CGFloat
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        CGSize(width: proposal.width ?? 0, height: WindowButtonsLine.control)
    }
    func placeSubviews(in b: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        guard subviews.count == 3 else { return }
        let l = subviews[0].sizeThatFits(.unspecified), c = subviews[1].sizeThatFits(.unspecified), t = subviews[2].sizeThatFits(.unspecified)
        subviews[0].place(at: CGPoint(x: b.minX + side, y: b.midY), anchor: .leading, proposal: ProposedViewSize(l))
        let tx = b.maxX - trail - t.width
        subviews[2].place(at: CGPoint(x: tx, y: b.midY), anchor: .leading, proposal: ProposedViewSize(t))
        let start = l.width > 0 ? side + l.width + 12 : lead
        let x = max(b.minX + start, min(b.midX - c.width / 2, tx - (t.width > 0 ? 12 : 0) - c.width))
        subviews[1].place(at: CGPoint(x: x, y: b.midY), anchor: .leading, proposal: ProposedViewSize(c))
    }
}

/// Closes the sidebar shown over a narrow window; nothing elsewhere. A
/// sidebar row that goes to another place calls it after going there.
private struct ClosePeek: EnvironmentKey { static let defaultValue: () -> Void = {} }
/// The colour of what a page shows (a list): its +, Save, ticks and blue
/// text take it instead of the accent (`.uuobTint(_:)`).
private struct PageTint: EnvironmentKey { static let defaultValue: Color? = nil }
extension EnvironmentValues {
    var uuobClosePeek: () -> Void {
        get { self[ClosePeek.self] }
        set { self[ClosePeek.self] = newValue }
    }
    var uuobTint: Color? {
        get { self[PageTint.self] }
        set { self[PageTint.self] = newValue }
    }
}

extension View {
    /// Gives this page (or sheet) the colour of what it shows; nil is the accent.
    func uuobTint(_ color: Color?) -> some View { environment(\.uuobTint, color) }
}

/// A row of the sidebar, a Mac's: 34 high, an icon (24 wide: a 24 tile, an
/// 18 glyph, a colour dot or a check), the name (14), something small on the
/// right (a count, 13). The chosen one is raised, rounded 8.
struct SidebarRow<Leading: View, Trailing: View>: View {
    let title: String
    var selected = false
    @ViewBuilder var leading: () -> Leading
    @ViewBuilder var trailing: () -> Trailing
    let action: () -> Void
    @State private var hover = false

    var body: some View {
        Button(action: action) {
            HStack(spacing: SidebarMetrics.gap) {
                leading().frame(width: SidebarMetrics.icon)
                Text(title).font(.system(size: 14, weight: selected ? .semibold : .medium)).lineLimit(1).truncationMode(.tail)
                Spacer(minLength: 4)
                trailing().font(.system(size: 13)).foregroundStyle(Look.text2)
            }
            .padding(.horizontal, SidebarMetrics.inset).frame(height: SidebarMetrics.row)
            .background(selected ? Look.active : hover ? Look.hover : .clear, in: RoundedRectangle(cornerRadius: SidebarMetrics.radius, style: .continuous))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hover = $0 }
    }
}

extension SidebarRow where Trailing == EmptyView {
    init(title: String, selected: Bool = false, @ViewBuilder leading: @escaping () -> Leading, action: @escaping () -> Void) {
        self.init(title: title, selected: selected, leading: leading, trailing: { EmptyView() }, action: action)
    }
}

/// A sidebar row's count, centred in a column as wide as the icon one, so
/// 1, 0 and 12 line up under each other.
struct SidebarCount: View {
    let n: Int
    init(_ n: Int) { self.n = n }
    var body: some View { Text("\(n)").monospacedDigit().frame(minWidth: SidebarMetrics.icon) }
}

/// The sidebar's sizes (a Mac's): rows 34 high, rounded 8, their icon column
/// 24 wide, 8 in from the row's edge and 10 before the name.
enum SidebarMetrics {
    static let row: CGFloat = 34
    static let radius: CGFloat = 8
    static let icon: CGFloat = 24
    static let inset: CGFloat = 8
    static let gap: CGFloat = 10
    /// A plain glyph in the icon column (not a tile).
    static let glyph: CGFloat = 18
}

/// The sidebar's "add" row, last in its list: a + in the icon column and a
/// label ("New list", "Add calendar…"), 34 high like the rows above it. With
/// `items` it opens a menu of them (new, subscribe, import) instead.
struct SidebarAddRow<Items: View>: View {
    let title: String
    /// From the icon column to the label: the rows' own (`SidebarMetrics.gap`).
    var spacing: CGFloat = SidebarMetrics.gap
    var action: (() -> Void)? = nil
    @ViewBuilder var items: () -> Items
    @Environment(\.uuobClosePeek) private var closePeek

    var body: some View {
        if let action {
            Button { closePeek(); action() } label: { label }.buttonStyle(SidebarRowStyle())
        } else {
            Menu { items() } label: { label }
                .menuStyle(.button).buttonStyle(SidebarRowStyle()).menuIndicator(.hidden)
        }
    }

    private var label: some View {
        HStack(spacing: spacing) {
            Ico("plus", size: 16, stroke: 2).foregroundStyle(Look.text2).frame(width: SidebarMetrics.icon)
            Text(title).font(.system(size: 14, weight: .medium)).foregroundStyle(Look.text2).lineLimit(1)
            Spacer(minLength: 4)
        }
    }
}

extension SidebarAddRow where Items == EmptyView {
    init(_ title: String, spacing: CGFloat = SidebarMetrics.gap, action: @escaping () -> Void) {
        self.init(title: title, spacing: spacing, action: action, items: { EmptyView() })
    }
}

extension SidebarAddRow {
    init(_ title: String, spacing: CGFloat = SidebarMetrics.gap, @ViewBuilder menu: @escaping () -> Items) {
        self.init(title: title, spacing: spacing, action: nil, items: menu)
    }
}

/// A sidebar row's box: 8 in, 34 high, the hover tint on rounded 8.
private struct SidebarRowStyle: ButtonStyle {
    @State private var hover = false
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .padding(.horizontal, SidebarMetrics.inset).frame(maxWidth: .infinity, minHeight: SidebarMetrics.row, maxHeight: SidebarMetrics.row)
            .background(hover || configuration.isPressed ? Look.hover : .clear, in: RoundedRectangle(cornerRadius: SidebarMetrics.radius, style: .continuous))
            .contentShape(Rectangle())
            .onHover { hover = $0 }
    }
}

/// Settings, a row at the sidebar's foot (`footer`); closes the sidebar shown
/// over a narrow window first.
struct SettingsFoot: View {
    let open: () -> Void
    @Environment(\.uuobClosePeek) private var closePeek
    var body: some View {
        SidebarRow(title: "Settings") { Ico("settings", size: SidebarMetrics.glyph).foregroundStyle(Look.text2) } action: { closePeek(); open() }
            .uuobHint("Settings (⌘,)")
    }
}

// MARK: - Toolbar

/// The top of a page: the title (with a grey count or year after it), 30
/// bold, 16 under it; in a narrow window (`uuobCompact`, or `compact`) 24 and
/// 12. The page's controls and its round + go up onto the window buttons'
/// line (`uuobToolbar`), as a Mac app's toolbar; the title row keeps the title.
struct Toolbar<Controls: View>: View {
    let title: Text
    var compact = false
    var add: (() -> Void)? = nil
    var addHelp = "New"
    @ViewBuilder var controls: () -> Controls
    @Environment(\.uuobCompact) private var narrow

    var body: some View {
        let compact = compact || narrow
        return HStack(spacing: 12) {
            title.font(.system(size: PageTitle.size(compact: compact))).tracking(compact ? -0.5 : -0.6).lineLimit(1).minimumScaleFactor(0.6).layoutPriority(1)
            Spacer(minLength: 0)
        }
        .padding(.bottom, compact ? 12 : 16)
        .uuobToolbar {
            HStack(spacing: 8) {
                controls().fixedSize()
                if let add { PlusButton(help: addHelp, action: add) }
            }
        }
    }
}

extension Toolbar where Controls == EmptyView {
    init(title: Text, compact: Bool = false, add: (() -> Void)? = nil, addHelp: String = "New") {
        self.init(title: title, compact: compact, add: add, addHelp: addHelp, controls: { EmptyView() })
    }
}

/// A big title with a grey part after it ("November 2026", "Photos 12").
func titleText(_ main: String, _ grey: String = "") -> Text {
    Text(main).fontWeight(.bold) + Text(grey.isEmpty ? "" : " \(grey)").fontWeight(.regular).foregroundStyle(Look.text2)
}

/// A page title's size: 30 bold, 24 in a narrow window.
enum PageTitle {
    static func size(compact: Bool) -> CGFloat { compact ? 24 : 30 }
}

/// The round blue + (New event, New task, Add photos): 32, 33 on the window buttons' line.
struct PlusButton: View {
    var help = "New"
    let action: () -> Void
    @Environment(\.uuobTint) private var tint
    @Environment(\.uuobControl) private var control
    var body: some View {
        let d = control ?? 32
        Button(action: action) {
            Ico("plus", size: 15, stroke: 2.2).foregroundStyle(.white).frame(width: d, height: d).background(tint ?? Look.accent, in: Circle())
        }
        .buttonStyle(.plain).uuobHint(help).fixedSize()
    }
}

// MARK: - Detail card and editor

/// The detail card (Calendar's event card): a title with its actions and ✕,
/// then whatever the app shows (lines, `IconRow`s), then an optional footer.
/// 460 wide, as tall as it needs up to 640, Esc closes.
struct DetailSheet<Actions: View, Content: View, Footer: View>: View {
    let title: String
    var onClose: () -> Void
    @ViewBuilder var actions: () -> Actions
    @ViewBuilder var content: () -> Content
    @ViewBuilder var footer: () -> Footer

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                Text(title).font(.system(size: SheetTitle.size, weight: .semibold)).tracking(-0.2)
                    .frame(maxWidth: .infinity, alignment: .leading).textSelection(.enabled)
                content()
                footer()
            }
            .padding(.horizontal, SheetTitle.side).padding(.bottom, SheetTitle.side).padding(.top, SheetTitle.topUnderClose)
        }
        .sheetScroll()
        .sheetCorner(onClose: onClose, actions: actions)
        .frame(width: sheetWidth(460)).frame(minHeight: 160, maxHeight: 640)
        .fixedSize(horizontal: false, vertical: true)
        .background(Look.elevated)
        .foregroundStyle(Look.text)
        // Read-only: a click outside closes it, as a menu does.
        .uuobClosesOnOutsideClick(onClose)
    }
}

extension DetailSheet where Footer == EmptyView {
    init(title: String, onClose: @escaping () -> Void, @ViewBuilder actions: @escaping () -> Actions, @ViewBuilder content: @escaping () -> Content) {
        self.init(title: title, onClose: onClose, actions: actions, content: content, footer: { EmptyView() })
    }
}

/// The editor (Calendar's event editor): the title big and editable at the
/// top with ✕, then rows with icons, then Delete on the left and Save on the
/// right. Esc cancels, ↩ in the title or ⌘↩ anywhere saves.
struct EditSheet<Under: View, Content: View>: View {
    var placeholder = "Title"
    @Binding var title: String
    var isNew = false
    var canSave = true
    var saveLabel: String? = nil
    var onCancel: () -> Void
    var onSave: () -> Void
    var onDelete: (() -> Void)? = nil
    /// A line under the title (Calendar: the calendar's dot and name).
    @ViewBuilder var under: () -> Under
    @ViewBuilder var content: () -> Content

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                TextField(placeholder, text: $title).textFieldStyle(.plain)
                    .font(.system(size: SheetTitle.size, weight: .semibold)).tracking(-0.2)
                    .onSubmit { if canSave { onSave() } }
                under().padding(.top, 4).padding(.bottom, 8)
                content()
                HStack(spacing: 8) {
                    if let onDelete, !isNew {
                        Button("Delete", role: .destructive, action: onDelete).buttonStyle(UuobButton(.danger))
                    }
                    Spacer()
                    Button("Cancel", action: onCancel).buttonStyle(UuobButton())
                    Button(saveLabel ?? (isNew ? "Add" : "Save"), action: onSave)
                        .buttonStyle(UuobButton(.primary)).disabled(!canSave)
                        .keyboardShortcut(.return, modifiers: .command)
                }
                .padding(.top, 16)
                .environment(\.uuobControl, SheetTitle.rowButton)
            }
            .padding(.horizontal, SheetTitle.side).padding(.bottom, SheetTitle.side).padding(.top, SheetTitle.topUnderClose)
        }
        .sheetScroll()
        .sheetCorner(help: "Cancel (Esc)", onClose: onCancel)
        .frame(width: sheetWidth(460)).frame(maxHeight: 640)
        .fixedSize(horizontal: false, vertical: true)
        .background(Look.elevated)
        .foregroundStyle(Look.text)
        .toggleStyle(UuobSwitch())
    }
}

extension EditSheet where Under == EmptyView {
    init(placeholder: String = "Title", title: Binding<String>, isNew: Bool = false, canSave: Bool = true, saveLabel: String? = nil,
         onCancel: @escaping () -> Void, onSave: @escaping () -> Void, onDelete: (() -> Void)? = nil, @ViewBuilder content: @escaping () -> Content) {
        self.init(placeholder: placeholder, title: title, isNew: isNew, canSave: canSave, saveLabel: saveLabel,
                  onCancel: onCancel, onSave: onSave, onDelete: onDelete, under: { EmptyView() }, content: content)
    }
}

// MARK: - Empty state and list rows

/// An empty list, day or library: an icon in a soft tile, a line, and maybe
/// one button. No paragraphs of explanation.
struct EmptyState: View {
    let icon: String
    let headline: String
    var color: Color = Look.text3
    var action: (String, () -> Void)? = nil

    var body: some View {
        VStack(spacing: 8) {
            Ico(icon, size: 24).foregroundStyle(color)
                .frame(width: 48, height: 48).background(Look.surface2, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
            Text(headline).font(.system(size: 14, weight: .semibold)).foregroundStyle(Look.text2)
            if let action {
                Button(action.0, action: action.1).buttonStyle(UuobButton(.primary)).padding(.top, 8)
            }
        }
        .frame(maxWidth: .infinity).padding(.vertical, 40)
    }
}

/// A row of a list (a task), a Mac's: something on the left (a 20 tick), a
/// title (16) with grey lines under it (`detail`, 14; 4 under the title, 3 apart), something on the
/// right; 9 above and below. The tick on the page's edge, centred on the words
/// while they are a title and one grey line, else on the title's first line;
/// a hairline under it from the title's start to the edge. Shaded while
/// hovered, the row's own height and 8 past it sideways; a click on the words
/// runs `action` (opens it). A button on the left takes the kit's
/// `RowLeadStyle`: a target 44 wide and the row's full height round the tick,
/// so a near miss ticks rather than opening.
struct ItemRow<Leading: View, Detail: View, Trailing: View>: View {
    let title: String
    var done = false
    var last = false
    var action: () -> Void = {}
    @ViewBuilder var leading: () -> Leading
    @ViewBuilder var detail: () -> Detail
    @ViewBuilder var trailing: () -> Trailing
    @State private var hover = false

    static var pad: CGFloat { 9 }
    static var tick: CGFloat { 20 }
    /// From the tick's left edge to the title.
    static var textStart: CGFloat { tick + 12 }

    var body: some View {
        HStack(alignment: .top, spacing: 12) {
            Button(action: action) {
                // 3 between grey lines, 4 under the title (its own 1 more: nothing
                // extra when a row has no grey line at all).
                VStack(alignment: .leading, spacing: 3) {
                    Text(title).font(.system(size: 16)).strikethrough(done, color: Look.text3).foregroundStyle(done ? Look.text3 : Look.text)
                        .padding(.bottom, Self.titleGap - 3)
                    detail().font(.system(size: 14)).foregroundStyle(Look.text2)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            trailing()
        }
        .padding(.vertical, Self.pad).padding(.trailing, 8)
        .overlay(alignment: .bottom) { if !last && !hover { Rectangle().fill(Look.line).frame(height: 1) } }
        .padding(.leading, Self.textStart)
        // The tick: centred on the words (two lines or less) or on the title's
        // first line; its target the row's height and 44 wide, centred on it.
        .overlay(alignment: .topLeading) {
            GeometryReader { g in
                let text = g.size.height - 2 * Self.pad
                // A title alone centres on its line (the 1 under it is the grey line's air).
                let alone = text < Self.titleLine + Self.titleGap
                let mid = Self.pad + (alone ? Self.titleLine / 2 : text <= Self.twoLines ? text / 2 : Self.titleLine / 2)
                leading().buttonStyle(RowLeadStyle(mid: mid, height: g.size.height))
                    .offset(x: Self.tick / 2 - RowLeadStyle.target / 2)
            }
        }
        .fixedSize(horizontal: false, vertical: true)
        // The shade: the row's own height (hairline to hairline), 8 past the tick and the text sideways.
        .background { if hover { RoundedRectangle(cornerRadius: 8, style: .continuous).fill(Look.hover).padding(.horizontal, -8) } }
        .onHover { hover = $0 || title == shotHover }
        .onAppear { if title == shotHover { hover = true } }
    }

    /// The title's line (16 points).
    static var titleLine: CGFloat { textLineHeight(16) }
    /// From the title to its first grey line (3 between grey lines).
    static var titleGap: CGFloat { 4 }
    /// A title and one grey line: the most the tick centres on. Rendered
    /// lines round up a little; a second grey line adds about 20, far past the slack.
    static var twoLines: CGFloat { ceil(textLineHeight(16) + titleGap + textLineHeight(14)) + 6 }
}

/// The height of a line of system text at `size`.
func textLineHeight(_ size: CGFloat) -> CGFloat {
    let f = NSFont.systemFont(ofSize: size)
    return f.ascender - f.descender + f.leading
}

/// For screenshots: `UUOB_SHOT_HOVER=<title>` shows that row as hovered (read once).
private let shotHover = ProcessInfo.processInfo.environment["UUOB_SHOT_HOVER"]

/// The control at the head of an `ItemRow` (a tick): drawn as it is, a little
/// smaller while pressed, at `mid` down a target 44 wide and the row's height,
/// so a click just beside the circle ticks rather than opening the item.
struct RowLeadStyle: ButtonStyle {
    static let target: CGFloat = 44
    var mid: CGFloat
    var height: CGFloat
    func makeBody(configuration: Configuration) -> some View {
        configuration.label.scaleEffect(configuration.isPressed ? 0.97 : 1)
            .animation(.easeOut(duration: 0.12), value: configuration.isPressed)
            .position(x: Self.target / 2, y: mid)
            .frame(width: Self.target, height: height).contentShape(Rectangle())
    }
}

extension ItemRow where Trailing == EmptyView {
    init(title: String, done: Bool = false, last: Bool = false, action: @escaping () -> Void = {},
         @ViewBuilder leading: @escaping () -> Leading, @ViewBuilder detail: @escaping () -> Detail) {
        self.init(title: title, done: done, last: last, action: action, leading: leading, detail: detail, trailing: { EmptyView() })
    }
}

// MARK: - Tints

/// What kind of item something is, for a quiet shade of its colour.
struct TintKind: OptionSet {
    let rawValue: Int
    static let repeating = TintKind(rawValue: 1)
    static let joinable = TintKind(rawValue: 2)
    static let allDay = TintKind(rawValue: 4)
    static let past = TintKind(rawValue: 8)
    static let declined = TintKind(rawValue: 16)
    static let tentative = TintKind(rawValue: 32)

    init(rawValue: Int) { self.rawValue = rawValue }
}

/// The shades of one colour: how much of it fills the item, how strong its
/// edge is, how faded the whole item is. Subtle on purpose.
struct Tint {
    let fill: Double
    let edge: Double
    let fade: Double
}

/// The tint for a kind: a meeting to join a little deeper, a repeating one
/// lighter with a softer edge, all-day a touch lighter, past and declined faded.
func tint(_ kind: TintKind) -> Tint {
    var fill = 0.24
    if kind.contains(.allDay) { fill = 0.22 }
    if kind.contains(.joinable) { fill += 0.08 } else if kind.contains(.repeating) { fill -= 0.09 }
    let edge = kind.contains(.repeating) ? 0.55 : 1
    let fade = kind.contains(.declined) ? 0.45 : kind.contains(.past) ? 0.6 : 1
    return Tint(fill: fill, edge: edge, fade: fade)
}

/// The fill for an item of colour `base` (a palette name) and this kind, solid over the page.
func tint(_ base: String, _ kind: TintKind) -> Color {
    Palette.mix(base, toward: Palette.bg, 1 - tint(kind).fill)
}

/// A label over a group of sidebar rows ("Calendars"), as a Mac's: 12
/// semibold, grey, in line with the rows' icons, 18 above it and 6 below.
/// `first`: it heads the sidebar, so its capitals (not the line's air above
/// them) start where a first row's background would, 24 under the window's buttons.
struct SidebarLabel: View {
    let text: String
    var first = false
    init(_ text: String, first: Bool = false) { self.text = text; self.first = first }
    private static let capGap: CGFloat = {
        let f = NSFont.systemFont(ofSize: 12, weight: .semibold)
        return f.ascender - f.capHeight
    }()
    var body: some View {
        Text(text).font(.system(size: 12, weight: .semibold)).foregroundStyle(Look.text3).lineLimit(1)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.leading, SidebarMetrics.inset).padding(.bottom, 6)
            .padding(.top, first ? -Self.capGap : 18)
    }
}
