// The controls every UUOB app's Mac window is made of, the same as the web
// version's (ui/tokens.css, ui/Icon.svelte): its colours light and dark, pill
// buttons, groups of rows with a hairline edge, the green switch, the
// segmented control, fields, sheets, large titles and the line icons.
// Started from the UUOB app's own mac/Sources/Kit.swift; kept the same.

import AppKit
import SwiftUI

// MARK: - Colours

extension Color {
    /// A colour for light and one for dark.
    init(light: UInt32, dark: UInt32, alpha: Double = 1) {
        self.init(light: light, dark: dark, lightAlpha: alpha, darkAlpha: alpha)
    }
    init(light: UInt32, dark: UInt32, lightAlpha: Double, darkAlpha: Double) {
        func rgb(_ v: UInt32, _ alpha: Double) -> NSColor {
            NSColor(srgbRed: CGFloat((v >> 16) & 0xff) / 255, green: CGFloat((v >> 8) & 0xff) / 255, blue: CGFloat(v & 0xff) / 255, alpha: alpha)
        }
        self.init(nsColor: NSColor(name: nil) { $0.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua ? rgb(dark, darkAlpha) : rgb(light, lightAlpha) })
    }
}

/// How the apps look, as the user chose in Settings (kept in UUOB, for this
/// device): "system" (light or dark as the Mac is), "light", "dark" (a soft
/// dark grey) or "oled" (dark on true black).
@Observable
final class Appearance {
    static let shared = Appearance()
    private(set) var choice = "system"
    /// Dark on true black instead of soft grey.
    private(set) var oled = false

    /// Applies a choice ("system", "light", "dark" or "oled") to every window.
    /// `UUOB_APPEARANCE` in the environment wins (for screenshots).
    @MainActor func apply(_ choice: String) {
        let c = ProcessInfo.processInfo.environment["UUOB_APPEARANCE"] ?? choice
        guard ["system", "light", "dark", "oled"].contains(c) else { return }
        if self.choice != c { self.choice = c }
        if oled != (c == "oled") { oled = c == "oled" }
        windows()
    }

    /// Light, dark or the system's for every window; an app may choose before
    /// AppKit has started (in its model's init), so then once it has.
    @MainActor private func windows() {
        guard let app = NSApp else {
            DispatchQueue.main.async { self.windows() }
            return
        }
        let want: NSAppearance? = switch choice {
        case "light": NSAppearance(named: .aqua)
        case "dark", "oled": NSAppearance(named: .darkAqua)
        default: nil
        }
        if app.appearance?.name != want?.name { app.appearance = want }
    }
}

/// The tokens. Each is light and dark; in dark, the background ladder is a
/// soft grey unless the user chose OLED (true black). A view that reads them
/// follows a change of choice at once.
enum Look {
    /// One background step: light, soft dark, OLED.
    private static func tone(_ light: UInt32, _ dark: UInt32, _ oled: UInt32) -> Color {
        Color(light: light, dark: Appearance.shared.oled ? oled : dark)
    }
    static var bg: Color { tone(0xf5f5f7, 0x1c1c1e, 0x000000) }
    static var elevated: Color { tone(0xffffff, 0x252528, 0x0c0c0e) }
    static var surface: Color { tone(0xffffff, 0x2b2b2e, 0x111113) }
    static var surface2: Color { tone(0xf0f0f3, 0x36363a, 0x1a1a1d) }
    static var rail: Color { tone(0xececf0, 0x212124, 0x050506) }
    static var low: Color { tone(0xfafafb, 0x232326, 0x0c0c0e) }
    /// Text: a little less bright on the soft grey, full on black.
    private static var ink: UInt32 { Appearance.shared.oled ? 0xf5f5f7 : 0xe8e8eb }
    static var text: Color { Color(light: 0x1d1d1f, dark: ink) }
    /// Grey text: at least 6:1 (text2) and 4.5:1 (text3) on every background of every look.
    static var text2: Color { Color(light: 0x1d1d1f, dark: ink, lightAlpha: 0.72, darkAlpha: Appearance.shared.oled ? 0.62 : 0.74) }
    static var text3: Color { Color(light: 0x1d1d1f, dark: ink, lightAlpha: 0.63, darkAlpha: Appearance.shared.oled ? 0.50 : 0.60) }
    /// Strokes that are drawn, not read (graph edges): the old, fainter grey.
    static var stroke: Color { Color(light: 0x1d1d1f, dark: ink, alpha: 0.4) }
    /// Dividers and the calendar's grid: 1.2:1 or more on the page in every look (0.11; OLED is the tightest).
    static let line = Color(light: 0x000000, dark: 0xffffff, alpha: 0.11)
    static let lineStrong = Color(light: 0x000000, dark: 0xffffff, alpha: 0.14)
    static let hover = Color(light: 0x000000, dark: 0xffffff, alpha: 0.06)
    static let active = Color(light: 0x000000, dark: 0xffffff, alpha: 0.1)
    static let accent = Color(light: 0x007aff, dark: 0x0a84ff)
    static let accentSoft = Color(light: 0x007aff, dark: 0x0a84ff, alpha: 0.16)
    /// The accent as text (links, a blue label): 4.5:1 or more, also on the
    /// dark popover (#36363a). Fills keep `accent`.
    static let accentText = Color(light: 0x0066d6, dark: 0x5aa5ff)
    /// The chosen segment: white in light, lighter than its track in dark and OLED.
    static var raised: Color { tone(0xffffff, 0x5a5a5e, 0x2c2c2e) }
    /// A switch's track when off: 3:1 or more against the card or sheet under it.
    static let switchOff = Color(light: 0x000000, dark: 0xffffff, lightAlpha: 0x6E / 255, darkAlpha: 0x5C / 255)
    static let danger = Color(light: 0xff3b30, dark: 0xff453a)
    static let dangerSoft = Color(light: 0xff3b30, dark: 0xff453a, alpha: 0.14)
    static let ok = Color(light: 0x34c759, dark: 0x30d158)
    static let warn = Color(red: 1, green: 0.62, blue: 0.04)
    /// A person's face: green to blue.
    static let person = LinearGradient(colors: [Color(red: 0.19, green: 0.77, blue: 0.55), Color(red: 0.16, green: 0.62, blue: 0.96)], startPoint: .topLeading, endPoint: .bottomTrailing)
}

// MARK: - Icons

