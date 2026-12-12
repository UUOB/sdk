package app.uuob.kit

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * How the apps look, as the user chose in Settings (kept in UUOB, for this
 * device): "system" (light or dark as the phone is), "light", "dark" (a soft
 * dark grey) or "oled" (dark on true black). Compose state: AppTheme follows a
 * change at once.
 */
object Appearance {
  var choice by mutableStateOf("system")
    private set

  /** Applies a choice; anything else counts as "system". */
  fun apply(choice: String) {
    val c = if (choice in listOf("system", "light", "dark", "oled")) choice else "system"
    if (c != this.choice) this.choice = c
  }
}

/**
 * UUOB's design system (ui/tokens.css), the same in every app: calm greys,
 * white cards with a hairline, one blue accent, the calendar colours. It
 * follows the phone's light and dark mode unless the user chose otherwise.
 */
object Colors {
  /** Set by AppTheme: the light and dark palettes differ a little, as in tokens.css. State, so what reads it follows a change of look. */
  internal var dark by mutableStateOf(false)
  /** Set by AppTheme: dark on true black (OLED) instead of soft grey. */
  internal var oled by mutableStateOf(false)
  /** The look in use, for an app that shades its own colours (dark covers OLED). */
  val isDark: Boolean get() = dark
  val isOled: Boolean get() = oled
  private val light = mapOf(
    "blue" to Color(0xFF007AFF), "red" to Color(0xFFFF3B30), "orange" to Color(0xFFFF9500), "yellow" to Color(0xFFFFCC00),
    "green" to Color(0xFF34C759), "teal" to Color(0xFF30B0C7), "purple" to Color(0xFFAF52DE), "pink" to Color(0xFFFF2D55),
  )
  private val night = mapOf(
    "blue" to Color(0xFF0A84FF), "red" to Color(0xFFFF453A), "orange" to Color(0xFFFF9F0A), "yellow" to Color(0xFFFFD60A),
    "green" to Color(0xFF30D158), "teal" to Color(0xFF40C8E0), "purple" to Color(0xFFBF5AF2), "pink" to Color(0xFFFF375F),
  )
  /** A calendar colour by the name a record gives it ("blue" when unknown). */
  fun of(name: String?): Color = (if (dark) night else light).let { it[name] ?: it.getValue("blue") }
  val named: Map<String, Color> get() = if (dark) night else light
  /** Light colours too pale to read as large text (a list's title) get a deeper shade (3:1 on the window); dark keeps [of]. */
  private val deep = mapOf("orange" to Color(0xFFC93400), "yellow" to Color(0xFFAB8900), "green" to Color(0xFF248A3D), "teal" to Color(0xFF2A9BAF))
  /** A colour by name for large text (a title in the list's colour): readable on the window in every look. */
  fun text(name: String?): Color = if (dark) of(name) else deep[name] ?: of(name)
  /** Light shades for small text (13, a list's name) in a colour: 4.5:1 or more on the window (P21); dark keeps [of]. */
  private val small = mapOf(
    "blue" to Color(0xFF006BE0), "red" to Color(0xFFD23128), "orange" to Color(0xFFA35F00), "yellow" to Color(0xFF886D00),
    "green" to Color(0xFF1E7B34), "teal" to Color(0xFF217A8A), "purple" to Color(0xFF9D49C7), "pink" to Color(0xFFD62647),
  )
  /** A colour by name for small text: readable on the window and on cards in every look. */
  fun small(name: String?): Color = if (dark) of(name) else small[name] ?: small.getValue("blue")
  val ok get() = of("green")
  val warn get() = of("orange")
}

