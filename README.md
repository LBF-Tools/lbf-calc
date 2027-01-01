# LBF Calc

**A calculator you type into** — exact decimals, units, number bases and calendar dates. Part of [LBF Tools](https://github.com/LBF-Tools).

[فارسی](README.fa.md)

The result updates as you type; **Enter** adds it to the history tape and continues from the result.

| Type | Result |
|---|---|
| `0.1 + 0.2` | `0.3` (exact decimals, not binary floating point) |
| `15% of 80`, `5!`, `2^10`, `sqrt(2)`, `sin(30 deg)` | percent, factorial, powers, functions, angles |
| `100 + 10%`, `250 - 20%` | `110`, `200`: a percentage after + or − is a share of what stands before it |
| `5 km in mi`, `100 f to c`, `1.5 GB in MiB`, `10 km / 30 min in km/h` | ~100 units in 12 dimensions |
| `0xff`, `255 in hex`, `0b1010 \| 0b0101`, `1 << 10`, `6 xor 3` | programmer mode (HEX/DEC/OCT/BIN view) |
| `1403/10/01 + 45 days`, `2026-12-22 to jalali`, `days between 2026-01-01 and 2026-12-22` | calendar date maths (Solar Hijri, Gregorian, Hijri) |
| `۱۲٫۵ × ۲`, `۵ کیلومتر به متر` | Persian digits, separators and unit names |

Standard, scientific and programmer keypads; Persian or Latin digits; copy the result; double-click history to reuse.
The same engine (`lbf-calc-core`) powers the calculator in LBF Find's launcher.

## Install

Portable: download the zip from [Releases](https://github.com/LBF-Tools/lbf-calc/releases), extract it anywhere and run
`lbfcalc.exe`. The program is not signed yet, so Windows SmartScreen may warn on first start; `SHA256SUMS` on the release
page lets you check the download.

## Uninstall

1. Close the program and delete the folder you extracted it to.
2. To delete your settings and data too, delete `%APPDATA%\LBF\calc` and `%LOCALAPPDATA%\LBF\calc`, as far as they exist.

With a file named `portable` next to the program, its data is in the `data` folder there instead. Preferences shared by all LBF
tools are in `%APPDATA%\LBF\common.toml`.

[Code signing policy](https://github.com/LBF-Tools/.github/blob/main/CODE_SIGNING.md) · [Privacy](https://github.com/LBF-Tools/.github/blob/main/PRIVACY.md)

MIT License.