/// UUOB's line icons (24 point grid, 1.75 stroke), as ui/Icon.svelte drew them.
let iconPaths: [String: String] = [
    "tasks": "M9 6h11M9 12h11M9 18h11M4 6l1 1 2-2M4 12l1 1 2-2M4 18l1 1 2-2",
    "calendar": "M4 7a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2zM4 10h16M8 3v4M16 3v4",
    "plus": "M12 5v14M5 12h14",
    "trash": "M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3",
    "link": "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
    "close": "M6 6l12 12M18 6L6 18",
    "check": "M5 12l4 4 10-10",
    "download": "M12 4v11M7 10l5 5 5-5M5 20h14",
    "copy": "M9 9h10v10a1 1 0 0 1-1 1H10a1 1 0 0 1-1-1zM5 15V5a1 1 0 0 1 1-1h9",
    "lock": "M6 11h12v9H6zM8 11V8a4 4 0 0 1 8 0v3",
    "chevron": "M9 6l6 6-6 6",
    "back": "M15 6l-6 6 6 6",
    "left": "M15 6l-6 6 6 6",
    "right": "M9 6l6 6-6 6",
    "edit": "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
    "settings": "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
    "sun": "M12 8a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.4 1.4M17.6 17.6L19 19M5 19l1.4-1.4M17.6 6.4L19 5",
    "list": "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01",
    "inbox": "M4 13l2-8h12l2 8M4 13v6h16v-6M4 13h5l1 2h4l1-2h5",
    "menu": "M4 7h16M4 12h16M4 17h16",
    "people": "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20a6.5 6.5 0 0 1 13 0M16 4.2a3.5 3.5 0 0 1 0 6.6M18 14.3a6.5 6.5 0 0 1 3.5 5.7",
    "share": "M12 15V3M8 7l4-4 4 4M7 11H5a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-8a1 1 0 0 0-1-1h-2",
    "photo": "M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2zM4 16l4.5-4.5 3.5 3.5 3-3 5 5M9 9h.01",
    "play": "M8 5l11 7-11 7z",
    "bell": "M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15zM10 20.5a2 2 0 0 0 4 0",
    "place": "M12 21s-7-6.2-7-11.5a7 7 0 0 1 14 0C19 14.8 12 21 12 21zM12 12a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z",
    "video": "M3 7a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM16 10l5-3v10l-5-3",
    "repeat": "M17 2l4 4-4 4M3 11V9a3 3 0 0 1 3-3h15M7 22l-4-4 4-4M21 13v2a3 3 0 0 1-3 3H3",
    "clock": "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2",
    "notes": "M5 7h14M5 12h14M5 17h9",
    "apps": "M5 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM15 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM5 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1zM15 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z",
    "person": "M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.5 21a7.5 7.5 0 0 1 15 0",
    "ai": "M12 3l1.8 4.7L18.5 9.5l-4.7 1.8L12 16l-1.8-4.7L5.5 9.5l4.7-1.8zM19 15l.8 2.2 2.2.8-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z",
    "question": "M9.1 9a3 3 0 0 1 5.8 1c0 2-3 2.5-3 4.5M12 18h.01",
    "server": "M5 4h14a1 1 0 0 1 1 1v5H4V5a1 1 0 0 1 1-1zM4 14h16v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1zM8 7h.01M8 17h.01",
    "phone": "M8 3h8a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM11 18h2",
    "laptop": "M4 6a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v9H4zM2 18h20",
    "shield": "M12 3l7 3v5c0 4.5-3 8.3-7 10-4-1.7-7-5.5-7-10V6zM9 12l2 2 4-4",
    "network": "M14.5 5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM7.5 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM21.5 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM10.8 7.2L6.2 15.8M13.2 7.2l4.6 8.6M7.5 18h9",
    "keyboard": "M3 7h18v10H3zM7 11h.01M11 11h.01M15 11h.01M8 14h8",
    "search": "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-4-4",
    "sidebar": "M4 5h16v14H4zM9 5v14",
    "info": "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 8h.01",
    "at": "M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM16 12v1.5a2.5 2.5 0 0 0 5 0V12a9 9 0 1 0-3.5 7.1",
]

/// One of the icons, as a shape on the 24 point grid.
struct IconShape: Shape {
    let name: String
    func path(in rect: CGRect) -> Path {
        svgPath(iconPaths[name] ?? "").applying(CGAffineTransform(scaleX: rect.width / 24, y: rect.height / 24))
    }
}

/// An icon, drawn in the current foreground colour.
struct Ico: View {
    let name: String
    var size: CGFloat = 18
    var stroke: CGFloat = 1.75
    init(_ name: String, size: CGFloat = 18, stroke: CGFloat = 1.75) {
        self.name = name
        self.size = size
        self.stroke = stroke
    }
    var body: some View {
        IconShape(name: name)
            .stroke(style: StrokeStyle(lineWidth: stroke * size / 24, lineCap: .round, lineJoin: .round))
            .frame(width: size, height: size)
    }
}

/// A path from SVG path data: M L H V C S Q T A Z, absolute and relative
/// (what the icons use).
func svgPath(_ d: String) -> Path {
    var path = Path()
    var tokens: [String] = []
    var number = ""
    func flush() { if !number.isEmpty { tokens.append(number); number = "" } }
    for ch in d {
        if ch.isLetter && ch != "e" {
            flush(); tokens.append(String(ch))
        } else if ch == "," || ch == " " {
            flush()
        } else if ch == "-" && !number.isEmpty && number.last != "e" {
            flush(); number = "-"
        } else if ch == "." && number.contains(".") {
            flush(); number = "."
        } else {
            number.append(ch)
        }
    }
    flush()
    var i = 0
    var command = "M"
    var current = CGPoint.zero, start = CGPoint.zero, control = CGPoint.zero
    func next() -> CGFloat { defer { i += 1 }; return CGFloat(Double(tokens[i]) ?? 0) }
    func hasNumber() -> Bool { i < tokens.count && !(tokens[i].first?.isLetter ?? false) }
    while i < tokens.count {
        if tokens[i].first?.isLetter == true { command = tokens[i]; i += 1 }
        let rel = command == command.lowercased()
        let base = rel ? current : .zero
        switch command.uppercased() {
        case "M":
            current = CGPoint(x: base.x + next(), y: base.y + next())
            path.move(to: current); start = current
            command = rel ? "l" : "L"
        case "L":
            current = CGPoint(x: base.x + next(), y: base.y + next()); path.addLine(to: current)
        case "H":
            current.x = (rel ? current.x : 0) + next(); path.addLine(to: current)
        case "V":
            current.y = (rel ? current.y : 0) + next(); path.addLine(to: current)
        case "C":
            let c1 = CGPoint(x: base.x + next(), y: base.y + next())
            let c2 = CGPoint(x: base.x + next(), y: base.y + next())
            current = CGPoint(x: base.x + next(), y: base.y + next())
            path.addCurve(to: current, control1: c1, control2: c2); control = c2
        case "S":
            let c1 = CGPoint(x: 2 * current.x - control.x, y: 2 * current.y - control.y)
            let c2 = CGPoint(x: base.x + next(), y: base.y + next())
            current = CGPoint(x: base.x + next(), y: base.y + next())
            path.addCurve(to: current, control1: c1, control2: c2); control = c2
        case "Q":
            let c = CGPoint(x: base.x + next(), y: base.y + next())
            current = CGPoint(x: base.x + next(), y: base.y + next())
            path.addQuadCurve(to: current, control: c); control = c
        case "A":
            let r = next(); _ = next(); _ = next()
            let large = next() != 0, sweep = next() != 0
            let end = CGPoint(x: base.x + next(), y: base.y + next())
            arc(&path, from: current, to: end, radius: r, large: large, sweep: sweep)
            current = end
        case "Z":
            path.closeSubpath(); current = start
        default:
            i += 1
        }
        if command.uppercased() == "Z" { continue }
        if !hasNumber() { continue }
    }
    return path
}

/// A circular arc from `a` to `b` (the icons' arcs are all circles).
private func arc(_ path: inout Path, from a: CGPoint, to b: CGPoint, radius: CGFloat, large: Bool, sweep: Bool) {
    let dx = (b.x - a.x) / 2, dy = (b.y - a.y) / 2
    let d = sqrt(dx * dx + dy * dy)
    guard d > 0 else { return }
    let r = max(radius, d)
    let h = sqrt(max(0, r * r - d * d))
    // The centre is on the perpendicular through the midpoint, on the side the flags choose.
    let sign: CGFloat = large == sweep ? -1 : 1
    let mid = CGPoint(x: (a.x + b.x) / 2, y: (a.y + b.y) / 2)
    let centre = CGPoint(x: mid.x + sign * h * (-dy / d), y: mid.y + sign * h * (dx / d))
    let start = atan2(a.y - centre.y, a.x - centre.x), end = atan2(b.y - centre.y, b.x - centre.x)
    // SVG's sweep 1 is clockwise on screen; SwiftUI's `clockwise` is for a flipped y.
    path.addArc(center: centre, radius: r, startAngle: .radians(start), endAngle: .radians(end), clockwise: !sweep)
}

