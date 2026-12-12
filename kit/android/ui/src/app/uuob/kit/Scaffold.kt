package app.uuob.kit

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.layout.layout
import androidx.compose.foundation.indication
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

// The frames every app is built in, taken from Calendar's (docs/design.md):
// the sidebar (a drawer on phones), the toolbar, the detail card and the
// editor, the empty state, list rows and the quiet tints.

/**
 * True inside a SidebarScaffold that shows its sidebar as a drawer (a phone):
 * the page then has a menu button to open it. Measured on the whole screen,
 * not the page, so a tablet with its sidebar showing has none.
 */
val LocalDrawerMode = androidx.compose.runtime.compositionLocalOf { false }

/** Closes the phone's drawer (nothing on a tablet): for a row of the sidebar that opens a sheet. */
val LocalCloseDrawer = androidx.compose.runtime.compositionLocalOf<() -> Unit> { {} }

/** Whether the phone's drawer is open, for the menu button that opens it. */
class DrawerState {
  var open by mutableStateOf(false)
}

/**
 * The button at the left of a page's title row: the sidebar's (the drawer's menu on a phone, Show sidebar on a
 * tablet whose sidebar is closed) or Back. [Toolbar] draws it, its glyph on the page's edge, the title after it.
 */
class LeadButton(val icon: String, val description: String, val onClick: () -> Unit)

/** The sidebar's button for this page's title row, from [SidebarScaffold]; null when the sidebar is open beside the page. */
val LocalSidebarToggle = androidx.compose.runtime.compositionLocalOf<LeadButton?> { null }

/**
 * The sidebar and the rest of the screen (P25, P30). No bar of its own: the sidebar's button sits at the left of
 * the page's title row ([LocalSidebarToggle], drawn by [Toolbar]), the page's actions at its right.
 * On a phone (narrower than 600) the sidebar is a drawer, hidden until its button or a swipe from the left edge
 * opens it. On a tablet it is open (240) or closed, nothing in between, remembered on this device; open, its
 * toggle is at its top, level with the page's title row and where the title row has it when closed.
 * `footer` (Settings) ends the sidebar. `rail` is no longer shown (there is no rail) and is kept only so older
 * callers still compile.
 */
@Composable
fun SidebarScaffold(
  drawer: DrawerState,
  sidebar: @Composable ColumnScope.() -> Unit,
  rail: @Composable ColumnScope.() -> Unit = {},
  footer: @Composable RowScope.() -> Unit = {},
  content: @Composable () -> Unit,
) = SidebarScaffold(drawer.open, { drawer.open = it }, sidebar = sidebar, rail = rail, footer = footer, content = content)

