package app.uuob.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.uuob.client.friendlyDate
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset

/**
 * A date ("YYYY-MM-DD") in a field (46, grey), picked from a calendar.
 * `plain`: just the date, as in a row of the edit window. With `onClear` the
 * date may be none (`value` null, shown as `placeholder`), and the calendar
 * offers that instead of Cancel.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DateField(
  value: String?,
  modifier: Modifier = Modifier,
  plain: Boolean = false,
  placeholder: String = "No date",
  onClear: (() -> Unit)? = null,
  onChange: (String) -> Unit,
) {
  var picking by remember { mutableStateOf(false) }
  val text = value?.let { friendlyDate(it) } ?: placeholder
  val color = if (value == null) Tokens.text3 else MaterialTheme.colorScheme.onSurface
  if (plain) {
    Text(text, modifier.clip(RoundedCornerShape(8.dp)).clickable { picking = true }.padding(horizontal = 2.dp, vertical = 8.dp), fontSize = 15.sp, color = color, maxLines = 1)
  } else Box(
    modifier.fillMaxWidth().height(46.dp).clip(Tokens.field).background(Tokens.surface2).border(1.dp, Tokens.line, Tokens.field).clickable { picking = true }.padding(horizontal = 14.dp),
    contentAlignment = Alignment.CenterStart,
  ) { Text(text, fontSize = 15.sp, color = color, maxLines = 1) }
  if (picking) {
    val state = rememberDatePickerState(initialSelectedDateMillis = value?.let { runCatching { LocalDate.parse(it).atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli() }.getOrNull() })
    DatePickerDialog(
      onDismissRequest = { picking = false },
      confirmButton = { TextButton(onClick = { picking = false; state.selectedDateMillis?.let { onChange(Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate().toString()) } }) { Text("OK") } },
      dismissButton = { TextButton(onClick = { picking = false; onClear?.invoke() }) { Text(if (onClear != null) placeholder else "Cancel") } },
    ) { DatePicker(state) }
  }
}