// MARK: - Buttons

/// `quiet`: grey text, no fill (Settings at the foot of a sidebar).
enum Kind { case plain, primary, danger, ghost, quiet }

/// A sheet's width: `wanted`, but never wider than the window it covers
/// (less a margin), so a small window keeps its sheets inside it.
@MainActor func sheetWidth(_ wanted: CGFloat) -> CGFloat {
    // The app's own window, not whatever is key while one sheet hands over to
    // the next (a closing sheet, a hint's panel): those made it 300.
    let windows = NSApp.windows.filter { $0.isVisible && !$0.isSheet && !($0 is NSPanel) && $0.styleMask.contains(.titled) }
    guard let w = windows.map(\.frame.width).max() else { return wanted }
    return max(300, min(wanted, w - 24))
}

/// How far inside its frame an icon's visible stroke starts, on one side:
/// the button's room around the glyph plus the empty margin in the icon's
/// 24 grid. A trailing icon button moves out by this much so what you see
/// lines up with the row's edge (`IconButton(edge:)`, `glyphEdge`).
func glyphInset(_ icon: String, size: CGFloat, frame: CGFloat = 32, stroke: CGFloat = 1.75, edge: HorizontalEdge) -> CGFloat {
    let b = svgPath(iconPaths[icon] ?? "").boundingRect
    let half = stroke * size / 24 / 2
    let room = (frame - size) / 2
    return edge == .leading ? room + b.minX * size / 24 - half : room + (24 - b.maxX) * size / 24 - half
}

extension View {
    /// Moves an icon (in a `frame`-wide button, or bare with `frame` = size)
    /// out by its inset, so its visible edge sits on the row's edge.
    func glyphEdge(_ edge: HorizontalEdge, _ icon: String, size: CGFloat = 18, frame: CGFloat = 32) -> some View {
        let inset = glyphInset(icon, size: size, frame: frame, edge: edge)
        return padding(.leading, edge == .leading ? -inset : 0).padding(.trailing, edge == .trailing ? -inset : 0)
    }
}

/// `.btn`, a Mac's push button: 32 high (33 on the window buttons' line, 34 in a
/// sheet's row), 14 point text, rounded 8 (`large`, a sheet's stacked buttons: 40; `small`: 28), grey, blue, red or just blue text.
/// A destructive button turns red by itself.
struct UuobButton: ButtonStyle {
    var kind: Kind = .plain
    var large = false
    /// `.btn.sm`: 24 high (Today in Calendar's header).
    var small = false
    init(_ kind: Kind = .plain, large: Bool = false, small: Bool = false) {
        self.kind = kind
        self.large = large
        self.small = small
    }
    @Environment(\.isEnabled) private var enabled
    /// Buttons side by side at the bottom of a sheet share its width (`.actions`).
    @Environment(\.fillButtons) private var fill
    /// The window buttons' line (33) or a sheet's row of buttons (34).
    @Environment(\.uuobControl) private var control
    /// A list's colour, on its page and sheets.
    @Environment(\.uuobTint) private var tint
    func makeBody(configuration: Configuration) -> some View {
        let kind = configuration.role == .destructive && self.kind == .plain ? .danger : self.kind
        let accent = tint ?? Look.accent
        let (bg, fg): (Color, Color) = switch kind {
        case .plain: (Look.surface2, Look.text)
        case .primary: (accent, .white)
        case .danger: (Look.dangerSoft, Look.danger)
        case .ghost: (.clear, tint ?? Look.accentText)
        case .quiet: (.clear, Look.text2)
        }
        let shape = RoundedRectangle(cornerRadius: small ? 7 : 8, style: .continuous)
        return configuration.label
            .font(.system(size: small ? 13 : 14, weight: kind == .primary || kind == .danger ? .semibold : .medium))
            .foregroundStyle(fg)
            .padding(.horizontal, large ? 20 : small ? 10 : 14)
            .frame(maxWidth: fill ? .infinity : nil, minHeight: large ? 40 : small ? 28 : control ?? 32)
            .background(bg.opacity(configuration.isPressed ? 0.8 : 1), in: shape)
            .scaleEffect(configuration.isPressed ? 0.97 : 1)
            .opacity(enabled ? 1 : 0.45)
            .contentShape(shape)
            .animation(.easeOut(duration: 0.12), value: configuration.isPressed)
    }
}

private struct FillButtons: EnvironmentKey { static let defaultValue = false }
private struct ControlKey: EnvironmentKey { static let defaultValue: CGFloat? = nil }
extension EnvironmentValues {
    /// The height of buttons, icon buttons and segments here, when it isn't
    /// their own: 33 on the window buttons' line, 34 in a sheet's row of buttons.
    var uuobControl: CGFloat? {
        get { self[ControlKey.self] }
        set { self[ControlKey.self] = newValue }
    }
}
extension EnvironmentValues {
    var fillButtons: Bool {
        get { self[FillButtons.self] }
        set { self[FillButtons.self] = newValue }
    }
}

/// `.icon-btn`: 32 points (33 on the window buttons' line), grey until
/// hovered, rounded 8 like a Mac's toolbar buttons.
struct IconButtonStyle: ButtonStyle {
    @State private var hover = false
    @Environment(\.uuobControl) private var control
    func makeBody(configuration: Configuration) -> some View {
        let shape = RoundedRectangle(cornerRadius: 8, style: .continuous)
        let d = control == WindowButtonsLine.control ? WindowButtonsLine.control : min(control ?? 32, 32)
        return configuration.label
            .foregroundStyle(hover ? Look.text : Look.text2)
            .frame(width: d, height: d)
            .background(hover || configuration.isPressed ? Look.hover : .clear, in: shape)
            .contentShape(shape)
            .onHover { hover = $0 }
    }
}

// MARK: - Switch and segments

/// `.switch`, a Mac's: 40 by 24, green when on; the knob springs across.
struct UuobSwitch: ToggleStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: 12) {
            configuration.label
            Spacer(minLength: 0)
            Capsule().fill(configuration.isOn ? Look.ok : Look.switchOff)
                .frame(width: 40, height: 24)
                .overlay(alignment: configuration.isOn ? .trailing : .leading) {
                    Circle().fill(.white).frame(width: 20, height: 20).padding(2).shadow(color: .black.opacity(0.3), radius: 1.5, y: 1)
                }
                .animation(.spring(response: 0.3, dampingFraction: 0.65), value: configuration.isOn)
                .onTapGesture { configuration.isOn.toggle() }
                .accessibilityElement().accessibilityAddTraits(.isButton).accessibilityValue(configuration.isOn ? "On" : "Off")
        }
    }
}

/// `.segmented`: a grey track, the chosen one raised.
/// Segments, a Mac's: 32 high, 33 on the window buttons' line (a 3 inset
/// track of radius 9, segments of radius 6 inside it), labels 14 at weight 560.
struct Segmented: View {
    static let font = Font(NSFont.systemFont(ofSize: 14, weight: NSFont.Weight(rawValue: 0.265)))
    @Environment(\.uuobControl) private var control
    let options: [(value: String, label: String)]
    @Binding var selection: String
    var stretch = false

