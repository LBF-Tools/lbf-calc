# Changelog

## 0.1.1 — unreleased

- Settings survive a power cut; a damaged settings file is kept as `….toml.broken`; and when another program holds the file at
  the start, it is no longer replaced by the standard settings.
- The selected line of the history can be seen in the dark theme while you type.

## 0.1.0 — 2026-12-30

- Live expression input over `lbf-calc-core`: exact decimals (float fallback beyond 28 digits), functions, constants, percent/factorial, implicit multiplication.
- ~100 units in 12 dimensions with exact conversions; programmer mode (bases, bitwise, HEX/DEC/OCT/BIN view); Solar Hijri/Gregorian/Hijri date maths.
- Standard/scientific/programmer keypads, history tape, Persian digits and unit names, English and Persian UI.
- Not yet: variables, graphing, currency rates.
- Checked before the first release (2026-12-28), fixed: keypad keys did not update the result; the Clear key typed a
  hexadecimal C in programmer mode; brackets and shift keys were labelled the wrong way round in Persian, minus signs
  stood behind the number; the HEX/DEC/OCT/BIN view was inexact above 2^53. An operator typed after Enter goes on from the
  result, with all its digits. Messages are readable and in both languages.
- Engine: `100 + 10%` is 110; impossible dates are reported instead of being subtracted; halves round away from zero; open
  brackets close at the end; results that are too large or undefined say so; deep nesting no longer crashes.