/** The tokens the screens use beyond Material's colour roles. */
object Tokens {
  val field = RoundedCornerShape(12.dp)
  val card = RoundedCornerShape(18.dp)
  /** `--line`: a card's hairline, Calendar's hour and column lines: 0.11 (P22). */
  val line: Color @Composable get() = if (Colors.dark) Color(0x1CFFFFFF) else Color(0x1C000000)
  /** `--line-strong`: a toast's edge. */
  val lineStrong: Color @Composable get() = if (Colors.dark) Color(0x24FFFFFF) else Color(0x24000000)
  /** `--surface-2`: fields, the segmented control, secondary buttons. */
  val surface2: Color @Composable get() = if (Colors.oled) Color(0xFF1A1A1D) else if (Colors.dark) Color(0xFF36363A) else Color(0xFFF0F0F3)
  /** `--accent-soft`. */
  val accentSoft: Color @Composable get() = MaterialTheme.colorScheme.primary.copy(alpha = if (Colors.dark) 0.16f else 0.12f)
  val text2: Color @Composable get() = MaterialTheme.colorScheme.onSurfaceVariant
  val text3: Color @Composable get() = MaterialTheme.colorScheme.outline
  /** The accent used as text (links, a blue label): darker in light, lighter in dark, so it reads at 4.5:1. Fills keep `primary`. */
  val accentText: Color @Composable get() = if (Colors.dark) Color(0xFF5AA5FF) else Color(0xFF0066D6)
  /** The chosen segment of a segmented control: white in light, lighter than the track in dark and OLED. */
  val raised: Color @Composable get() = if (Colors.oled) Color(0xFF2C2C2E) else if (Colors.dark) Color(0xFF5A5A5E) else Color.White
  /** Hairlines and strokes that are drawn, not read (graph edges): the old, fainter text3. */
  val stroke: Color @Composable get() = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.4f)
  val border: BorderStroke @Composable get() = BorderStroke(1.dp, line)
}

/** `.btn`: a pill, `.btn.lg` 48 tall. */
object Pill {
  val shape = RoundedCornerShape(999.dp)
  val padding = PaddingValues(horizontal = 22.dp, vertical = 0.dp)
  @Composable fun secondary() = ButtonDefaults.buttonColors(containerColor = Tokens.surface2, contentColor = MaterialTheme.colorScheme.onSurface)
  @Composable fun danger() = ButtonDefaults.buttonColors(containerColor = MaterialTheme.colorScheme.error.copy(alpha = 0.12f), contentColor = MaterialTheme.colorScheme.error)
}

/** The same theme with another accent (a list's colour, say): buttons, ticks and pluses follow it. */
@Composable
fun Accent(color: Color, content: @Composable () -> Unit) {
  val c = MaterialTheme.colorScheme
  MaterialTheme(colorScheme = c.copy(primary = color, primaryContainer = color.copy(alpha = if (Colors.dark) 0.16f else 0.12f)), typography = MaterialTheme.typography, content = content)
}