    var body: some View {
        HStack(spacing: 2) {
            ForEach(options, id: \.value) { o in
                let on = o.value == selection
                Button { selection = o.value } label: {
                    Text(o.label).font(Self.font).lineLimit(1)
                        .foregroundStyle(on ? Look.text : Look.text2)
                        .padding(.horizontal, stretch ? 8 : 12)
                        .frame(maxWidth: stretch ? .infinity : nil, minHeight: (control ?? 32) - 6, maxHeight: (control ?? 32) - 6)
                        .background(on ? Look.raised : .clear, in: RoundedRectangle(cornerRadius: 6, style: .continuous))
                        .shadow(color: on ? .black.opacity(0.25) : .clear, radius: 1.5, y: 1)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
            }
        }
        .padding(3)
        .background(Look.surface2, in: RoundedRectangle(cornerRadius: 9, style: .continuous))
        .fixedSize(horizontal: !stretch, vertical: true)
    }
}

extension Segmented {
    /// A segmented choice that runs `pick` when changed (for values kept elsewhere).
    init(_ options: [(String, String)], selected: String, stretch: Bool = false, pick: @escaping (String) -> Void) {
        self.options = options.map { (value: $0.0, label: $0.1) }
        self._selection = Binding(get: { selected }, set: pick)
        self.stretch = stretch
    }
}

// MARK: - Pages, groups, rows

/// A narrow window (below 600 points): pages take less room at the sides and
/// a smaller title. `SidebarScaffold` sets it; set it yourself without one.
private struct CompactKey: EnvironmentKey { static let defaultValue = false }
extension EnvironmentValues {
    var uuobCompact: Bool {
        get { self[CompactKey.self] }
        set { self[CompactKey.self] = newValue }
    }
}

/// Where a page's title row starts: 16 under the top row (the window buttons' line, 52)
/// (`WindowButtonsLine.below`), the same open or closed. `SidebarScaffold` sets it.
private struct TopKey: EnvironmentKey { static let defaultValue: CGFloat = 68 }
/// The foot of the window buttons' line with the controls on it (`SidebarScaffold` sets it).
private struct BarKey: EnvironmentKey { static let defaultValue: CGFloat = 52 }
/// The page's title goes on the top row (`uuobToolbar(leading:)`), not a row
/// of its own: the sidebar is open and the content wide enough (`SidebarScaffold` sets it).
private struct TitleOnBarKey: EnvironmentKey { static let defaultValue = false }
extension EnvironmentValues {
    var uuobTitleOnBar: Bool {
        get { self[TitleOnBarKey.self] }
        set { self[TitleOnBarKey.self] = newValue }
    }
    var uuobTop: CGFloat {
        get { self[TopKey.self] }
        set { self[TopKey.self] = newValue }
    }
    var uuobBar: CGFloat {
        get { self[BarKey.self] }
        set { self[BarKey.self] = newValue }
    }
}

private struct PageScroll: ViewModifier {
    @Environment(\.uuobBar) private var bar
    func body(content: Content) -> some View { content.contentMargins(.top, bar, for: .scrollIndicators) }
}
extension View {
    /// A page's scroll view, under the window buttons: its scroll bar starts
    /// below their line, clear of the controls on it (a +, Share).
    func uuobPageScroll() -> some View { modifier(PageScroll()) }
}

extension View {
    /// A page's frame, the same in every app: its column no wider than
    /// `maxWidth` (nil: as wide as the window) and centred, 20 points at the
    /// sides (12 in a narrow window, `uuobCompact`), the title row 16 under the
    /// top row (`uuobTop`), `bottom` (32) under it.
    func pageFrame(maxWidth: CGFloat? = 680, bottom: CGFloat = 32) -> some View {
        modifier(PageFrame(maxWidth: maxWidth, bottom: bottom))
    }
}

struct PageFrame: ViewModifier {
    let maxWidth: CGFloat?
    var bottom: CGFloat = 32
    @Environment(\.uuobCompact) private var compact
    @Environment(\.uuobTop) private var top

    /// The room at a page's sides.
    static func side(compact: Bool) -> CGFloat { compact ? 12 : 20 }
    /// From the top of the title's line to its capitals (`Toolbar`'s 30 or 24 bold).
    static func titleCapGap(compact: Bool) -> CGFloat {
        let f = NSFont.systemFont(ofSize: PageTitle.size(compact: compact), weight: .bold)
        return f.ascender - f.capHeight
    }

    func body(content: Content) -> some View {
        content
            .frame(maxWidth: maxWidth)
            .padding(.horizontal, Self.side(compact: compact)).padding(.top, top).padding(.bottom, bottom)
            .frame(maxWidth: .infinity)
    }
}

/// A page as UUOB's always were: the toolbar (a large title, `trailing` at its
/// right), `lead` in grey under it, the content in a column no wider than 680
/// points (`pageFrame`). With `back`, a link above the title goes back.
struct Page<Content: View, Trailing: View>: View {
    let title: String
    var lead: String = ""
    var back: (() -> Void)? = nil
    @ViewBuilder var trailing: Trailing
    @ViewBuilder var content: Content

    /// The width an always-shown scroll bar takes from the page (0 for overlay scroll bars).
    @State private var scroller: CGFloat = 0
    @State private var pageWidth: CGFloat = 0
    @State private var scrollWidth: CGFloat = 0

    var body: some View {
        ScrollView { VStack(spacing: 0) {
            // The width the scroll view leaves its page: less than its own when
            // a scroll bar ("Show scroll bars: Always") stands beside it.
            GeometryReader { g in Color.clear.preference(key: PageWidthKey.self, value: g.size.width) }.frame(height: 0)
            VStack(alignment: .leading, spacing: 0) {
                if let back {
                    Button(action: back) { HStack(spacing: 2) { Ico("back", size: 16); Text("Back") } }
                        .buttonStyle(UuobButton(.ghost)).padding(.leading, -14).glyphEdge(.leading, "back", size: 16, frame: 16).padding(.bottom, 8)
                }
                Toolbar(title: Text(title).fontWeight(.bold)) { trailing }
                if !lead.isEmpty {
                    Text(lead).font(.system(size: 14)).foregroundStyle(Look.text2).padding(.bottom, 12).frame(maxWidth: 560, alignment: .leading)
                }
                content
            }
            .pageFrame(maxWidth: 680)
            // The scroll bar sits in the right margin, so the page keeps the
            // same room on both sides of the window.
            .padding(.trailing, -scroller)
        } }
        .uuobPageScroll()
        .background(GeometryReader { g in Color.clear.preference(key: ScrollWidthKey.self, value: g.size.width) })
        .onPreferenceChange(PageWidthKey.self) { inner in pageWidth = inner }
        .onPreferenceChange(ScrollWidthKey.self) { outer in scrollWidth = outer }
        .onChange(of: pageWidth) { scroller = max(0, scrollWidth - pageWidth) }
        .onChange(of: scrollWidth) { scroller = max(0, scrollWidth - pageWidth) }
        .background(Look.bg)
        .buttonStyle(UuobButton())
        .toggleStyle(UuobSwitch())
        .foregroundStyle(Look.text)
        .navigationBarBackButtonHidden(true)
    }
}

private struct PageWidthKey: PreferenceKey {
    static let defaultValue: CGFloat = 0
    static func reduce(value: inout CGFloat, nextValue: () -> CGFloat) { value = max(value, nextValue()) }
}
private struct ScrollWidthKey: PreferenceKey {
    static let defaultValue: CGFloat = 0
    static func reduce(value: inout CGFloat, nextValue: () -> CGFloat) { value = max(value, nextValue()) }
}

/// Parts of a status line ("Offline", "Linux", "UUOB 0.5.0") joined by " · ":
/// a part never breaks inside, and the dot stays at the end of a line, so a
/// wrapped line never starts with "·".
func dotLine(_ parts: [String]) -> String {
    parts.filter { !$0.isEmpty }.map { $0.replacingOccurrences(of: " ", with: "\u{00A0}") }.joined(separator: "\u{00A0}· ")
}

extension Page where Trailing == EmptyView {
    init(title: String, lead: String = "", back: (() -> Void)? = nil, @ViewBuilder content: () -> Content) {
        self.title = title
        self.lead = lead
        self.back = back
        self.trailing = EmptyView()
        self.content = content()
    }
}

/// `.section-label`: small capitals, grey.
struct SectionLabel: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View {
        Text(text.uppercased()).font(.system(size: 12, weight: .semibold)).tracking(0.3).foregroundStyle(Look.text3)
    }
}

