# Lernstudio mechanics sheet

Behaviour sheet for the rebuild, and where every number came from in the shipped
Anki 26.11 backend. **Observed** means read directly from the file; **derived**
means computed from those bytes plus the `fsrs-6.6.2` source that the binary
names in its own panic paths; **inferred** is stated as such.

## Evidence

- Target: `_rsbridge.pyd` from `anki-26.11-win-x64.msi`, 25,986,344 bytes,
  SHA-256 `42318599d2d19f9bc39013b473357ae35bbe2d44a41538e64895c5d372261d49`.
- `DeckConfig::default` — **0x180281690**. It builds the default deck options
  object and copies the constant block at **0x180cdb6b8** (20, 200, 2.5, 1.3,
  1.2, 0.0, 1.0, 36500, 1, 1, 4).
- `Preferences::default` — **0x1801a3560** (rollover and `collapseTime`, the
  learn-ahead limit).
- FSRS-6 default parameter array — **0x1815196e0** (21 × `f32`). FSRS object
  construction/clipping — **0x1807c1ee0** and **0x1807c1870**.
- The binary embeds the source path
  `…\fsrs-6.6.2\src\inference.rs` (0x1815193d0) and
  `…\fsrs-6.6.2\src\model.rs` (0x1815185fd), so the formula names below are the
  crate's own.
- Ghidra 12.2 pseudocode of **0x180281690** confirms the layout: the 8-byte
  learn-step vector `[1.0, 10.0]`, the single relearn step `10.0`, the immediate
  `0xc800000014` (20 and 200), `0x800000001` (leech action 1, threshold 8), and
  the 0.9/0.9 retention pair. Pseudocode of **0x1801a3560** shows the rollover
  default `4` and `collapseTime` default `0x4b0`.

## Deck option defaults — verified

| option | value | where |
|---|---:|---|
| new cards per day | 20 | immediate at 0x180281861, table 0x180cdb6b8 |
| reviews per day | 200 | same |
| learning steps | 1m, 10m | two `f32` at 0x180cc6540 |
| relearning steps | 10m | `f32` 10.0 written at 0x1802816fe |
| initial ease | 2.5 | 0x180cc66e0 |
| easy multiplier | 1.30 | 0x180cc66e4 |
| hard multiplier | 1.20 | 0x180cc66e8 |
| lapse multiplier (new interval) | 0.00 | 0x180cc66ec |
| interval multiplier | 1.00 | immediate 0x3f800000 at 0x18028188a |
| maximum review interval | 36,500 days | 0x180cc6720 |
| minimum lapse interval | 1 day | 0x180cc6724 |
| graduating interval (Good) | 1 day | 0x180cc6728 |
| graduating interval (Easy) | 4 days | 0x180cc672c |
| leech action | 1 = suspend | qword 0x800000001 at 0x1802818b7 |
| leech threshold | 8 lapses | same qword |
| answer-time cap | 60 s | 0x1802818c8 |
| desired retention | 0.90 | 0x180cc6780 |
| historical retention | 0.90 | 0x180cc6784 |
| easy days | 100 % on all 7 days | seven `f32` 1.0 built at 0x18028173c |

Anki's own UI defaults for bury-new, bury-reviews and bury-interday-learning
are ON; the constructor zeroes the bool block and the exact three byte offsets
were not mapped, so this rebuild keeps them ON (recorded as an open point, not
as a claimed binary read).

## Preferences — verified

| preference | value | where |
|---|---:|---|
| day start / rollover hour | 4 | `mov r14d, 4`, 0x1801a35ee / 0x1801a35f6 |
| learn ahead limit | 1200 s = 20 min | `mov r12d, 0x4b0`, 0x1801a3640 |

## FSRS-6 — verified parameters, derived formulas

Parameter block 0x1815196e0, little-endian `f32`:

| index | value | meaning |
|---|---:|---|
| w0 | 0.212 | initial stability, Again |
| w1 | 1.2931 | initial stability, Hard |
| w2 | 2.3065 | initial stability, Good |
| w3 | 8.2956 | initial stability, Easy |
| w4 | 6.4133 | initial difficulty offset |
| w5 | 0.8334 | initial difficulty curve |
| w6 | 3.0194 | difficulty change per rating step |
| w7 | 0.001 | difficulty mean reversion |
| w8 | 1.8722 | recall stability growth |
| w9 | 0.1666 | stability decay in recall |
| w10 | 0.796 | retrievability influence |
| w11 | 1.4835 | forgetting stability scale |
| w12 | 0.0614 | forgetting difficulty exponent |
| w13 | 0.2629 | forgetting stability exponent |
| w14 | 1.6483 | forgetting retrievability scale |
| w15 | 0.6014 | Hard penalty |
| w16 | 1.8729 | Easy bonus |
| w17 | 0.5425 | short-term scale |
| w18 | 0.0912 | short-term rating offset |
| w19 | 0.0658 | short-term exponent |
| w20 | **0.1542** | **FSRS-6 decay** (not a lower bound) |