/** The same, with the app keeping whether the drawer is open (`drawerOpen`, `onDrawer`). */
@Composable
fun SidebarScaffold(
  drawerOpen: Boolean,
  onDrawer: (Boolean) -> Unit,
  sidebar: @Composable ColumnScope.() -> Unit,
  @Suppress("UNUSED_PARAMETER") rail: @Composable ColumnScope.() -> Unit = {},
  footer: @Composable RowScope.() -> Unit = {},
  content: @Composable () -> Unit,
) {
  val prefs = LocalContext.current.getSharedPreferences("uuob.kit", 0)
  var closed by remember { mutableStateOf(prefs.getBoolean("sidebar.folded", false)) }
  BoxWithConstraints(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
    val phone = maxWidth < 600.dp
    if (phone) {
      Box(Modifier.fillMaxSize().pointerInput(Unit) {
        // A swipe from the left edge opens the drawer.
        var fromEdge = false
        detectHorizontalDragGestures(onDragStart = { fromEdge = it.x < 24.dp.toPx() }) { _, dx -> if (fromEdge && dx > 12) onDrawer(true) }
      }) {
        val menu = remember { LeadButton("menu", "Menu") { onDrawer(true) } }
        androidx.compose.runtime.CompositionLocalProvider(LocalDrawerMode provides true, LocalSidebarToggle provides menu) { content() }
      }
      BackHandler(drawerOpen) { onDrawer(false) }
      AnimatedVisibility(drawerOpen, enter = fadeIn(), exit = fadeOut()) {
        Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.35f)).clickable(remember { MutableInteractionSource() }, null) { onDrawer(false) })
      }
      AnimatedVisibility(drawerOpen, enter = slideInHorizontally { -it }, exit = slideOutHorizontally { -it }) {
        // The drawer as before: its first row a little under the status bar.
        Column(Modifier.width(300.dp).fillMaxHeight().shadow(16.dp).background(MaterialTheme.colorScheme.surface).safeDrawingPadding().padding(start = 12.dp, end = 12.dp, top = 20.dp, bottom = 16.dp)) {
          androidx.compose.runtime.CompositionLocalProvider(LocalCloseDrawer provides { onDrawer(false) }) {
            sidebar()
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, content = footer)
          }
        }
      }
    } else {
      val flip = { closed = !closed; prefs.edit().putBoolean("sidebar.folded", closed).apply() }
      Row(Modifier.fillMaxSize()) {
        AnimatedVisibility(!closed, enter = expandHorizontally(expandFrom = Alignment.Start), exit = shrinkHorizontally(shrinkTowards = Alignment.Start)) {
          Row {
            Column(Modifier.width(240.dp).fillMaxHeight().background(MaterialTheme.colorScheme.surface).safeDrawingPadding().padding(start = 12.dp, end = 12.dp, top = pageTop, bottom = 16.dp)) {
              // On the title row's line (pageTop down, 40 tall), its glyph 24 in: where the title row has it when the sidebar is closed.
              Box(Modifier.height(TitleRowHeight).padding(start = 12.dp), contentAlignment = Alignment.CenterStart) {
                IconBtn("sidebar", flip, description = "Hide sidebar", edge = Edge.Start)
              }
              // The first row level with what comes under the title row (16 under it; a row has 1 above its 48).
              Spacer(Modifier.height(15.dp))
              Column(Modifier.weight(1f).fillMaxWidth(), content = sidebar)
              Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, content = footer)
            }
            Box(Modifier.width(1.dp).fillMaxHeight().background(Tokens.line))
          }
        }
        val show = remember { LeadButton("sidebar", "Show sidebar") { flip() } }
        Box(Modifier.weight(1f).fillMaxHeight()) {
          androidx.compose.runtime.CompositionLocalProvider(LocalSidebarToggle provides if (closed) show else null) { content() }
        }
      }
    }
  }
}

/** A title row's height (P28): a 40 control's; the title (26/30) fits inside it. */
val TitleRowHeight = 40.dp

/**
 * A row of the sidebar (P28): `leading` (an icon, a dot, a check; 24 wide, glyphs 22), the name (16), `trailing`;
 * the chosen one raised. 48 tall, 1 above and below, so rows sit 50 apart with 2 between their tiles.
 */
@Composable
fun SidebarRow(
  title: String,
  selected: Boolean = false,
  onClick: () -> Unit,
  leading: @Composable () -> Unit = {},
  trailing: @Composable RowScope.() -> Unit = {},
) {
  val source = remember { MutableInteractionSource() }
  Row(
    Modifier.fillMaxWidth().padding(vertical = 1.dp).heightIn(min = 48.dp).focusRing(source, RoundedCornerShape(10.dp)).clip(RoundedCornerShape(10.dp))
      .background(if (selected) MaterialTheme.colorScheme.onSurface.copy(alpha = 0.08f) else Color.Transparent)
      .clickable(source, androidx.compose.foundation.LocalIndication.current, onClick = onClick).padding(horizontal = 12.dp),
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(10.dp),
  ) {
    Box(Modifier.width(24.dp), contentAlignment = Alignment.Center) { leading() }
    Text(title, Modifier.weight(1f), fontSize = 16.sp, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis)
    ProvideText(Tokens.text2) { trailing() }
  }
}

/**
 * "Add" at the end of a sidebar list (P16): a + in the icon column and a label ("New list", "Add calendar…"), 48 tall like [SidebarRow].
 * With `menu` it opens a menu of its items under it instead (its `close` closes the menu).
 */