/// `.group`: rows on one card with a hairline edge, a line between rows;
/// a label above it, a note under it. (Like Form's Section, which it replaces.)
struct Card<Content: View, Header: View, Footer: View>: View {
    /// The first section of a page: no section gap above it (`.firstSection()`).
    @Environment(\.uuobFirstSection) private var first
    @ViewBuilder var content: Content
    @ViewBuilder var header: Header
    @ViewBuilder var footer: Footer

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            header
            _VariadicView.Tree(Rows()) { content }
                .background(Look.surface, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(Look.line))
            footer.font(.system(size: 12)).foregroundStyle(Look.text2).padding(.top, 2)
        }
        .padding(.top, first ? 0 : 24)
    }

    /// Each child a row: 8 by 14 points of room, at least 40 high (a Mac's form row), a hairline above all but the first.
    struct Rows: _VariadicView_MultiViewRoot {
        func body(children: _VariadicView.Children) -> some View {
            VStack(spacing: 0) {
                ForEach(children) { child in
                    if child.id != children.first?.id { Rectangle().fill(Look.line).frame(height: 1) }
                    child.padding(.horizontal, 14).padding(.vertical, 10).frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                }
            }
        }
    }
}

private struct FirstSectionKey: EnvironmentKey { static let defaultValue = false }
extension EnvironmentValues {
    var uuobFirstSection: Bool {
        get { self[FirstSectionKey.self] }
        set { self[FirstSectionKey.self] = newValue }
    }
}

extension View {
    /// The page's first card: it starts 14 under the title row, without the
    /// 20 of room between sections.
    func firstSection() -> some View { environment(\.uuobFirstSection, true) }
}

/// A card row led by a tile or a face (a device, an app, a person): the tile
/// is 32 (rounded 8), with 14 of room above and below, so a row of one or two
/// lines is 60 high and its text sits centred on the tile. Taller text (a
/// wrapped line, a third line) starts level with the tile's top. `trailing`
/// (buttons, a chevron) is centred on the tile. Use it as a child of `Card`,
/// which gives the room at the sides.
struct TileRow<Tile: View, Content: View, Trailing: View>: View {
    var spacing: CGFloat = 12
    @ViewBuilder var tile: Tile
    @ViewBuilder var content: Content
    @ViewBuilder var trailing: Trailing

    init(spacing: CGFloat = 12, @ViewBuilder tile: () -> Tile, @ViewBuilder content: () -> Content, @ViewBuilder trailing: () -> Trailing) {
        self.spacing = spacing; self.tile = tile(); self.content = content(); self.trailing = trailing()
    }

    var body: some View {
        TileRowLayout(spacing: spacing) {
            tile.frame(width: TileRowLayout.tile, height: TileRowLayout.tile)
            content.frame(maxWidth: .infinity, alignment: .leading)
            HStack(spacing: 8) { trailing }.fixedSize()
        }
        // With the card row's 8: 12 above and below the tile.
        .padding(.vertical, 4)
    }
}

extension TileRow where Trailing == EmptyView {
    init(spacing: CGFloat = 12, @ViewBuilder tile: () -> Tile, @ViewBuilder content: () -> Content) {
        self.init(spacing: spacing, tile: tile, content: content, trailing: { EmptyView() })
    }
}

/// Tile, text, trailing: the text centred on the tile while it is one or two
/// lines (a 14 line and a 12 one), else top-aligned with it.
struct TileRowLayout: Layout {
    var spacing: CGFloat = 12
    static let tile: CGFloat = 32
    static var twoLines: CGFloat { ceil(textLineHeight(14) + 1 + textLineHeight(12)) + 5 }

    private func measure(_ width: CGFloat, _ subviews: Subviews) -> (text: CGSize, trailing: CGSize, textWidth: CGFloat) {
        let trailing = subviews.count > 2 ? subviews[2].sizeThatFits(.unspecified) : .zero
        let textWidth = max(0, width - Self.tile - spacing - (trailing.width > 0 ? trailing.width + spacing : 0))
        let text = subviews.count > 1 ? subviews[1].sizeThatFits(ProposedViewSize(width: textWidth, height: nil)) : .zero
        return (text, trailing, textWidth)
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? 480
        let m = measure(width, subviews)
        let height = m.text.height <= Self.twoLines ? Self.tile : m.text.height
        return CGSize(width: width, height: max(height, m.trailing.height))
    }

    func placeSubviews(in b: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        let m = measure(b.width, subviews)
        let mid = b.minY + Self.tile / 2
        subviews[0].place(at: CGPoint(x: b.minX, y: b.minY), proposal: ProposedViewSize(width: Self.tile, height: Self.tile))
        if subviews.count > 1 {
            let y = m.text.height <= Self.twoLines ? mid - m.text.height / 2 : b.minY
            subviews[1].place(at: CGPoint(x: b.minX + Self.tile + spacing, y: y), proposal: ProposedViewSize(width: m.textWidth, height: m.text.height))
        }
        if subviews.count > 2 {
            subviews[2].place(at: CGPoint(x: b.maxX - m.trailing.width, y: mid - m.trailing.height / 2), proposal: ProposedViewSize(m.trailing))
        }
    }
}

extension Card where Header == EmptyView, Footer == EmptyView {
    init(@ViewBuilder content: () -> Content) {
        self.content = content(); self.header = EmptyView(); self.footer = EmptyView()
    }
}

extension Card where Header == SectionLabel, Footer == EmptyView {
    init(_ title: String, @ViewBuilder content: () -> Content) {
        self.content = content(); self.header = SectionLabel(title); self.footer = EmptyView()
    }
}

extension Card where Footer == EmptyView {
    init(@ViewBuilder content: () -> Content, @ViewBuilder header: () -> Header) {
        self.content = content(); self.header = header(); self.footer = EmptyView()
    }
}


// MARK: - Rows like the event card's

/// A row as the event card draws them (and so the edit window and Settings):
/// a grey icon (18), then the content (14), at least 48 high, a hairline
/// under it unless it is the last. No boxes: the lines are enough.
struct IconRow<Content: View>: View {
    let icon: String?
    var last = false
    @ViewBuilder var content: Content
    init(_ icon: String?, last: Bool = false, @ViewBuilder content: () -> Content) {
        self.icon = icon; self.last = last; self.content = content()
    }
    var body: some View {
        HStack(spacing: 12) {
            if let icon { Ico(icon, size: 18, stroke: 1.8).foregroundStyle(Look.text2).frame(width: 20) } else { Color.clear.frame(width: 20, height: 1) }
            content
        }
        .font(.system(size: 14))
        .frame(maxWidth: .infinity, minHeight: 36, alignment: .leading)
        // 48 in all: a 32 control (a switch, a date) has 8 above and below it.
        .padding(.vertical, 6)
        .overlay(alignment: .bottom) { if !last { Rectangle().fill(Look.line).frame(height: 1) } }
        .contentShape(Rectangle())
    }
}

/// A small grey heading over a few rows ("Views"): the section label, with
/// a section's room above it.
struct RowsLabel: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View {
        SectionLabel(text).padding(.top, 24).padding(.bottom, 4)
    }
}

/// A plain line of text that opens a menu (the card's alert line): no box.
struct PlainMenu: View {
    let label: String
    let items: [(String, () -> Void)]
    var color: Color = Look.text
    var body: some View {
        Menu {
            ForEach(Array(items.enumerated()), id: \.offset) { _, it in Button(it.0, action: it.1) }
        } label: {
            HStack(spacing: 5) {
                Text(label).lineLimit(1)
                Ico("chevron", size: 12).rotationEffect(.degrees(90)).foregroundStyle(Look.text2)
            }
            .foregroundStyle(color).contentShape(Rectangle())
        }
        .menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden).fixedSize()
    }
}