FSRS-6 makes the decay learnable. With `d = w20`:

- `F = 0.9^(-1/d) - 1` (0.2345679 at the default `d`, i.e. 19/81)
- retrievability `R(t,S) = (1 + F·t/S)^(-d)`
- interval `I(S,r) = S/F · (r^(-1/d) - 1)`
- initial stability `S0(G) = w[G-1]`, clamped 0.01…36500
- initial difficulty `D0(G) = w4 - exp(w5·(G-1)) + 1`, clamped 1…10
- difficulty update (damped):
  `D' = w7·D0(4) + (1-w7)·(D - w6·(G-3)·(10-D)/9)`, clamped 1…10
- recall stability:
  `S' = S·(1 + exp(w8)·(11-D)·S^(-w9)·(exp(w10·(1-R))-1)·w15^[G=2]·w16^[G=4])`
- forgetting stability:
  `S' = w11·D^(-w12)·((S+1)^w13 - 1)·exp(w14·(1-R))`
- short-term (same-day step) stability:
  `S' = S·exp(w17·(G-3+w18))·S^(-w19)`, clamped 0.01…36500
- answers are 1 = Again, 2 = Hard, 3 = Good, 4 = Easy.

## Scheduling rules

- A new card gets `S0`/`D0` from its first answer. With learning steps, the
  step controls the due time (1m, then 10m); each later step answer updates the
  memory state with the short-term formula and the damped difficulty update.
- Learning steps: Again → first step; Hard → repeat current step; Good → next
  step, or graduate on the last step; Easy → graduate immediately.
- In FSRS mode graduation uses `I(S, desired_retention)`, not the fixed
  graduating/easy interval. Easy is not multiplied by `easy_bonus` a second
  time: w16 already did that inside `S'`.
- Review card: Again increments lapses, applies the forgetting stability and
  enters relearning (10m); Hard/Good/Easy apply the recall stability and
  `I(S,r)`. Hard and Easy never shorten the interval below `old + 1 day`.
  `hard_multiplier`/`easy_bonus` are **not** applied on top of FSRS.
- Relearning follows the relearning steps with the short-term formula, then
  graduates with `I(S,r)`.
- A card that reaches the leech threshold (8 lapses) gets the `leech` tag and
  is suspended when the option says suspend (default).
- Daily limits count distinct cards, not review events.
- Intervals are rounded to whole days, at least 1, capped at 36,500, then
  fuzzed. FSRS memory state is stored independently of the rounded interval.

## Interval fuzz

Anki's `rslib/src/scheduler/states/fuzz.rs` (path at 0x180cdbcc8) uses three
ranges: no fuzz below 2.5 days; ±15 % for 2.5–5 days; ±10 % for 5–20 days;
±5 % above 20 days. This rebuild applies the same ranges with an offset derived
deterministically from card id and interval, so the four button previews and
the recorded answer agree.

## Legacy SM-2 fallback

When FSRS is switched off, the rebuild keeps a simplified SM-2 schedule:
ease factor starts at 2500; Again −200, Hard −150, Easy +150 (floor 1300);
Good multiplies by ease/1000, Hard by 1.2, Easy by ease/1000 × easy bonus;
Again uses the "new interval" multiplier. This is a compatibility fallback, not
bit-exact Anki SM-2.

## Implementation choices (unchanged)

- Collection: escaped line format in `%APPDATA%\Lernstudio\collection.lernstudio`
  with a `.bak` copy; media in the sibling `media` folder.
- Search: `deck:`, `tag:`, `note:`, `is:due|new|learn|review|suspended|buried`,
  `flag:`, `rated:`, `added:`, `prop:due|ivl|reps|lapses|stability|difficulty|retrievability`,
  negation with `-`, `OR`, plain text.
- No AnkiWeb sync, add-ons, audio playback, LaTeX rendering or `.apkg`
  import/export. CSV and a native backup format are provided.
- UI: egui with light/dark theme, sidebar on wide windows and bottom navigation
  on narrow ones (prepared for a future iOS build).

## Open points

- The exact struct offsets of `bury_new`, `bury_reviews` and
  `bury_interday_learning` were not mapped; the rebuild keeps Anki's documented
  ON defaults.
- FSRS parameter optimisation (training) is not implemented; the verified
  default set is used.
- Fuzz is deterministic per card/interval rather than a fresh random draw.
