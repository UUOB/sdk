package app.uuob.kit

import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextFieldColors
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.size
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.rotate
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** `.field`: grey and borderless until it has the focus, then a blue edge. */
@Composable
fun fieldColors(): TextFieldColors = OutlinedTextFieldDefaults.colors(
  unfocusedContainerColor = Tokens.surface2,
  focusedContainerColor = MaterialTheme.colorScheme.surface,
  disabledContainerColor = Tokens.surface2,
  unfocusedBorderColor = Color.Transparent,
  focusedBorderColor = MaterialTheme.colorScheme.primary,
  unfocusedPlaceholderColor = Tokens.text3,
  focusedPlaceholderColor = Tokens.text3,
)

/** A text field in UUOB's style. */
@Composable
fun Field(
  value: String,
  onValueChange: (String) -> Unit,
  modifier: Modifier = Modifier,
  placeholder: String = "",
  singleLine: Boolean = true,
  minLines: Int = 1,
  textStyle: TextStyle = MaterialTheme.typography.bodyLarge,
  keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
  keyboardActions: KeyboardActions = KeyboardActions.Default,
) {
  OutlinedTextField(
    value, onValueChange, modifier,
    placeholder = { Text(placeholder, style = textStyle) },
    singleLine = singleLine, minLines = minLines, textStyle = textStyle,
    keyboardOptions = keyboardOptions, keyboardActions = keyboardActions,
    shape = Tokens.field, colors = fieldColors(),
  )
}

/**
 * A scrolling wheel of numbers (`values`), the middle one chosen, with a label
 * under it: days, hours, minutes. Any app can use it for a duration.
 */
@androidx.compose.runtime.Composable
fun NumberWheel(values: List<Int>, value: Int, label: String, onChange: (Int) -> Unit, modifier: Modifier = Modifier) {
  val rowH = 40.dp
  val start = values.indexOf(value).coerceAtLeast(0)
  val state = androidx.compose.foundation.lazy.rememberLazyListState(start)
  val fling = androidx.compose.foundation.gestures.snapping.rememberSnapFlingBehavior(state)
  val centre by androidx.compose.runtime.remember { androidx.compose.runtime.derivedStateOf {
    val info = state.layoutInfo
    val mid = (info.viewportStartOffset + info.viewportEndOffset) / 2
    info.visibleItemsInfo.minByOrNull { kotlin.math.abs(it.offset + it.size / 2 - mid) }?.index?.minus(1) ?: start
  } }
  androidx.compose.runtime.LaunchedEffect(state.isScrollInProgress) {
    if (!state.isScrollInProgress) values.getOrNull(centre)?.let { if (it != value) onChange(it) }
  }
  androidx.compose.foundation.layout.Column(modifier, horizontalAlignment = androidx.compose.ui.Alignment.CenterHorizontally) {
    androidx.compose.foundation.layout.Box(androidx.compose.ui.Modifier.height(rowH * 3).fillMaxWidth()) {
      androidx.compose.foundation.layout.Box(
        androidx.compose.ui.Modifier.align(androidx.compose.ui.Alignment.Center).fillMaxWidth().height(rowH)
          .background(Tokens.surface2, Tokens.field),
      )
      androidx.compose.foundation.lazy.LazyColumn(androidx.compose.ui.Modifier.fillMaxWidth(), state = state, flingBehavior = fling,
        horizontalAlignment = androidx.compose.ui.Alignment.CenterHorizontally) {
        // A blank row above and below, so the first and last can sit in the middle.
        item { androidx.compose.foundation.layout.Spacer(androidx.compose.ui.Modifier.height(rowH)) }
        items(values.size) { i ->
          val on = i == centre
          androidx.compose.foundation.layout.Box(androidx.compose.ui.Modifier.height(rowH).fillMaxWidth(), contentAlignment = androidx.compose.ui.Alignment.Center) {
            Text("${values[i]}", fontSize = if (on) 22.sp else 18.sp, fontWeight = if (on) FontWeight.SemiBold else FontWeight.Normal,
              color = if (on) MaterialTheme.colorScheme.onSurface else Tokens.text3)
          }
        }
        item { androidx.compose.foundation.layout.Spacer(androidx.compose.ui.Modifier.height(rowH)) }
      }
    }
    Text(label, fontSize = 13.sp, color = Tokens.text2, modifier = androidx.compose.ui.Modifier.padding(top = 6.dp))
  }
}