/// `.tag`: "This device", small and blue in a pill.
struct Tag: View {
    let text: String
    /// A palette name ("blue", "teal", "purple"): its badge text on a soft fill, 4.5:1 or more.
    var color = "blue"
    init(_ text: String, color: String = "blue") { self.text = text; self.color = color }
    var body: some View {
        Text(text).font(.system(size: 12, weight: .semibold)).lineLimit(1).foregroundStyle(Palette.badge(color))
            .padding(.horizontal, 7).padding(.vertical, 1).background(Palette.soft(color), in: Capsule())
            .fixedSize()
    }
}

// MARK: - Rows, fields, confirmations

/// A row: what it is on the left, a control on the right (Form's LabeledContent, outside a Form).
/// `alignment: .firstTextBaseline` for a list of values: the label on their first line.
struct Trailing<Label: View, Content: View>: View {
    var alignment: VerticalAlignment = .center
    @ViewBuilder var content: Content
    @ViewBuilder var label: Label
    var body: some View {
        HStack(alignment: alignment, spacing: 12) {
            label
            Spacer(minLength: 0)
            content
        }
    }
}

extension Trailing where Label == Text {
    init(_ title: String, alignment: VerticalAlignment = .center, @ViewBuilder content: () -> Content) {
        self.alignment = alignment
        self.content = content()
        self.label = Text(title).font(.system(size: 14, weight: .semibold))
    }
}

/// `.field`, a Mac's: 32 high, 14 point text, rounded 8, on grey; a blue ring while typing.
struct UuobField: TextFieldStyle {
    @FocusState private var focused: Bool
    func _body(configuration: TextField<Self._Label>) -> some View {
        configuration
            .textFieldStyle(.plain)
            .font(.system(size: 14))
            .focused($focused)
            .padding(.horizontal, 10)
            .frame(minHeight: 32)
            .background(focused ? Look.surface : Look.surface2, in: RoundedRectangle(cornerRadius: 8, style: .continuous))
            .overlay(RoundedRectangle(cornerRadius: 8, style: .continuous).strokeBorder(focused ? Look.accent : Look.line))
            .focusRing(RoundedRectangle(cornerRadius: 8, style: .continuous), on: focused)
    }
}

extension View {
    /// The keyboard focus ring (rule 14): 2 wide, 2 off the control, following
    /// its shape outwards (`shape` is the control's own), so the corners stay concentric.
    func focusRing<S: InsettableShape>(_ shape: S, on: Bool, color: Color = Look.accent) -> some View {
        overlay(shape.inset(by: -3).stroke(on ? color : .clear, lineWidth: 2))
            .focusEffectDisabled()
    }

    /// A small value in a box, like a date field's beside it (a time): 24 high, rounded 6, on grey.
    func valueBox() -> some View {
        padding(.horizontal, 8).frame(minHeight: 24)
            .background(Look.surface2, in: RoundedRectangle(cornerRadius: 6, style: .continuous))
    }
}

/// A question before something that can't be undone, as one of UUOB's sheets.
struct ConfirmSheet: View {
    @Environment(\.dismiss) private var dismiss
    let title: String
    let message: String
    let action: String
    let perform: () -> Void

    var body: some View {
        SheetFrame(title: title, lead: message) {
            EmptyView()
        } buttons: {
            Button(action, role: .destructive) {
                perform()
                dismiss()
            }
            .buttonStyle(UuobButton(.danger, large: true)).keyboardShortcut(.defaultAction)
            Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
        }
    }
}

extension View {
    /// Asks `title` (with `message`) in a sheet; `perform` runs on `action`.
    func confirm(_ title: String, isPresented: Binding<Bool>, message: String, action: String, perform: @escaping () -> Void) -> some View {
        sheet(isPresented: isPresented) { ConfirmSheet(title: title, message: message, action: action, perform: perform) }
    }
}

// MARK: - What the apps add

/// The calendar colours every app shares (tokens.css `--c-*`), light and dark.
enum Palette {
    static let names = ["blue", "red", "orange", "yellow", "green", "teal", "purple", "pink"]
    /// The colour's light and dark values.
    static func hex(_ name: String) -> (light: UInt32, dark: UInt32) {
        switch name {
        case "red": (0xff3b30, 0xff453a)
        case "orange": (0xff9500, 0xff9f0a)
        case "yellow": (0xffcc00, 0xffd60a)
        case "green": (0x34c759, 0x30d158)
        case "teal": (0x30b0c7, 0x40c8e0)
        case "purple": (0xaf52de, 0xbf5af2)
        case "pink": (0xff2d55, 0xff375f)
        default: (0x007aff, 0x0a84ff)
        }
    }
    static func color(_ name: String) -> Color { let h = hex(name); return Color(light: h.light, dark: h.dark) }

    /// The colour as text (a list's title, a 13-point list name): darker in
    /// light, so it reads at 4.5:1 or more on the page (#f5f5f7) and on cards.
    static func text(_ name: String) -> Color {
        let light: UInt32 = switch name {
        case "red": 0xd70015
        case "orange": 0xc93400
        case "yellow": 0xb25000
        case "green": 0x1e7b34
        case "teal": 0x0071a4
        case "purple": 0x8944ab
        case "pink": 0xd30f45
        default: 0x0066d6
        }
        return Color(light: light, dark: hex(name).dark)
    }

    /// A badge's text on `soft(name)`: 4.5:1 or more on a card or sheet, in every look.
    static func badge(_ name: String) -> Color {
        let (light, dark): (UInt32, UInt32) = switch name {
        case "red": (0xcc0014, 0xff918b)
        case "orange": (0xc93400, 0xffa922)
        case "yellow": (0xb25000, 0xffd60a)
        case "green": (0x1e7b34, 0x45d669)
        case "teal": (0x0071a4, 0x53cee3)
        case "purple": (0x8944ab, 0xd99ef7)
        case "pink": (0xc80e42, 0xff89a1)
        default: (0x0066d6, 0x6eb6ff)
        }
        return Color(light: light, dark: dark)
    }

    /// A badge's soft fill.
    static func soft(_ name: String) -> Color { let h = hex(name); return Color(light: h.light, dark: h.dark, lightAlpha: 0.12, darkAlpha: 0.16) }

    /// `color-mix(in srgb, <name>, <toward> t)`, light and dark: `toward` is (light, dark) too.
    static func mix(_ name: String, toward: (UInt32, UInt32), _ t: Double) -> Color {
        let h = hex(name)
        return Color(light: blend(h.light, toward.0, t), dark: blend(h.dark, toward.1, t))
    }

    /// The page and text colours, for `mix`.
    static var bg: (UInt32, UInt32) { (0xf5f5f7, Appearance.shared.oled ? 0x000000 : 0x1c1c1e) }
    static var text: (UInt32, UInt32) { (0x1d1d1f, Appearance.shared.oled ? 0xf5f5f7 : 0xe8e8eb) }
}

/// `a` with `t` of `b` mixed in.
func blend(_ a: UInt32, _ b: UInt32, _ t: Double) -> UInt32 {
    func ch(_ v: UInt32, _ s: UInt32) -> Double { Double((v >> s) & 0xff) }
    func one(_ s: UInt32) -> UInt32 { UInt32((ch(a, s) * (1 - t) + ch(b, s) * t).rounded()) << s }
    return one(16) | one(8) | one(0)
}

/// An icon on a round colour (a smart list, a list, a calendar).
struct Circled: View {
    let icon: String
    let color: Color
    var size: CGFloat = 24
    var body: some View {
        Circle().fill(color).frame(width: size, height: size)
            .overlay(Ico(icon, size: size * 0.55, stroke: 2.2).foregroundStyle(.white))
    }
}

