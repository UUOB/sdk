package app.uuob.kit

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.AlignmentLine
import androidx.compose.ui.layout.FirstBaseline
import androidx.compose.ui.layout.layout
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// The sizes every page and sheet shares, the same in every app and on every
// platform (the Mac's and Linux's kits use the same numbers).

/** Narrower than this, a page is a phone's: smaller margins and title. */
val Narrow = 600.dp

/**
 * Above the title row, under the status bar (P19, again with P30): 24 on a phone, 32 on a tablet or another wide window.
 * By the window, not the page: a tablet's page beside its sidebar can be narrow and still gets 32.
 */
val pageTop: Dp get() = if (android.content.res.Resources.getSystem().configuration.screenWidthDp >= 600) 32.dp else 24.dp

/** True on a phone (a window narrower than [Narrow]): the drawer, the 24 title, the 16 sides. */
val phoneWindow: Boolean get() = android.content.res.Resources.getSystem().configuration.screenWidthDp < 600

/** A page's sides (P28): 24, or 16 on a phone. By the window, so a tablet page beside its sidebar keeps 24, under the sidebar's toggle. */
val pageSide: Dp get() = if (android.content.res.Resources.getSystem().configuration.screenWidthDp >= 600) 24.dp else 16.dp

/**
 * The room around a page's content: [pageSide] at the sides, [pageTop] above the title row,
 * 48 at the bottom. For a list's `contentPadding`. (`narrow` no longer changes it: the sides go by the window.)
 */
fun pagePadding(@Suppress("UNUSED_PARAMETER") narrow: Boolean, bottom: Dp = 48.dp) =
  PaddingValues(start = pageSide, end = pageSide, top = pageTop, bottom = bottom)

/** The page frame: [pagePadding] around a page that isn't a list. */
fun Modifier.pageFrame(narrow: Boolean, bottom: Dp = 48.dp) = padding(pagePadding(narrow, bottom))

/**
 * The small message at the bottom of the screen ("Copied", "Saved…"): a raised
 * pill with a hairline, 24 above the bottom, centred. `warn` writes it in the
 * warning colour. Place it with `Modifier.align(Alignment.BottomCenter)` and
 * the system bars' room (`safeDrawingPadding()`) where the screen reaches them.
 */
@Composable
fun Toast(text: String, modifier: Modifier = Modifier, warn: Boolean = false, onClick: (() -> Unit)? = null) {
  Surface(
    modifier.padding(start = 24.dp, end = 24.dp, bottom = 24.dp),
    shape = Pill.shape, color = MaterialTheme.colorScheme.surface, border = BorderStroke(1.dp, Tokens.lineStrong), shadowElevation = 8.dp,
  ) {
    Text(
      text, (if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier).padding(horizontal = 20.dp, vertical = 12.dp),
      fontSize = 16.sp, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center,
      color = if (warn) Colors.warn else MaterialTheme.colorScheme.onSurface,
    )
  }
}

/**
 * Lays a text out so its first line's capital letters start at the top: the line box's room above the
 * caps (half the leading and the font's ascent) is taken off. A sheet title then sits 16 from the sheet's
 * top edge, like its 20 from the side. `capHeight`: from the caps' top to the first baseline at this size.
 */
fun Modifier.capTop(capHeight: Dp): Modifier = layout { m, c ->
  val p = m.measure(c)
  val base = p[FirstBaseline]
  val shift = if (base == AlignmentLine.Unspecified) 0 else (base - capHeight.roundToPx()).coerceAtLeast(0)
  layout(p.width, p.height - shift) { p.place(0, -shift) }
}

/**
 * How far a 22 sheet title's first baseline sits below its capitals' top, as laid out (measured on a
 * phone: 15.6 nominal + 1 of line trim); half of it is the first line's middle, where header buttons centre.
 */
val SheetTitleCap = 16.6.dp

/** A sheet's title: 22, semibold, its caps 20 from the sheet's top (see [capTop]). */
@Composable
fun SheetTitle(text: String, modifier: Modifier = Modifier, center: Boolean = false) =
  Text(
    text, modifier.fillMaxWidth().capTop(SheetTitleCap), fontSize = 22.sp, lineHeight = 28.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-0.44).sp,
    textAlign = if (center) TextAlign.Center else TextAlign.Start,
  )