/**
 * A `<select>`: the choice shown in a field (46, grey), a menu to change it.
 * `plain`: only the choice's text and an arrow, as in a row of the edit window
 * (`small`: 13 instead of 15). The text takes the colour around it.
 */
@Composable
fun Select(
  options: List<Pair<String, String>>,
  current: String,
  modifier: Modifier = Modifier,
  plain: Boolean = false,
  small: Boolean = false,
  onPick: (String) -> Unit,
) {
  var menu by androidx.compose.runtime.remember { androidx.compose.runtime.mutableStateOf(false) }
  androidx.compose.foundation.layout.Box(modifier) {
    androidx.compose.foundation.layout.Row(
      // Plain: only as wide as its text, so the row's name keeps its room.
      (if (plain) Modifier.clip(androidx.compose.foundation.shape.RoundedCornerShape(8.dp)).clickable { menu = true }.padding(vertical = 6.dp)
      else Modifier.fillMaxWidth().height(46.dp).clip(Tokens.field).background(Tokens.surface2).border(1.dp, Tokens.line, Tokens.field).clickable { menu = true }.padding(horizontal = 14.dp)),
      verticalAlignment = androidx.compose.ui.Alignment.CenterVertically,
      horizontalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(6.dp),
    ) {
      Text(options.firstOrNull { it.first == current }?.second ?: "", if (plain) Modifier else Modifier.weight(1f), fontSize = if (small) 13.sp else 15.sp, maxLines = 1, overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis)
      Icon24("chevron", Modifier.rotate(90f), size = 14.dp, tint = Tokens.text2)
    }
    androidx.compose.material3.DropdownMenu(expanded = menu, onDismissRequest = { menu = false }, shape = androidx.compose.foundation.shape.RoundedCornerShape(14.dp), containerColor = Tokens.surface2) {
      options.forEach { (v, l) ->
        androidx.compose.material3.DropdownMenuItem(text = { Text(l, fontSize = 15.sp, fontWeight = if (v == current) FontWeight.SemiBold else FontWeight.Normal) }, onClick = { menu = false; onPick(v) })
      }
    }
  }
}

/**
 * The colours to choose from (a list's, a calendar's): 28 round swatches, 10
 * apart, the chosen one ringed. `colors` are the names [Colors.of] knows.
 */
@OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
@Composable
fun ColorSwatches(
  selected: String,
  onPick: (String) -> Unit,
  modifier: Modifier = Modifier,
  colors: List<String> = listOf("blue", "red", "orange", "yellow", "green", "teal", "purple", "pink"),
  center: Boolean = false,
) {
  androidx.compose.foundation.layout.FlowRow(
    modifier,
    horizontalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(10.dp, if (center) androidx.compose.ui.Alignment.CenterHorizontally else androidx.compose.ui.Alignment.Start),
    verticalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(10.dp),
  ) {
    colors.forEach { c ->
      val on = c == selected
      val ring = Tokens.text2
      // 28 drawn; Compose takes a tap anywhere in 48 around it (its smallest touch target).
      androidx.compose.foundation.layout.Box(
        Modifier.size(28.dp)
          // The ring sits outside the 28, so the chosen colour keeps its size.
          .then(if (on) Modifier.drawBehind { drawCircle(ring, radius = size.minDimension / 2 + 4.dp.toPx(), style = androidx.compose.ui.graphics.drawscope.Stroke(2.dp.toPx())) } else Modifier)
          .clip(androidx.compose.foundation.shape.CircleShape).background(Colors.of(c))
          .clickable(onClickLabel = c, role = androidx.compose.ui.semantics.Role.RadioButton) { onPick(c) }
          .semantics { contentDescription = c; this.selected = on },
      )
    }
  }
}