/// `.check`: a round tick box; `ring` (a list's colour) rings it and fills it when on.
struct Check: View {
    let on: Bool
    var ring: Color? = nil
    var size: CGFloat = 20
    @Environment(\.uuobTint) private var tint
    var body: some View {
        ZStack {
            Circle().strokeBorder(on ? (ring ?? tint ?? Look.accent) : (ring ?? Look.text3), lineWidth: size < 20 ? 1.5 : 1.75)
            if on {
                Circle().fill(ring ?? tint ?? Look.accent)
                Ico("check", size: size * 0.64, stroke: size < 20 ? 2.6 : 3).foregroundStyle(.white)
            }
        }
        .frame(width: size, height: size)
        // An empty ring is only its stroke: without this a click in its middle misses.
        .contentShape(Circle())
        .animation(.easeOut(duration: 0.22), value: on)
    }
}

/// A button with just an icon (`.icon-btn`): an 18 glyph (smaller if asked)
/// in a 32 target (33 on the window buttons' line), a Mac's toolbar button.
/// Every one says what it does on hover (`help`, with its shortcut: "Delete (⌘⌫)").
/// `edge`: the row's last (or first) control, its glyph moved onto the row's edge.
struct IconButton: View {
    let icon: String
    var size: CGFloat = 18
    var help: String
    var edge: HorizontalEdge? = nil
    let action: () -> Void
    init(_ icon: String, size: CGFloat = 18, help: String, edge: HorizontalEdge? = nil, action: @escaping () -> Void) {
        self.icon = icon
        self.size = min(size, 18)
        self.help = help
        self.edge = edge
        self.action = action
    }
    var body: some View {
        let b = Button(action: action) { Ico(icon, size: size) }.buttonStyle(IconButtonStyle()).uuobHint(help)
        if let edge { b.glyphEdge(edge, icon, size: size) } else { b }
    }
}

/// A sheet's title, a Mac's: 20 semibold, its capitals 20 under the sheet's
/// top (like the 20 at its left), not its line box.
enum SheetTitle {
    static let size: CGFloat = 20
    /// The room at a sheet's sides and foot.
    static let side: CGFloat = 20
    /// A row of buttons in a sheet (Delete … Cancel, Save): 34 high.
    static let rowButton: CGFloat = 34
    static let font = NSFont.systemFont(ofSize: size, weight: .semibold)
    /// From the top of the title's line to the top of its capitals.
    static var gap: CGFloat { font.ascender - font.capHeight }
    /// The room above a title alone.
    static var top: CGFloat { 20 - gap }
    /// The room above the title of a sheet with ✕ in its corner: 40 to its capitals.
    static var topUnderClose: CGFloat { 40 - gap }
    /// The ✕ (and the sheet's other buttons up there): as far from the sheet's top as from its right.
    static let corner: CGFloat = 10
}

/// A sheet's top-right corner: its buttons (Edit), then ✕, `SheetTitle.corner` from both edges.
struct SheetCorner<Actions: View>: ViewModifier {
    var help = "Close (Esc)"
    var glyph: CGFloat = 18
    let onClose: () -> Void
    @ViewBuilder var actions: () -> Actions
    func body(content: Content) -> some View {
        content.overlay(alignment: .topTrailing) {
            HStack(spacing: 4) {
                actions()
                IconButton("close", size: glyph, help: help, action: onClose).keyboardShortcut(.cancelAction)
            }
            .padding(.top, SheetTitle.corner).padding(.trailing, SheetTitle.corner)
        }
    }
}

extension View {
    /// ✕ (with `actions` before it) in the sheet's top-right corner.
    func sheetCorner<A: View>(help: String = "Close (Esc)", glyph: CGFloat = 18, onClose: @escaping () -> Void, @ViewBuilder actions: @escaping () -> A) -> some View {
        modifier(SheetCorner(help: help, glyph: glyph, onClose: onClose, actions: actions))
    }
    func sheetCorner(help: String = "Close (Esc)", glyph: CGFloat = 18, onClose: @escaping () -> Void) -> some View {
        sheetCorner(help: help, glyph: glyph, onClose: onClose) { EmptyView() }
    }
    /// A sheet's ScrollView under `sheetCorner` (which goes on the ScrollView,
    /// not inside it, so ✕ stays in the corner however it scrolls and
    /// whatever scroll bar shows): its scroll bar starts under ✕.
    func sheetScroll() -> some View {
        contentMargins(.top, SheetTitle.corner + 32, for: .scrollIndicators)
    }
}

/// `.sheet`: maybe a picture (`art`: an app's tile, a tick), a title, an
/// optional line, the content, then the buttons one under another, full
/// width and 32 high, the main one first (an "ask" sheet). 16 points of
/// room (to the title's capitals at the top), 460 wide.
struct SheetFrame<Art: View, Content: View, Buttons: View>: View {
    let title: String
    var lead: String? = nil
    var center = false
    @ViewBuilder var art: Art
    @ViewBuilder var content: Content
    @ViewBuilder var buttons: Buttons

    var body: some View {
        VStack(alignment: center ? .center : .leading, spacing: 12) {
            if Art.self != EmptyView.self { art.padding(.top, SheetTitle.gap) }
            if !title.isEmpty {
                Text(title).font(.system(size: SheetTitle.size, weight: .semibold)).tracking(-0.2).multilineTextAlignment(center ? .center : .leading)
            }
            if let lead { Text(lead).font(.system(size: 14)).foregroundStyle(Look.text2).multilineTextAlignment(center ? .center : .leading).fixedSize(horizontal: false, vertical: true) }
            content
            VStack(spacing: 8) {
                buttons
            }
            .environment(\.fillButtons, true)
            .padding(.top, 4)
        }
        .padding(.horizontal, SheetTitle.side).padding(.bottom, SheetTitle.side).padding(.top, SheetTitle.top)
        .frame(width: sheetWidth(460))
        .background(Look.elevated)
        .foregroundStyle(Look.text)
        .buttonStyle(UuobButton(large: true))
        .toggleStyle(UuobSwitch())
        .textFieldStyle(UuobField())
    }
}

extension SheetFrame where Art == EmptyView {
    init(title: String, lead: String? = nil, center: Bool = false, @ViewBuilder content: () -> Content, @ViewBuilder buttons: () -> Buttons) {
        self.init(title: title, lead: lead, center: center, art: { EmptyView() }, content: content, buttons: buttons)
    }
}

/// A sheet asking which of a few answers; each button: (label, kind, what it does).
struct ChoiceSheet: View {
    @Environment(\.dismiss) private var dismiss
    let title: String
    let message: String
    let choices: [(String, Kind, () -> Void)]
    var cancel = true

    var body: some View {
        VStack(spacing: 0) {
            SheetFrame(title: title, lead: message) {
                EmptyView()
            } buttons: {
                ForEach(Array(choices.enumerated()), id: \.offset) { _, c in
                    Button(c.0) {
                        c.2()
                        dismiss()
                    }
                    .buttonStyle(UuobButton(c.1, large: true))
                }
                if cancel {
                    Button("Cancel") { dismiss() }.buttonStyle(UuobButton(large: true)).keyboardShortcut(.cancelAction)
                }
            }
        }
        .background(Look.elevated)
    }
}

