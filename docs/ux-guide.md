# The Windows 7 UX guide, for GlassLab

What Microsoft's *Windows User Experience Interaction Guidelines for Windows 7 and Windows Vista* (2010, 882 pages) asks of
the controls in `ui/aero.slint` and of a window made with them, in short. Numbers in brackets are its pages. Sizes are
logical px (96 dpi, Segoe UI 9 pt).

## Sizes [612-613]

| Control | Size | GlassLab |
|---|---|---|
| Command button | 75 x 23, wider for a long label | `TButton` |
| Checkbox, radio button | 17 tall | `TCheck`, `TRadio` |
| Slider | 24 tall; never resize the thumb [166] | `TSlider` |
| Progress bar | 15 tall, 160 to 355 wide [139] | `TProgress`; its width is the app's |
| Text box, drop-down list | 23 tall, as wide as the longest entry + 30 % | `TTextBox`, `TDropDown`; the width is the app's |
| Text box of several lines | 16 more for each line | not here yet |
| Combo box (a list one can type in) | 23 tall | not here yet |
| Command link | 41 tall, 58 with an explanation | `TCommandLink` |
| List box / tree view | whole items, at least 3 / 5 | not here yet |

- Anything clickable: at least 16 x 16 [610]; for touch 23 x 23, and 40 x 40 for the most used [434, 437].
- Leave 30 % more room for text that will be translated, up to 200 % for short text [611].

## Spacing [613]

| Between | px | `Aero.` |
|---|---|---|
| A dialog's edge and its content | 11 | `margin` |
| Related controls; buttons side by side | 7 | `related` |
| Unrelated controls; paragraphs | 11 | `unrelated` |
| A label and its control | 5 | `label-gap` |
| A checkbox's edge and what depends on it | 18 | `indent` |

Clickable things either touch or are 5 px apart. In a group box: 16 down from its top, 9 from its left, 11 above its bottom.

## Keyboard [399-413]

- Every control is a tab stop, in reading order, and shows a dotted focus rectangle once the keyboard is used.
- Space presses the focused control. Enter presses the focused button, else the window's default one; Esc cancels or closes.
  The controls pass on the keys they don't use, so the window's own `FocusScope` around them gets Enter and Esc.
- Focus the control used first when the window opens: `control.focus()`.
- Before disabling the focused control, move the focus.

## Buttons [58-63]

- One default button (`primary`) per window: the safest choice, never a destructive one that can't be undone.
- At most two button widths in a window. No short, narrow or tall buttons.
- Commit buttons go bottom right, in this order: OK or the action, No, Cancel, Apply [407, 612].
- The label is a verb that says what happens ("Burn CD", not "OK"), in sentence case, without a full stop.
- "..." at its end only when the command needs more input first; not for one that just opens a window (Options, About).
- "Options", not "Settings" or "Preferences".
- Buttons do things; use a checkbox or radio buttons to set a state.

## Checkboxes and radio buttons [47-53, 154-157]

- Stack them vertically. The label says what "checked" means, positively, with no full stop.
- Choosing one never runs a command or opens a window.
- Radio buttons: one is always chosen from the start, preferably the first, and the safest.
- What depends on an unchecked option is disabled (`enabled: false`) but shows its true state.

## Text boxes [187-193]

- A label to the left or above, ending in a colon. A `prompt` replaces it only where there's no room, as in a toolbar.
- The width shows how much is expected. Take every likely format rather than demand one.
- Numbers in a column, and money always: right-aligned. For a file or folder, a Browse button beside it.
- Say what is wrong when the box loses the focus, and leave what was typed (except a password).
- To show text that can be copied but not changed: `read-only`, not disabled.

## Drop-down lists [84-89]

- For a choice whose alternatives needn't be seen; else radio buttons.
- Sorted by sense, by the alphabet from 12 items on; "(None)" or "(All)" first, in parentheses. No blank items.
- Up to 30 items in sight. `current-index: -1` (blank) only when what it stands for is mixed.
- Choosing never runs a command or opens a window; changing the view beside it is fine.

## Command links [75-80]

- Answers to the main instruction: two or more, the likeliest first, and a Cancel button besides.
- One click does it and moves on. The label starts with a verb and has no "..." or full stop.
- One that doesn't apply is left out, not disabled. Don't mix icons of your own with the green arrow.
- They touch each other; 15 px below the text above them [78].

## Sliders [165-167]

- Label it to the left or above, ending in a colon; one word at each end of the range ("Low", "High").
- The value, if needed, goes centred under the slider with its unit. Don't label every tick.
- Show the effect at once. Disable the labels with the slider.

## Progress bars [134-141]

- For anything over five seconds [677]. Never go back or start over, and reach 100 % only when done.
- `indeterminate` only while the total can't be known; then without a percentage or time left.
- `paused` (yellow): the user paused it, or something slows it down. `error` (red): stopped until the user fixes something.
  Say what in text. A final failure is an error message, and the bar stays green.
- No text on the bar. Above it, what is happening: "Copying...". Below it, details that help the user.
- The button beside it says Cancel if everything goes back as it was, else Stop.

## Text and colour

- Main instruction: 12 pt #003399 (`Aero.instruction`). The rest: 9 pt black. Links #0066CC, #3399FF when hovered [304, 623].
- Colour only supports what text or shape already says. Red, yellow and green mean stopped, warning and going [631-632].

## Windows and glass

- Glass goes in small areas that touch the frame, preferably without text (`GlassText` when there is some). Not where a
  plain background reads better [485-487].
- Don't put controls in the frame [484].
- Fit 800 x 600, with 48 px left for the taskbar; test at 96, 120 and 144 dpi [609].
- Can be resized: give it Maximize. Can be minimized: give it a title icon [474-475].
- Place a new window slightly above the middle: 45 % of the free space above it, 55 % below [475].
- Remember a window's size, place and state [480].

## Animation [676-683]

- 100 to 300 ms, starting within 50 ms. Appear and disappear the same way.
- Follow Windows' "Turn off all unnecessary animations" (`glass_lab::animations()`; the web theme does it by itself).
- An intro over three seconds can be skipped with a click (`web/glass.js`'s can).

## Where GlassLab differs

- Hover fades take 150 ms in and 300 ms out, after Windows 7 itself; the guide asks for under 50 [677].
- Each radio button is a tab stop; the guide wants one per group, with the arrow keys inside it [407].
- `primary` keeps its blue border while another button has the focus; in Windows the border moves with the focus [402].
- Typing a letter in a drop-down list doesn't jump to an item [83]. A text box has no right-click menu.
- No access keys (Alt + an underlined letter) [407-411].
- The colours are fixed: no high contrast mode [631].