/** UUOB's light and dark palettes (tokens.css), whatever the phone's wallpaper. */
@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun AppTheme(@Suppress("UNUSED_PARAMETER") accent: Color, content: @Composable () -> Unit) {
  val system = isSystemInDarkTheme()
  val dark = when (Appearance.choice) { "light" -> false; "dark", "oled" -> true; else -> system }
  val oled = dark && Appearance.choice == "oled"
  Colors.dark = dark
  Colors.oled = oled
  // The status and navigation bar icons follow the chosen look, not only the phone's.
  val view = LocalView.current
  if (!view.isInEditMode) SideEffect {
    var c = view.context
    while (c is android.content.ContextWrapper && c !is android.app.Activity) c = c.baseContext
    (c as? android.app.Activity)?.window?.let {
      WindowCompat.getInsetsController(it, view).run { isAppearanceLightStatusBars = !dark; isAppearanceLightNavigationBars = !dark }
    }
  }
  val colors = if (oled) {
    // OLED: true black, with near-black cards.
    darkColorScheme(
      primary = Color(0xFF0A84FF), onPrimary = Color.White, primaryContainer = Color(0x290A84FF), onPrimaryContainer = Color(0xFFF5F5F7),
      secondaryContainer = Color(0x1AFFFFFF), onSecondaryContainer = Color(0xFFF5F5F7),
      background = Color(0xFF000000), onBackground = Color(0xFFF5F5F7),
      surface = Color(0xFF0C0C0E), onSurface = Color(0xFFF5F5F7), onSurfaceVariant = Color(0x9EF5F5F7),
      surfaceContainerLowest = Color(0xFF000000), surfaceContainerLow = Color(0xFF0C0C0E), surfaceContainer = Color(0xFF111113),
      surfaceContainerHigh = Color(0xFF111113), surfaceContainerHighest = Color(0xFF1A1A1D),
      outline = Color(0x80F5F5F7), outlineVariant = Color(0x1CFFFFFF),
      error = Color(0xFFFF453A), onError = Color.White,
    )
  } else if (dark) {
    // Dark: a soft grey, and text a little less bright, so it is gentler on the eyes.
    darkColorScheme(
      primary = Color(0xFF0A84FF), onPrimary = Color.White, primaryContainer = Color(0x290A84FF), onPrimaryContainer = Color(0xFFE8E8EB),
      secondaryContainer = Color(0x1AFFFFFF), onSecondaryContainer = Color(0xFFE8E8EB),
      background = Color(0xFF1C1C1E), onBackground = Color(0xFFE8E8EB),
      surface = Color(0xFF252528), onSurface = Color(0xFFE8E8EB), onSurfaceVariant = Color(0xBDE8E8EB),
      surfaceContainerLowest = Color(0xFF1C1C1E), surfaceContainerLow = Color(0xFF252528), surfaceContainer = Color(0xFF2B2B2E),
      surfaceContainerHigh = Color(0xFF2B2B2E), surfaceContainerHighest = Color(0xFF36363A),
      outline = Color(0x99E8E8EB), outlineVariant = Color(0x1CFFFFFF),
      error = Color(0xFFFF453A), onError = Color.White,
    )
  } else {
    lightColorScheme(
      primary = Color(0xFF007AFF), onPrimary = Color.White, primaryContainer = Color(0x1F007AFF), onPrimaryContainer = Color(0xFF1D1D1F),
      secondaryContainer = Color(0x14000000), onSecondaryContainer = Color(0xFF1D1D1F),
      background = Color(0xFFF5F5F7), onBackground = Color(0xFF1D1D1F),
      surface = Color(0xFFFFFFFF), onSurface = Color(0xFF1D1D1F), onSurfaceVariant = Color(0xB81D1D1F),
      surfaceContainerLowest = Color.White, surfaceContainerLow = Color.White, surfaceContainer = Color.White,
      surfaceContainerHigh = Color.White, surfaceContainerHighest = Color(0xFFF0F0F3),
      outline = Color(0xA11D1D1F), outlineVariant = Color(0x1C000000),
      error = Color(0xFFFF3B30), onError = Color.White,
    )
  }
  val base = Typography()
  val type = base.copy(
    displaySmall = TextStyle(fontSize = 34.sp, lineHeight = 39.sp, fontWeight = FontWeight.Bold, letterSpacing = (-0.85).sp),
    headlineLarge = TextStyle(fontSize = 34.sp, lineHeight = 39.sp, fontWeight = FontWeight.Bold, letterSpacing = (-0.85).sp),
    headlineSmall = TextStyle(fontSize = 22.sp, lineHeight = 28.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-0.44).sp),
    titleLarge = TextStyle(fontSize = 22.sp, lineHeight = 28.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-0.44).sp),
    bodyLarge = base.bodyLarge.copy(fontSize = 16.sp, letterSpacing = (-0.15).sp),
    bodyMedium = base.bodyMedium.copy(fontSize = 16.sp, letterSpacing = (-0.15).sp),
    bodySmall = base.bodySmall.copy(fontSize = 14.sp, letterSpacing = 0.sp),
    labelMedium = TextStyle(fontSize = 13.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.5.sp),
    labelLarge = base.labelLarge.copy(fontSize = 15.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 0.sp),
  )
  MaterialExpressiveTheme(colorScheme = colors, typography = type, motionScheme = MotionScheme.expressive()) {
    // Screens draw on the page, not in a Surface: text must still follow light and dark.
    CompositionLocalProvider(LocalContentColor provides colors.onBackground, content = content)
  }
}