@Composable
fun SidebarAdd(label: String, onClick: () -> Unit = {}, menu: (@Composable ColumnScope.(close: () -> Unit) -> Unit)? = null) {
  var open by remember { mutableStateOf(false) }
  val source = remember { MutableInteractionSource() }
  Box {
    Row(
      Modifier.fillMaxWidth().padding(vertical = 1.dp).heightIn(min = 48.dp).focusRing(source, RoundedCornerShape(10.dp)).clip(RoundedCornerShape(10.dp))
        .background(if (open) MaterialTheme.colorScheme.onSurface.copy(alpha = 0.08f) else Color.Transparent)
        .clickable(source, androidx.compose.foundation.LocalIndication.current) { if (menu != null) open = true else onClick() }.padding(horizontal = 12.dp),
      verticalAlignment = Alignment.CenterVertically,
      horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
      Box(Modifier.width(24.dp), contentAlignment = Alignment.Center) { Icon24("plus", size = 20.dp, stroke = 2f, tint = Tokens.text2) }
      Text(label, Modifier.weight(1f), fontSize = 16.sp, fontWeight = FontWeight.Medium, color = Tokens.text2, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
    if (menu != null) androidx.compose.material3.DropdownMenu(open, { open = false }, shape = RoundedCornerShape(14.dp), containerColor = Tokens.surface2, modifier = Modifier.width(220.dp).padding(horizontal = 6.dp)) {
      menu { open = false }
    }
  }
}

/** Settings, a row at the sidebar's foot (`footer`): closes the phone's drawer first. */
@Composable
fun SettingsFoot(open: () -> Unit) {
  val close = LocalCloseDrawer.current
  SidebarRow("Settings", onClick = { close(); open() }, leading = { Icon24("settings", size = 22.dp, tint = Tokens.text2) })
}

/** An icon of the old rail: 40 square, a soft tile when chosen. The kit no longer shows a rail (P25); kept for older callers. */
@Composable
fun RailButton(description: String, selected: Boolean = false, onClick: () -> Unit, mark: @Composable () -> Unit) {
  Box(
    Modifier.padding(vertical = 2.dp).size(40.dp).clip(RoundedCornerShape(12.dp))
      .background(if (selected) MaterialTheme.colorScheme.onSurface.copy(alpha = 0.08f) else Color.Transparent)
      .clickable(onClickLabel = description, onClick = onClick)
      // Read out by TalkBack: the icon alone says nothing.
      .semantics { contentDescription = description; role = Role.Button; this.selected = selected },
    contentAlignment = Alignment.Center,
  ) { ProvideText(if (selected) MaterialTheme.colorScheme.onSurface else Tokens.text2) { mark() } }
}

/** A rail button with an icon. */
@Composable
fun RailIcon(icon: String, description: String, selected: Boolean = false, onClick: () -> Unit) =
  RailButton(description, selected, onClick) { Icon24(icon, size = 20.dp, tint = if (selected) MaterialTheme.colorScheme.onSurface else Tokens.text2) }

/** The round blue + (New event, New task, Add photos). */
@Composable
fun PlusButton(onClick: () -> Unit, description: String = "New") {
  Box(
    Modifier.size(40.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primary).clickable(onClickLabel = description, onClick = onClick)
      .semantics { contentDescription = description; role = Role.Button },
    contentAlignment = Alignment.Center,
  ) {
    Icon24("plus", size = 22.dp, stroke = 2.2f, tint = Color.White)
  }
}

/**
 * The title row (P30, sizes P28), [pageTop] under the status bar: `lead` at the left (Back; without it the
 * sidebar's button, [LocalSidebarToggle], or the old `menu`), the title (30, bold; 26 on a phone), then
 * `controls` (the page's actions, a list's edit and share) and the round + (`add`) at the right. 40 tall; the
 * title gives way first. 16 below it (12 compact).
 */
@Composable
fun Toolbar(
  title: androidx.compose.ui.text.AnnotatedString,
  compact: Boolean = false,
  menu: (() -> Unit)? = null,
  add: (() -> Unit)? = null,
  /** What the + adds, for TalkBack ("New task", "Add photos"). */
  addDescription: String = "New",
  lead: LeadButton? = null,
  controls: @Composable RowScope.() -> Unit = {},
) {
  val first = lead ?: menu?.let { LeadButton("menu", "Menu", it) } ?: LocalSidebarToggle.current
  // At least a round button high, so the title sits at the same height with or without one.
  // 12 between the parts, so two round buttons side by side each keep a full 48 to tap.
  Row(Modifier.fillMaxWidth().padding(bottom = if (compact) 12.dp else 16.dp).heightIn(min = TitleRowHeight), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
    if (first != null) IconBtn(first.icon, first.onClick, description = first.description, edge = Edge.Start)
    // With the button's glyph moved onto the edge, the title follows it: as far from the glyph as 8 from a plain box.
    Text(title, Modifier.weight(1f).offset(x = if (first != null) leadShift(first.icon) else 0.dp), fontSize = titleSize, fontWeight = FontWeight.Bold, letterSpacing = titleSpacing, maxLines = 1, overflow = TextOverflow.Ellipsis)
    controls()
    if (add != null) PlusButton(add, addDescription)
  }
}

/** How far a title moves left after a [LeadButton] whose glyph is on the page's edge (as 8 from a plain box). */
fun leadShift(icon: String): Dp = inkShift(icon, 22.dp, 40.dp, Edge.Start) - 4.dp

/** A page title's size (P28): 30, or 26 on a phone (by the window, as [pageSide]). */
val titleSize: androidx.compose.ui.unit.TextUnit get() = if (phoneWindow) 26.sp else 30.sp
/** A page title's tracking: -2.5% of its size. */
val titleSpacing: androidx.compose.ui.unit.TextUnit get() = if (phoneWindow) (-0.65).sp else (-0.75).sp

/** The detail card (Calendar's event card): the title with its `actions` and ✕, then the app's rows. */
@Composable
fun DetailSheet(title: String, onClose: () -> Unit, actions: @Composable RowScope.() -> Unit = {}, content: @Composable ColumnScope.() -> Unit) {
  WebSheet(onClose) {
    // 12 between the round buttons, so each keeps a full 48 to tap.
    Row(verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
      SheetTitle(title, Modifier.weight(1f))
      // On the title's first line (its caps' middle), the ✕'s glyph on the sheet's 22 edge.
      Row(Modifier.offset(y = SheetTitleCap / 2 - 20.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        actions()
        IconBtn("close", onClose, size = 19.dp, description = "Close", edge = Edge.End)
      }
    }
    content()
  }
}

/**
 * The editor (Calendar's event editor): the title big and editable with ✕,
 * a line under it (`under`), the app's icon rows, then Delete on the left and
 * Save on the right.
 */
@Composable
fun EditSheet(
  title: String,
  onTitle: (String) -> Unit,
  placeholder: String = "Title",
  isNew: Boolean = false,
  canSave: Boolean = true,
  onCancel: () -> Unit,
  onSave: () -> Unit,
  onDelete: (() -> Unit)? = null,
  /** Something was changed: a tap outside or Back asks before it goes. */
  dirty: Boolean = false,
  under: (@Composable RowScope.() -> Unit)? = null,
  /** In the icon column of the `under` line. */
  underLead: (@Composable () -> Unit)? = null,
  content: @Composable ColumnScope.() -> Unit,
) {
  var asking by remember { mutableStateOf(false) }
  // A tap outside, or Back: gone at once unless that would lose changes.
  WebSheet({ if (dirty) asking = true else onCancel() }) {
    if (asking) {
      SheetTitle("Discard changes?")
      Text("What you changed here isn’t saved.", fontSize = 15.sp, color = Tokens.text2, modifier = Modifier.padding(top = 6.dp))
      ConfirmActions {
        Btn("Discard", onCancel, Modifier.fillMaxWidth(), kind = BtnKind.Danger, lg = true)
        Btn("Keep editing", { asking = false }, Modifier.fillMaxWidth(), lg = true)
      }
      return@WebSheet
    }
    // The title as the card shows it (caps 20 from the top, wrapping, not cut), ✕ on its first line.
    Row(verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
      // Wraps like the card's title but stays one line of text: the keyboard shows Done, a typed Enter is dropped.
      WebField(title, { onTitle(it.replace("\n", "")) }, Modifier.weight(1f).capTop(SheetTitleCap), placeholder = placeholder, singleLine = false, minHeight = 0.dp, border = false,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done), textStyle = TextStyle(fontSize = 22.sp, lineHeight = 28.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-0.44).sp))
      IconBtn("close", onCancel, Modifier.offset(y = SheetTitleCap / 2 - 20.dp), size = 19.dp, description = "Cancel", edge = Edge.End)
    }
    // The line under it on the rows' columns: `underLead` (a dot, an icon) in the icon column, `under` where the rows' text starts.
    if (under != null || underLead != null) Row(Modifier.fillMaxWidth().padding(top = 12.dp, bottom = 6.dp).heightIn(min = 36.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
      // No lead: `under` starts on the title's line (a caption), not in the rows' text column.
      if (underLead != null) Box(Modifier.width(20.dp), contentAlignment = Alignment.Center) { underLead() }
      under?.invoke(this)
    }
    content()
    FormActions(lead = { if (onDelete != null && !isNew) Btn("Delete", onDelete, kind = BtnKind.Danger) }) {
      Btn("Cancel", onCancel)
      Btn(if (isNew) "Add" else "Save", onSave, kind = BtnKind.Primary, enabled = canSave)
    }
  }
}

/**
 * A confirm or ask sheet's buttons (P7a): full width and 50 tall ([Btn] `lg`, `Modifier.fillMaxWidth()`), stacked,
 * the main one first and Cancel, an ordinary button, last; 18 above.
 */
@Composable
fun ConfirmActions(content: @Composable ColumnScope.() -> Unit) =
  Column(Modifier.fillMaxWidth().padding(top = 16.dp), verticalArrangement = Arrangement.spacedBy(10.dp), content = content)

/** An edit or form sheet's buttons (P7b): 40 tall on the right, Cancel then the main one; `lead` (Delete) alone on the left; 18 above. */
@Composable
fun FormActions(lead: @Composable () -> Unit = {}, content: @Composable RowScope.() -> Unit) =
  Row(Modifier.fillMaxWidth().padding(top = 16.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
    lead()
    Spacer(Modifier.weight(1f))
    content()
  }

/** An empty list or library: an icon in a soft tile, a line, maybe one button. */
@Composable
fun EmptyState(icon: String, headline: String, modifier: Modifier = Modifier, color: Color = Tokens.text3, action: Pair<String, () -> Unit>? = null) {
  Column(modifier.fillMaxWidth().padding(vertical = 56.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(10.dp)) {
    Box(Modifier.size(60.dp).clip(RoundedCornerShape(18.dp)).background(Tokens.surface2), contentAlignment = Alignment.Center) { Icon24(icon, size = 28.dp, tint = color) }
    Text(headline, fontSize = 17.sp, fontWeight = FontWeight.SemiBold, color = Tokens.text2)
    if (action != null) Btn(action.first, action.second, Modifier.padding(top = 8.dp), kind = BtnKind.Primary)
  }
}

/**
 * P29's gaps in a task row: 4 under the title, 3 between grey lines. (Column sizes itself with `spacing`
 * between every pair, so with two grey lines it ends 1 lower than the lines do: room under the last one.)
 */
private val TaskLines = object : Arrangement.Vertical {
  override val spacing = 4.dp
  override fun androidx.compose.ui.unit.Density.arrange(totalSize: Int, sizes: IntArray, outPositions: IntArray) {
    var y = 0
    sizes.forEachIndexed { i, h -> outPositions[i] = y; y += h + (if (i == 0) 4.dp else 3.dp).roundToPx() }
  }
}

/**
 * A row of a list (Tasks' tasks, P29): `leading` (a tick, a dot), the title (16, on a 22 line)
 * with an optional grey line (14, on 19; 4 under the title, 3 between grey lines) and whatever goes `under` it, `trailing`,
 * on the page edge (no side room, P5) and 13 above and below (a one-line row, its title on a 22 line, is then 48 tall with its hairline). The hairline under it starts
 * where the title does (36 with a tick), unless it is the `last`. `leading` is centred on the text
 * block when it is a one-line title and at most one grey line, else on the title's first line (P23). With `onClick` the whole row is
 * tapped (the leading tick keeps its own tap, 48×48 around the circle).
 */
@Composable
fun ItemRow(
  title: String,
  modifier: Modifier = Modifier,
  detail: String = "",
  done: Boolean = false,
  last: Boolean = false,
  onClick: (() -> Unit)? = null,
  leading: (@Composable () -> Unit)? = null,
  under: @Composable ColumnScope.() -> Unit = {},
  trailing: @Composable RowScope.() -> Unit = {},
) {
  val source = remember { MutableInteractionSource() }
  // Set while measuring the text, read when placing `leading` (P23): the text block's height, the middle of the
  // title's first line (px from the block's top), the title's line count and its height. State, so a row the list
  // reuses for another task places its tick again (a plain array kept the last task's place).
  val geo = remember { List(4) { androidx.compose.runtime.mutableIntStateOf(0) } }
  Box(modifier.fillMaxWidth().then(if (onClick != null) Modifier.focusRing(source, RoundedCornerShape(10.dp)).clickable(source, null, onClick = onClick) else Modifier)) {
    // The pressed shade covers the row, hairline included, and nothing past it. Only the shade is clipped:
    // a clipped row would also clip the touch area of the check that reaches past its edge.
    if (onClick != null) Box(Modifier.matchParentSize().clip(RoundedCornerShape(10.dp)).indication(source, androidx.compose.foundation.LocalIndication.current))
    Row(Modifier.fillMaxWidth()) {
      // Centred on the text block when it is a one-line title and at most one grey line, else on the title's
      // first line (P23, as P1's tile). P23 says "at most 44 tall"; here a title and a date are 45 (22 + 4 + 19) and a
      // wrapped title 44, so the rule is kept by what the block holds, not by its height.
      if (leading != null) Box(Modifier.padding(end = 14.dp).layout { m, c ->
        val p = m.measure(c.copy(minHeight = 0))
        layout(p.width, p.height) {
          // Under a one-line title, at most one more line: up to 1.5 title lines (a large font scale makes the 13 sp
          // line a little taller than the 16 sp title; two lines are twice its height).
          val (block, first, lines, titleH) = geo.map { it.intValue }
          val centred = lines <= 1 && (block - titleH) * 2 <= titleH * 3
          val mid = if (centred) block / 2 else first
          p.place(0, 13.dp.roundToPx() + mid - p.height / 2)
        }
      }) { leading() }
      Column(Modifier.weight(1f)) {
        Row(
          Modifier.fillMaxWidth().padding(top = 13.dp, bottom = 13.dp),
          verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
          Column(
            Modifier.weight(1f).layout { m, c -> val p = m.measure(c); geo[0].intValue = p.height; layout(p.width, p.height) { p.place(0, 0) } },
            // P29: 4 between the title and the first grey line, 3 between grey lines; the grey lines (the detail and
            // whatever `under` writes) are 14 on a 19 line, the title 16 on a 22 line.
            verticalArrangement = TaskLines,
          ) {
           androidx.compose.material3.ProvideTextStyle(androidx.compose.material3.LocalTextStyle.current.copy(fontSize = 14.sp, lineHeight = 19.sp)) {
            Text(
              title, fontSize = 16.sp, lineHeight = 22.sp, color = if (done) Tokens.text3 else MaterialTheme.colorScheme.onSurface, textDecoration = if (done) TextDecoration.LineThrough else null,
              onTextLayout = { geo[1].intValue = ((it.getLineTop(0) + it.getLineBottom(0)) / 2).toInt(); geo[2].intValue = it.lineCount; geo[3].intValue = it.size.height },
            )
            if (detail.isNotEmpty()) Text(detail, fontSize = 14.sp, color = Tokens.text2, maxLines = 1, overflow = TextOverflow.Ellipsis)
            under()
           }
          }
          trailing()
        }
        if (!last) Box(Modifier.fillMaxWidth().height(1.dp).background(Tokens.line))
      }
    }
  }
}

/** What kind of item something is, for a quiet shade of its colour. */
data class TintKind(
  val repeating: Boolean = false,
  val joinable: Boolean = false,
  val allDay: Boolean = false,
  val past: Boolean = false,
  val declined: Boolean = false,
  val tentative: Boolean = false,
) {
  companion object {
    /** From the core's fields: repeats, join, past, answer, solid / row (all-day). */
    fun of(e: JSONObject) = TintKind(
      repeating = e.optBoolean("repeats"), joinable = e.optBoolean("join"), allDay = e.optBoolean("solid") || e.optBoolean("row"),
      past = e.optBoolean("past"), declined = e.optString("answer") == "no", tentative = e.optString("answer") == "maybe",
    )
  }
}

/** How much of the colour fills the item, how strong its edge is, how faded it is. */
data class Tint(val fill: Float, val edge: Float, val fade: Float)

/** A meeting to join a little deeper, a repeating one lighter with a softer edge, all-day a touch lighter, past and declined faded. */
fun tint(k: TintKind): Tint {
  var fill = if (k.allDay) 0.22f else 0.24f
  if (k.joinable) fill += 0.08f else if (k.repeating) fill -= 0.09f
  return Tint(fill, if (k.repeating) 0.55f else 1f, if (k.declined) 0.45f else if (k.past) 0.6f else 1f)
}
