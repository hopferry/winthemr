# Bindings

Any text in a widget can contain live values in braces: `CPU {cpu.percent:0}%`.
Gauges, graphs, icons, pictures and a layer's `visible` field use the same syntax.

The parser and all formatting live in `crates/theme/src/binding` (`Template::parse`, `render`, `number`, `is_on`, `sources`, `refresh`). The engine and studio only implement `Lookup`: the live values and the current time. `crates/theme/tests/binding-cases.json` holds shared test cases for any other implementation.

## Syntax

`{source}`, `{source:format}`, `{source@argument:format}`, each with an optional `|fallback`.

| Write | Meaning |
| --- | --- |
| `{cpu.percent:0}` | A value, formatted |
| `{media.title\|Nothing playing}` | Plain text to show when the value is unknown or empty |
| `{!media.playing}` | Not: true becomes false. Unknown counts as false |
| `{time@+9:HH:mm}` | The time at a UTC offset: `+9`, `-3.5`, `+5.5`. Does not follow summer time |
| `{time@prop.zone:HH:mm}` | The same, with the offset from a widget setting |
| `{until@2027-01-01:d}` | A countdown. Also `2027-01-01T18:30`, `12-25` (the next one), or `prop.<name>` |
| `{{` and `}}` | Real braces |

An unknown value without a fallback shows nothing. A string that cannot be parsed is shown as typed.

## Formats

**Time** (`time`, `date`): `H HH` 24-hour, `h hh` 12-hour, `m mm`, `s ss`, `t tt` A/AM, `d dd` day, `ddd dddd` weekday, `M MM MMM MMMM` month, `yy yyyy`, `w ww` ISO week. Put words in single quotes: `{time:HH'h'mm}`. Default `HH:mm`.

**Duration**: `d`, `h hh`, `m mm`, `s ss`. The largest unit used includes everything above it, so `m:ss` shows `75:05`. Default `h:mm:ss`.

**Number**: `0`, `0.0`, `0.00` for decimals, `00` to pad with zeros. Default: at most one decimal.

**Bytes**: `size` gives `9.5 GB`, `rate` gives `1.5 KB/s` (1024 based, like Explorer). Number formats give raw bytes.

**Yes or no**: `yes text/no text`, as in `{media.playing:E769/E768}`. Default `true`/`false`.

**Text**: `upper`, `lower`, or `cut20` to shorten to 20 characters with an ellipsis.

## Sources worked out from the clock

The theme crate does these. `Lookup::get` is never asked for them.

| Source | Kind |
| --- | --- |
| `time`, `date` | Time. Both are the current moment |
| `greeting` | Text: Good morning, afternoon, evening, night |
| `minute.percent`, `hour.percent`, `day.percent`, `week.percent`, `month.percent`, `year.percent` | Number 0..100, how much has passed |
| `day.ofYear`, `year.daysLeft` | Number |
| `until`, `since` | Duration, always with `@` |
| `moon.percent` (lit part of the disc), `moon.phase` (0 new, 50 full, 100 new again), `moon.name`, `moon.icon` (emoji) | Number, number, text, text |
| `quote` | Text, a new short line each day |

## Live sources

The engine answers these through `Lookup::get`. Return `None` when a value is not available.

| Source | Kind | Notes |
| --- | --- | --- |
| `cpu.percent`, `cpu.ghz`, `cpu.temp` | Number | Temperature is often unavailable without admin rights |
| `ram.percent` | Number | |
| `ram.used`, `ram.free`, `ram.total` | Bytes | |
| `gpu.percent`, `gpu.temp` | Number | |
| `gpu.memory` | Bytes | In use |
| `disk.percent` | Number | Space used on the Windows drive |
| `disk.used`, `disk.free`, `disk.total` | Bytes | Other drives: `disk.d.free` and so on |
| `disk.read`, `disk.write` | Bytes | Per second, all drives |
| `net.down`, `net.up` | Bytes | Per second |
| `net.name`, `net.online` | Text, yes or no | |
| `battery.percent` | Number | |
| `battery.charging`, `battery.present` | Yes or no | |
| `battery.left` | Duration | |
| `media.title`, `media.artist`, `media.album`, `media.app` | Text | `None` when nothing is open |
| `media.present`, `media.playing` | Yes or no | |
| `media.position`, `media.length` | Duration | |
| `media.percent` | Number | |
| `media.art` | Text | Path of a local picture, for an image layer: `{media.art\|builtin:image/widget/sleeve}` |
| `weather.temp`, `weather.feels`, `weather.high`, `weather.low` | Number | In the user's unit |
| `weather.humidity`, `weather.rain` | Number | Percent |
| `weather.wind` | Number | In the user's unit |
| `weather.text`, `weather.city` | Text | |
| `weather.icon` | Text | A weather emoji such as ☀️, ⛅ or 🌧️, for a text layer |
| `weather.kind` | Text | `clear`, `night`, `partly`, `cloudy`, `fog`, `rain`, `snow` or `storm`, to choose a picture: `builtin:image/sky/{weather.kind\|partly}` |
| `weather.day1.high`, `.low`, `.rain`, `.icon`, `.kind`, `.text`, `.date` | As above | `day1` is tomorrow, up to `day5` |
| `volume` | Number | 0..100 |
| `muted` | Yes or no | |
| `audio.level` | Number | 0..100, loudness of what is playing |
| `uptime` | Duration | |
| `user`, `pc` | Text | |
| `state.<name>` | Anything | Values that rules set, in scenes and theme rules |
| `prop.<name>` | Anything | The widget's own `props`. Numbers, text and yes/no pass through as they are |

## Where bindings work

- `text`: the rendered string.
- `gauge.value`, `graph.value`: a number 0..100. A lone binding is used at full precision; yes/no counts as 100/0; an unknown value draws an empty gauge.
- `icon.glyph`: must render to a hex code such as `E768`.
- `image.asset`: only when it contains `{`. Must render to a file of the theme, a `builtin:` reference or a local path; in a theme from someone else the only local path that works is `{media.art}`.
- `visible`: the layer hides when the result is empty, `0` or `false`.