/// `.toast`: a short message in a pill, centred 24 points above the window's
/// foot ("Copied", "Waiting for UUOB…"); `warn` in the warning colour.
/// Nothing while the text is empty. Put it in an overlay at the bottom.
struct Toast: View {
    let text: String
    var warn = false
    var body: some View {
        if !text.isEmpty {
            Text(text).font(.system(size: 14, weight: .medium))
                .foregroundStyle(warn ? Look.warn : Look.text)
                .multilineTextAlignment(.center)
                .padding(.horizontal, 16).padding(.vertical, 10)
                .background(Look.elevated, in: Capsule())
                .overlay(Capsule().strokeBorder(Look.lineStrong))
                .shadow(color: .black.opacity(0.25), radius: 14, y: 8)
                .padding(.horizontal, 24).padding(.bottom, 24)
                .transition(.move(edge: .bottom).combined(with: .opacity))
        }
    }
}

/// The palette's colours to choose one from (a list's, a calendar's): 24
/// points each, 8 apart, the chosen one ringed; each says its name on hover.
struct ColorSwatches: View {
    @Binding var selection: String
    var body: some View {
        HStack(spacing: 8) {
            ForEach(Palette.names, id: \.self) { c in
                Button { selection = c } label: {
                    Circle().fill(Palette.color(c)).frame(width: 24, height: 24)
                        .overlay(Circle().strokeBorder(Look.elevated, lineWidth: c == selection ? 3 : 0))
                        .overlay(Circle().strokeBorder(Look.text2, lineWidth: c == selection ? 2 : 0).padding(-4))
                        .contentShape(Circle())
                }
                .buttonStyle(SwatchPress()).uuobHint(c)
            }
        }
    }

    /// A swatch shrinks a little while pressed.
    private struct SwatchPress: ButtonStyle {
        func makeBody(configuration: Configuration) -> some View {
            configuration.label.scaleEffect(configuration.isPressed ? 0.94 : 1).animation(.easeOut(duration: 0.12), value: configuration.isPressed)
        }
    }
}

// MARK: - Hints

extension View {
    /// The short hint a pointer resting on it shows ("Info (⌘I)"), as other
    /// programs do: a small label under the pointer after a moment, gone on
    /// moving away or clicking. Drawn in a window of its own, so nothing in the
    /// app's window covers it; read out by VoiceOver as the label.
    func uuobHint(_ text: String) -> some View {
        modifier(HintOnHover(text: text))
    }
}

private struct HintOnHover: ViewModifier {
    let text: String
    func body(content: Content) -> some View {
        content
            .accessibilityLabel(text)
            // Also the help text (AXHelp), which .help() gave before: what
            // scripts and assistive tools find a button by, without the
            // system's own tooltip on top of this one.
            .accessibilityHint(text)
            .onHover { inside in inside ? HintPanel.shared.arm(text) : HintPanel.shared.hide() }
            .onDisappear { HintPanel.shared.hide() }
    }
}

/// The one hint on screen.
@MainActor final class HintPanel {
    static let shared = HintPanel()
    private var panel: NSPanel?
    private var timer: Timer?
    private var clicks: Any?

    func arm(_ text: String) {
        hide()
        guard !text.isEmpty else { return }
        timer = Timer.scheduledTimer(withTimeInterval: 0.7, repeats: false) { _ in
            MainActor.assumeIsolated { self.show(text) }
        }
        // A click, key or scroll while waiting (a click that opens a sheet) means
        // no hint at all, not one shown over what the click opened.
        clicks = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown, .keyDown, .scrollWheel]) { e in
            MainActor.assumeIsolated { self.hide() }
            return e
        }
    }

    private func show(_ text: String) {
        let view = NSHostingView(rootView: HintLabel(text: text))
        // The size from the words themselves (HintLabel's font and padding):
        // a hosting view not yet in a window can measure itself too small and
        // then grow the panel past the screen's edge, so it doesn't size it.
        view.sizingOptions = []
        let words = (text as NSString).size(withAttributes: [.font: NSFont.systemFont(ofSize: 12)])
        view.frame.size = NSSize(width: ceil(words.width) + 18, height: ceil(words.height) + 10)
        // Never narrower than the label lays itself out. Kept in `size`: the
        // panel resizes its content view to its own frame, so the view's frame
        // can't be read back once it's in the panel.
        let laid = view.fittingSize
        let size = NSSize(width: max(view.frame.width, ceil(laid.width)), height: max(view.frame.height, ceil(laid.height)))
        let p = panel ?? {
            let p = NSPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: true)
            p.isOpaque = false
            p.backgroundColor = .clear
            p.hasShadow = true
            p.ignoresMouseEvents = true
            p.level = .popUpMenu
            p.collectionBehavior = [.transient, .ignoresCycle, .fullScreenAuxiliary]
            return p
        }()
        panel = p
        // Under the pointer, as the system's hints; kept on the pointer's screen
        // and within the window under it (a screen can report itself wider than
        // it shows, as on GitHub's Macs, and a window is always where it's seen).
        let mouse = NSEvent.mouseLocation
        var origin = NSPoint(x: mouse.x - 4, y: mouse.y - 26 - size.height)
        let screen = (NSScreen.screens.first(where: { NSMouseInRect(mouse, $0.frame, false) }) ?? NSScreen.main)?.visibleFrame
        let window = NSApp.orderedWindows.first(where: { $0 !== p && $0.isVisible && NSMouseInRect(mouse, $0.frame, false) })?.frame
        var left = -CGFloat.infinity, right = CGFloat.infinity
        for f in [screen, window].compactMap({ $0 }) { left = max(left, f.minX); right = min(right, f.maxX) }
        if right.isFinite { origin.x = min(origin.x, right - size.width - 4) }
        if left.isFinite { origin.x = max(origin.x, left + 4) }
        if let screen, origin.y < screen.minY + 4 { origin.y = mouse.y + 18 }
        p.setFrame(NSRect(origin: origin, size: size), display: false)
        p.contentView = view
        view.frame = NSRect(origin: .zero, size: size)
        p.orderFrontRegardless()
    }

    func hide() {
        timer?.invalidate()
        timer = nil
        panel?.orderOut(nil)
        if let c = clicks { NSEvent.removeMonitor(c) }
        clicks = nil
    }
}

/// The hint's look: the system's, small text on a light or dark plate.
private struct HintLabel: View {
    let text: String
    var body: some View {
        Text(text).font(.system(size: 12)).foregroundStyle(Look.text).lineLimit(1).fixedSize()
            .padding(.horizontal, 8).padding(.vertical, 4)
            .background(Look.elevated, in: RoundedRectangle(cornerRadius: 6, style: .continuous))
            .overlay(RoundedRectangle(cornerRadius: 6, style: .continuous).strokeBorder(Look.lineStrong, lineWidth: 0.5))
            .padding(1)
    }
}

// MARK: - Closing on a click outside

extension View {
    /// A read-only card or sheet that a click outside closes (on the window it
    /// covers), as a menu does; not while one of its fields holds typed text.
    /// Not for an editor, whose changes that would lose.
    func uuobClosesOnOutsideClick(_ close: @escaping () -> Void) -> some View {
        modifier(OutsideClick(close: close))
    }
}

private struct OutsideClick: ViewModifier {
    let close: () -> Void
    @State private var monitor: Any?
    @State private var own: NSWindow?

    func body(content: Content) -> some View {
        content
            .onAppear {
                // This sheet's own window: the key one once it shows.
                DispatchQueue.main.async { own = NSApp.keyWindow }
                guard monitor == nil else { return }
                monitor = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { e in
                    // A click on the window right under this sheet; not one in a sheet over it.
                    guard let w = e.window, let own = MainActor.assumeIsolated({ self.own }), w.attachedSheet === own else { return e }
                    // Not while something is typed in one of its fields (a half-typed code stays).
                    if let typing = own.firstResponder as? NSTextView, typing.isFieldEditor, !typing.string.isEmpty { return e }
                    MainActor.assumeIsolated { close() }
                    return nil
                }
            }
            .onDisappear {
                if let m = monitor { NSEvent.removeMonitor(m) }
                monitor = nil
            }
    }
}
