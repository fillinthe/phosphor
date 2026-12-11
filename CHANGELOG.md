# Changelog

What changed in each Phosphor release, newest first. Downloads are on the
[releases page](https://github.com/gworkshopapps/phosphor/releases); Phosphor also finds and installs updates itself
(Help › Check for Updates…).

## 0.5.59 (2026-12-11)
- Mac: fixes stalls and freezes while another app publishes Syphon (OBS, for one). Each time a Syphon app came, went
  or changed, the whole interface and the show could stand still for seconds, long enough on a busy Mac for Phosphor
  to count as frozen and restart itself.
- Fixes a crash where Phosphor could close by itself while you used the interface ("index out of bounds" in the
  problem report, seen on Windows).
- Mac: Phosphor no longer lists its own Syphon output among the Syphon sources.

## 0.5.57 (2026-12-11)

- Mapping: a picture or movie put on a slice now shows whole and unstretched by itself. Before, a picture that
  wasn't the canvas's shape (a tall or square image on a 16:9 canvas) came cut at the top and bottom, and the slice
  started on only the middle of it. This happens when you pick a layer for a slice, choose "A file…", or drop a file
  or input on it. A layer that's also in the mix keeps its own fit; a slice you have already warped keeps its shape.
- Mapping Studio: a **Whole picture** button on a slice (Shape) does the same for a slice you already have: the
  layer set to Fit, the input region on the picture, the slice in the picture's shape.
- Input region: hold Shift while dragging a corner to keep its proportions, or switch on **Keep proportions**
  (Input region) to keep them always; Shift then frees it.

## 0.5.56 (2026-12-11)
- Clips: the column buttons (▷ 1, 2, 3…) now move with the grid when you scroll it sideways, so each stays over its own column. They stood still before, and far columns had the wrong buttons over them.
- MIDI / OSC: the mappings have their own part of the panel. Drag the line above them to make the list taller or shorter; the settings above scroll in what's left.
- MIDI / OSC: each mapping stays on one line and the list scrolls sideways, so nothing in a row is cut off in a narrow panel.

## 0.5.55 (2026-12-11)
- Keyboard shortcuts you can change: Edit › Keyboard Shortcuts… lists every menu command with a search box. Click a command's key and press the new one; a key another command already has is refused with that command's name and a "Use it here instead" choice. Clear takes a key away, Reset brings one back, Reset all brings them all back. The menus and tooltips show your keys.
- Vietnamese (Tiếng Việt) joins the languages (sun menu › Language).
- Windows: the installer is now named Phosphor-0.5.55-Windows-setup.exe, and every release lists its downloads' checksums in SHA256SUMS.
- A sound input that keeps failing no longer fills the log with the same line.
- Phosphor's downloads and updates now come from github.com/gworkshopapps/phosphor. Copies already installed find their updates there by themselves.

## 0.5.54 (2026-12-10)
- Menus stay open when you click a field, a number or a slider inside them. A right-click menu used to close the moment you clicked into one: an OSC address, a MIDI channel or number under Map to…, a slider's exact value.
- Mapping by hand (right-click › Map to…): the MIDI CC / MIDI Note / OSC list no longer closes the whole menu when you click it, and the menu stays open until you press Map or click outside it. Lists inside menus open as a submenu everywhere.
- Windows and Linux: the window always opens whole on its screen. On a 1080p screen it could open reaching below the bottom edge, with the status bar out of reach until it was moved or maximized.
- Mac: a new install window in the disk image, now named Phosphor-0.5.54-macOS.dmg.

## 0.5.53 (2026-12-09)
- Mac, full screen: the area tabs and top-bar buttons always take clicks. When the pointer touched the top of the screen, macOS's title bar slid down over them and took every click; the top bar now moves below it while it's there.
- Windows: with the Phosphor window minimized, the show and its output windows keep their full frame rate (they dropped to about 9 fps).
- The Projects window opens in the middle of the screen.
- Windows: when Windows itself closes Phosphor (shutting down, restarting or signing out), the problem report says so instead of looking like a crash.

## 0.5.52 (2026-12-09)
- Mac: streaming out over SRT works (Stream › SRT), and so do srt:// addresses as live layer inputs.
- Output › GPU now lists each way a graphics card can draw (DirectX 12, Vulkan, OpenGL on Windows), so an older card that stalls on one can be switched to another.

## 0.5.51 (2026-12-09)
- Clips have a new trigger mode, Retrigger: every press plays the clip from its start, also while it's playing, like a drum pad.
- Windows: Phosphor no longer closes at start on computers using Windows' basic display driver.

## 0.5.50 (2026-12-08)
- Match the beat on a movie with no steady beat now just says so, without offering to report a problem.
- Windows: when Phosphor ends unexpectedly, its log now says how (closed by another program, out of memory and so on), so these reports can be tracked down.

## 0.5.49 (2026-12-08)
- Signed in with Pro or a founding membership: no more Donate button or Donate menu item. Thank you for supporting Phosphor.
- Every language (Español, Deutsch, Français, Italiano, Português, 日本語, 简体中文, 한국어, Nederlands, Polski, Türkçe) now covers all of the app, including the newest windows and messages.

## 0.5.48 (2026-12-08)

- Mac: updates now install when Phosphor was opened straight from the downloaded disk image or from Downloads. Before, macOS kept that copy read-only and the update failed. The new version now goes into Applications.
- Problem reports now say why an update didn't install.

## 0.5.47 (2026-12-06)

- Problem reports show when each crash happened, only include what's new since the last report, and show a crash
  that repeated once, with how many times.

## 0.5.46 (2026-12-06)

- Mapping Studio, laid out like other mapping apps: the list of slices and masks with what you picked under it on the
  left, the Input and Output views side by side, and the add buttons (slice, shapes, masks, stage photo) along the top
  of the list.
- Draw a mask point by point on the Output view: Shift keeps a line straight, Delete (or Cmd+Z) takes back the last
  point, Enter or the first point closes it, Esc cancels.
- Click a layout or group in the list and whatever you add or draw next goes into it.
- Every row of the slice list has its show / hide, solo or invert, lock and fade in the same columns.
- Quitting with unsaved changes asks to save; the next start offers what you were working on.
- Sliders show a small notch at their default value (double-click goes back to it).
- G-Drop visualizers are picture tiles that play with the sound while the pointer is on them.
- The Mixer reads left to right in the same order as the layer list.
- Media: a skip button on each tile, the View button shows how it's sorted, click a sort again to turn it around,
  hover shows just the name, and a skipped file does nothing when clicked.
- Random picks files that can play right now and doesn't repeat until most of the others have had a turn.
- Your X likes and bookmarks bring in videos as well as GIFs; Load more shows how far it is; a problem with signing
  in opens a window that says how to fix it. Followed accounts can be dragged into order.
- The status bar shows the sound level (click it for the Audio settings).
- The beat detector no longer jumps between a tempo and double or half of it.
- Movies with Auto-match on start already at the beat's speed.

## 0.5.45 (2026-12-05)

- Updates show how far the download is ("Downloading… 12 of 40 MB"), so a slow connection doesn't look stuck.
- Quitting Phosphor while an update downloads no longer throws the download away: it goes on from there next time.

## 0.5.44 (2026-12-05)

- On some Intel Macs, a Phosphor that was only waiting could be closed and opened again as if it had frozen. It now
  looks a second time before deciding.
- Freeze reports say more about where Phosphor was waiting.

## 0.5.43 (2026-12-04)

- On a Mac whose disk is full, Phosphor was closed and opened again as if it had frozen while it was working fine.
  It now keeps running. (Saving still needs free space: free some up when Phosphor says a save failed.)

## 0.5.42 (2026-12-03)

- Presets on every effect and generator: the bookmark button on an effect (Inspector), beside a generator's name and
  in the Effects and Sources panels. Save an effect's settings under a name (its values, motion, mix and blend) and
  use them again in any project. Locked settings stay as they are. Yours go along with your account copy.
- Nearly 100 ready-made presets, many of them moving with the beat or the sound.
- The Update window stays in the middle of Phosphor, also when the window changes size after it came up (it was left
  over at the left); drag it to put it elsewhere.
- Eight new effects: Melt, Prism, Contours, Hologram, Glass Tiles, Heat Haze, Oil Paint, Woven.
- Nine new generators: Silk, Northern Lights, Caustics, Beam Fan, Horizon Grid, Lava, Hex Pulse, Kaleido Bloom and
  Sound Halo (a ring that moves with the sound).

## 0.5.41 (2026-12-03)

- Cues: a clip's own effects come back when a cue brings the clip back. Before, they were gone after another cue had
  switched the layer to a different clip. The clip's own speed, loop and modulation come with it too. Cues you
  already have work without recording them again, unless the same file is in several clips of the layer: record
  those again once.

## 0.5.40 (2026-12-03)

- Mac menu bar: File › Open Recent and View › Layouts › Delete are there now, as in the in-window menu.
- Save Layout: pressing Enter saves the layout (only the Save button worked).
- Cues: recording a cue again also takes the mapping slices as they are now (it kept their old positions).
- Recording: an HEVC recording is always saved as .mp4, whatever ending you typed. Before, it was written under
  the typed name and the media bin was given a .mp4 name that didn't exist.
- LED / DMX over sACN: universes count from 1. The first fixture starts on universe 1 and the monitor shows the
  universe really sent. Before, universe 0 went out as universe 1, on top of a fixture really on 1.
- Session: the "Password to control" help says what on and off do. Off: anyone who opens the link can control the
  show. OSC and DMX input never ask for a password.
- Privacy: Phosphor's settings file (it holds stream keys and the session password) can be read only by your own
  user account on Mac and Linux. Before, other accounts on the same computer could read it.

## 0.5.39 (2026-12-03)

- Lasers: Blackout now switches the lasers off, as its help always said. Before, they dimmed to dark with the picture
  but stayed armed. They go off the moment Blackout is pressed, and stay off when the show comes back: press Arm
  lasers again when you want them. Arm lasers can't be pressed while Blackout is on.

## 0.5.38 (2026-12-03)

- Adding a mask while a slice is selected: the Add mask menus (Mapping Studio and the Mapping panel) now list the
  shapes twice, "On <that slice> only" first, then "On the whole output". A mask on a slice cuts that slice alone
  and moves with it; a mask on the whole output cuts every slice.
- A mask's "Attached to" setting says "The whole output" instead of "Nothing (stays put)", and with several slices
  it says in words that the mask cuts all of them and how to make it cut one.

## 0.5.37 (2026-12-03)

- Phosphor is never ended while it's busy: while a project is being saved, a show exported or packed, or Quit is
  finishing saves and recordings, the part that restarts a frozen Phosphor leaves it alone. Before, a Quit that
  needed more than 20 seconds to finish its files could be cut short and Phosphor opened again.

## 0.5.36 (2026-12-02)

- **Fixed: two "only inside shows" masks that overlap.** With two inverted masks on one output, one inside the other
  or crossing it, a black wedge cut through the picture and parts of it went missing. They now work as two windows
  joined together, soft edges included. (Thank you for the careful report.)
- **Mapping Studio: duplicate a mask.** Right-click a mask in the list or on the canvas and choose Duplicate: a copy
  with the same shape and soft edge appears beside it, selected. Drag the box around it to move or size it, for a
  smaller copy of a shape inside the first one. (Thank you for asking.)
- **Windows: shutting down is no longer called a crash.** When Windows shut down, restarted or signed you out with
  Phosphor open, the next start said Phosphor had quit unexpectedly and sent a problem report. Your show still comes
  back as it was; it just isn't treated as a crash anymore.
- **Windows: sleep and wake are noted in the session log**, so a problem report from a computer that slept says so.

## 0.5.35 (2026-12-02)

- **Mac: fixed the freeze after a file window closes.** After you opened or imported a file, or pressed Cancel,
  Phosphor could keep drawing but stop taking clicks and keys until it was forced to quit. The same could happen
  when the window was covered or the screen was slow for a moment. Phosphor now keeps answering.
- **Fixed: opening the Library in an area with every panel closed.** If you had closed all the panels of an area,
  the Library button did nothing and Phosphor reported an internal error. It now opens the Library there.
- **Mac: Quit always quits.** Quitting could close the window and leave Phosphor running with nothing on screen,
  still in the Dock, until it was forced to quit. It now ends at once.

## 0.5.34 (2026-12-01)

- **Slow Macs: problem reports now say what was slow.** On some Intel Macs with two graphics cards Phosphor can
  take seconds to draw a frame. When that happens, the log and the problem report now name what the time went on,
  so it can be fixed. Nothing else changes in this version.

## 0.5.33 (2026-11-30)

- **The Update window is easier to read.** It opens in the middle of the app every time, and once the new version
  is installed it says READY with one big Relaunch now button. The top bar's Relaunch to update button is lit.

## 0.5.32 (2026-11-30)

- **Set List: play your show song by song.** A new panel for bands (View › Panels › Set List). Set up the look for
  a song, press + Song, and repeat for the set. A big NEXT button goes to the next song, with Back and Next part
  beside it; right-click any of them to put it on a footswitch, a pad or a key. Reorder the songs for tonight,
  rename them, and give a song parts (verse, chorus) to step through. Songs are the cue groups of the Cues panel,
  so both show the same thing and nothing else changes.

## 0.5.31 (2026-11-30)

- **Mac: Phosphor no longer freezes when a screen is slow to answer.** When macOS kept a window waiting for its
  next picture (a display waking, a file window opening, several outputs on external screens), the whole app waited
  with it: the window stopped answering, the pointer turned into the spinning wheel and the show stuttered. Each
  window now waits on its own, so the interface and the other outputs keep running.
- **Problem reports:** an app that was ended from outside while it was still drawing is reported again, at most
  once a day from a computer.

## 0.5.30 (2026-11-30)

- **Closing Phosphor from outside is no longer reported as a problem.** When something else ends Phosphor while it
  is running fine (a script, a shutdown, another tool), the next start no longer sends a problem report for it.
  An end after the picture had stopped moving is still reported.

## 0.5.29 (2026-11-29)

- **The beat detector is in sight.** A light that jumps on every kick, and the tempo Phosphor hears in the music,
  now sit beside AUTO in the Clips tempo row and in the status line at the bottom, so you can see it has the beat
  from any area. Click either one to open the Audio panel.

## 0.5.28 (2026-11-29)

- **Sign in with your browser.** The Account panel has a new button beside Sign in: your browser opens, you sign
  in there any way you like (a passkey, an email link, a password), type the code Phosphor shows, and Phosphor is
  signed in. Accounts with a passkey, or made by an email link with no password, couldn't sign in to the app before.
- **Windows: Phosphor no longer closes when the graphics card runs short of room** for a frame of the interface
  (seen on a Radeon RX 550). That frame is skipped and the next one draws as usual.

## 0.5.27 (2026-11-28)

- **Mac: Phosphor no longer freezes waiting for the screen.** When macOS stopped handing a window its next picture,
  Phosphor waited for ever and had to be force-quit. It now gives up after a second and keeps the show running.
- **Unplugging a drive no longer stops your clips.** Clips playing from an external drive are copied to this computer
  first and switch to the copy as soon as it's made, so they keep playing if the drive goes. A clip with no copy yet
  holds its picture and place, says its drive was unplugged, and plays on by itself when the drive is back.
- **Recording, streaming and rendering work again** (0.5.26 couldn't make a file), and now also on Windows and Linux,
  using the graphics card's encoder where it has one. ProRes records on every Mac.
- **Show safety:** quitting, closing the outputs while they show, opening another project or starting a new one ask
  first when something would be lost. Delete / Backspace only delete a layer with the pointer over the layers. Deleting
  a Control Surface page asks first, and there is now a Delete page button in Edit.
- A click in Media picks a clip; a double-click or a drag plays it (the brightness menu brings back one-click play).
- Clips can store an opacity that is set on the layer when the clip plays.
- Stop all also cancels clips waiting for the next beat or bar.
- A layer’s loop length or cut no longer carries over to the next movie (and gets saved as that movie’s cut). Thanks
  to rdysell for the fix.
- New Designer comp stays open and new layers go into it; a comp’s name in the clip grid opens it. Thanks to rdysell.
- Mixer: long layer names stay on one line. The step sequencer's speed list no longer closes its menu.
- Clip grid: only the playing column lights up, the playing clip is clearly framed, and names read on any picture.
- Easier to read: stronger text contrast, Undo / Redo say what they undid, Windows and Linux show Ctrl instead of ⌘.
- Smoother: hidden layers cost far less, big shows use much less memory, saves and shader builds no longer pause the
  interface, and outputs can be drawn on a thread of their own (Output › Render thread, off by default).
- Linux and Windows: outputs fill their screens, two of the same capture card both work, audio interfaces with any
  sample format work, Windows crashes are logged, and the Raspberry Pi updater downloads its own build.
- Crash reports say more about what went wrong.

## 0.5.26 (2026-11-26)

- Mac: a full-screen output stays put. macOS sometimes moved it back under the menu bar, so the picture (and every
  mapped slice) slid down and the desktop showed above it; Phosphor now notices within a second and puts it back.
- Windows: a full-screen output no longer has a thin white line along its top edge.
- Windows: on a computer with no graphics card driver installed, Phosphor now says so when it starts (it can only
  draw very slowly there) instead of just running at a frame a second.
- Transform shows a layer's position in pixels of its canvas (X 480 px) and its size as a percentage (Scale 150%,
  Scale X / Y too); right-click › Value takes pixels and percentages. Saved projects are unchanged.
- Saving no longer stops Phosphor while a slow drive (an external, network or sleeping disk) takes its time: the
  show keeps playing, the status line says it's still saving, and quitting waits for the save to finish.

## 0.5.25 (2026-11-25)

- **Mac: the show no longer drops to one frame a second while Phosphor's own window is covered.** With the window
  under a full-screen output (or anything else covering it), every frame waited a second for a picture macOS never
  gave, so everything looked frozen. A covered window is no longer drawn; the outputs keep their pace.
- **An output that fills the screen Phosphor is on no longer leaves you stuck.** With one screen, a full-screen
  output covered Phosphor's own window, the menu bar and the Dock, and hid the pointer, so it looked frozen. Now the
  output says how to get back (Esc or double-click), keeps the pointer, and Esc works even when the output wasn't
  clicked first.
- **A file window that macOS refuses to open** now shows a message instead of doing nothing.

## 0.5.24 (2026-11-25)

- **Reports from a Force Quit say what Phosphor was doing.** When Phosphor is ended from outside on a Mac or on
  Linux, the report now also says where it was at that moment and how long before it last drew a frame.

## 0.5.23 (2026-11-25)

- **Crash reports say more.** When Phosphor ends without quitting on a Mac or on Linux, the report now says whether
  it crashed (and where) or was ended from outside, such as by Force Quit. Before, those reports said nothing.

## 0.5.22 (2026-11-24)

- **Windows: an old graphics card is used instead of drawing on the processor.** On a PC whose card only works
  through OpenGL, Phosphor picked Windows' software renderer and ran at about a frame a second, freezing and
  restarting. It now picks the real card.
- **Fit is in the Inspector too.** A layer's Fit / Fill / Stretch / 1:1 choice (how a picture that isn't the
  canvas's shape is shown) now also sits at the top of the Inspector's Transform section, with a tip saying what
  each does. It was only on the layer's card.
- **Two Rutt-Etra effects on one layer work.** Rutt-Etra and Rutt-Etra Points together in one chain (or two of
  either) gave a skipped GPU error every frame and the second one drew nothing.
- **Steadier outputs on a flaky projector cable.** When a screen drops out and comes back within seconds, its
  output now waits until the screen has stayed back for 2 seconds before filling it again, instead of reopening
  every time (each reopen caused a stutter).
- **A slice's blend shows in the slice list.** A slice set to Add, Screen, Multiply, Lighten or Subtract gets a
  small blend icon on its row (hover for which one).
- **Formulas can choose.** Computed widgets and a mapping's Formula step now take `if(a > b, a, b)`, `not`,
  `<= >= == !=`, `&&`, `||`, and named steps: `x = a * 2; x + b`.
- Crash reports carry only what happened since the last one. A run that ended without a logged crash used to send the end of the crash log anyway, so a weeks-old crash looked like a new one.
- **Projects in your account.** A project you saved to your account (File › Save to Account) now keeps that copy up to date: every Save writes the file on your computer first, then updates the copy in your account. Phosphor remembers which file goes with which account copy, also after a restart, so saving again never makes a second copy. Save to Account with nothing saved there yet saves it under the project's name right away.
- If saving to your account fails (no connection, project too big), the status note says so, not only the Account window.
- Opening another project no longer leaves Save to Account pointed at the project you had open before.

## 0.5.21 (2026-11-24)

- **Fewer needless restarts.** The freeze guard could restart Phosphor just as it started drawing again, or
  when it couldn't tell what Phosphor was doing. It now checks once more before restarting, and gives Phosphor
  another 20 seconds when it can't tell. On Windows it now leaves Phosphor running while its window still responds.
- **No more stalls on Macs while nothing is touched.** Phosphor could stop drawing (outputs too) from a second to
  several minutes, until the mouse moved, when macOS didn't deliver a redraw it had asked for. It now notices within a
  quarter of a second and draws anyway.
- **Output windows on older graphics chips no longer close Phosphor.** On some older PCs (Windows, drawing with
  OpenGL), opening an output window could make Phosphor quit. Now a window the graphics driver won't draw into stays
  blank and Phosphor keeps trying it, and the problem report says what the driver refused.
- **Button grids.** Make a Choices widget taller and its buttons become a grid (16 choices in a square = 4 × 4
  pads), on the Mac and on the phone page.
- **Meters on the Control Surface.** A Meter widget shows any control's value live as a bar (a layer's opacity, a
  modulator, the master fade…): tall ones fill upward, wide ones to the right.
- **Knobs on the Control Surface.** A round knob widget: drag up or down to turn it, double-click for the middle.
  Like a fader it drives any targets, can move by itself and has a guest range; it goes to TouchOSC as a knob too.
- **Control Surface presets.** Save a page's fader, switch and pad positions by name and bring them back with one
  click: faders glide over a fade time you set, switches change at once. Next steps through them, and both a preset
  pick and Next can be mapped to a controller.
- **Soft takeover for each mapping.** A controller mapping's ~ menu has a new Pickup step: wait for the fader,
  glide to it, or jump, for that mapping only. Mappings without one follow the Soft takeover switch in MIDI / OSC.
- **Pick lists inside menus open again.** The Language list in the brightness (sun) menu, and the Format and fps
  lists in Render… and a cue's laser looks, closed the whole menu instead of opening. They now open as a list beside
  the menu.
- **A jump right after a clip starts lands in the right place.** On a busy computer, jumping in a movie before its
  first picture had appeared (a cue that starts a clip part-way, a quick scrub) could show a picture from the
  start of the movie instead.
- **More of the interface is translated.** Lines that start with an icon and hold more than one value (the Media
  panel's "Plays on: …") stayed in English in every language.

## 0.5.20 (2026-11-23)

- **Updates reach people who keep an output open.** The update found when Phosphor opens now installs even with
  outputs open (before, outputs that reopen by themselves held every update off). Checks made later, during a show,
  still wait for the outputs to close.

## 0.5.19 (2026-11-22)

- **Privacy:** nothing is sent by itself until you've answered the one-time notice. A crash report from before
  you answered waits for "Keep sharing" (and is dropped on "Turn off").
- **Delete my reports** says what it did even after the menu closes, and asks the server nothing when this
  computer never sent a report.
- After the computer restarts from a power loss or a hard shutdown, Phosphor still offers the show back the way it was.

## 0.5.18 (2026-11-22)

- **Links work:** the ? help button, Help › User Manual, Donate, the release notes in the Update window and the
  account pages open in your browser again (they did nothing before).
- **Two copies of Phosphor open at once** no longer trip each other's freeze check (one copy kept being closed and
  reopened as the other).

## 0.5.17 (2026-11-22)

- **Privacy:** Phosphor now tells you, once, what it sends by itself to help fix problems (crash and freeze
  reports, and an anonymous count when an update downloads) and lets you keep sharing or turn it off. One switch
  covers it all (brightness menu › Privacy), and **Delete my reports** removes everything this computer sent from
  the Phosphor report server. Reports are kept 30 days.

## 0.5.16 (2026-11-22)

- **Windows draws with DirectX 12** when the graphics card has it (Vulkan before): Vulkan lost the graphics card on some
  laptops and AMD graphics, which closed Phosphor.

## 0.5.15 (2026-11-22)

- **Web app: outputs open in a browser window of their own**: drag it to the projector and double-click for full
  screen (it was a panel inside the interface). Allow pop-ups for the site the first time.
- **Web app: Phosphor's icon in the browser tab.**
- **No more restarts of a Phosphor that isn't stuck:** the freeze watchdog leaves it running when it's only idle
  (waiting for something to happen), and gives it a minute after the computer wakes from sleep.

## 0.5.14 (2026-11-21)

- **Windows: no more crash when a screen goes away** (a projector unplugged, a monitor going to sleep or display
  settings changing could close Phosphor with "invalid monitor handle").
- Freeze reports name where Phosphor was stuck in plain words on every Mac.

## 0.5.13 (2026-11-21)

- **Linux: cameras and capture cards play** (they were listed, but opening one said its input type wasn't
  available).
- **Windows: a webcam that's busy for a moment** ("Input/output error" when it starts) is tried again, and the
  camera list doesn't disturb a camera that's starting.

## 0.5.12 (2026-11-21)

- **Send problem reports** (on by default; switch it off in the brightness menu or in Help › Report a Bug): after a
  crash or a freeze Phosphor sends the diagnostics to the team by itself (no project content, no file, layer or
  device names). If you're signed in to your G Workshop account, the report is linked to it so we can follow up.
  Report addresses (IP) are no longer kept.
- **Cameras and capture cards on Windows and Linux**: they now show in Inputs and the layer camera menu (they
  only worked on the Mac before). A project made on a Mac opens the same-named camera on the other computer.
  Help › Report a Bug lists the cameras and capture cards Phosphor can see. Cameras, capture cards and streams
  open in the background: one that doesn't answer leaves its layer empty instead of freezing Phosphor.
- **Freeze reports** now say where Phosphor was stuck (the downloaded app couldn't before), so freezes people
  report can be found and fixed.
- **Help** (the ? button at the top, or Help › User Manual) opens the user manual on phosphorfx.com, in the
  language Phosphor shows, so the answers are always the latest.
- **Morpholio Trace drawings** open in Phosphor (File › Import…, or drop the .morpholiotrace file on the window):
  each drawing layer becomes a Phosphor layer with its picture placed as in Trace, its name, opacity and
  hidden layers kept, in a new folder beside the drawing. (Pen strokes come across as pictures, not lines.)
- When an update starts downloading, Phosphor sends one anonymous count (just "phosphor", the version you have and
  the new one; no account, no address, nothing about you) so the G Workshop download numbers can tell updates from
  new people. The update never waits for it.
- **Online downloads** with no stated size that run past the limit are now refused (a smaller copy is tried)
  instead of being kept cut off as if they were whole.
- **Timeline**: removing a key you were dragging no longer removes a different key.
- **Session on port 65535** no longer opens its secure link on a random port.
- The Session, Stage, Timeline and patch editor panels do less work every frame (smoother with big shows,
  long sounds or long undo histories).
- **Double-click a project or packed show in Finder** (or drop it on Phosphor's Dock icon) and it opens in Phosphor,
  whether Phosphor is already running or not.
- **A projector unplugged mid-show** no longer lands its output on another screen (or over your control screen):
  the output hides and a notice says so; plug the projector back in and the output fills it again by itself.
- **One number, many texts** (Designer): wire one Number box into as many Text boxes as you like; each shows it
  its own way: `{n} points`, `{min} minutes left`, `{mm:ss}`, `{h:mm:ss}`, `{n.1}`, `{text}`. Any text layer can
  show a number too (Inspector › Live text › A number).
- **Countdown box** (Designer › Data › Countdown): counts down from the time you set (Restart starts it again);
  wire it into Text boxes for "5 minutes left" and "04:59" at once. A Timer box can count down too (Count down).
- **Web list box** (Designer › Data › Web list): paste a link to a news feed (RSS / Atom) or to JSON (with the
  path to the list, like `articles.*.title`) and wire it into a Text box: it shows one item after another, every
  few seconds (you pick), and asks the website again every few minutes (5 by default). If the website doesn't
  answer, it keeps showing the last list and says so in the box. Long items wrap onto more lines.
- Designer: letting go of a number wire on empty canvas now offers a Text box, and the box you pick there comes
  wired (a Number picked that way used to come unwired).
- **Packed shows** (File › Save Packed Show…): the whole show in one `.phosphorpack` file (the project, every media
  file, and the shaders and LUTs it uses) to carry to another computer. Open it there with File › Open (or drop it
  on Phosphor): it unpacks into a folder beside it (or one you pick) and the show opens with all its media found.
- **Send this show to another Phosphor on your network** (Session panel › Send this show): pick one of the
  Phosphors listed; the other computer asks "… wants to send you a show (2.3 GB). Accept?" and nothing arrives
  without a yes. It needs your Session password when you have one. Both sides see how far it got and can cancel;
  the show opens there when it arrives (in Documents › Phosphor Shows).
- Export Show now also carries LUTs and shaders kept in subfolders.
- An ISF shader with an accented letter in odd places, or a setting written as "nan" or "inf", no longer stops
  the shader from loading.
- The Session keeps answering phones after one hangs up at the wrong moment (it could stop taking new
  connections until restarted), and its HTTPS key is now readable by your user only.
- TouchOSC and other apps browsing Phosphor's controls (OSC Query) no longer wait on a slow or silent device.
- Fewer chances of crackles: the sound and audio-input threads no longer ask for memory while they run.

## 0.5.11 (2026-11-18)

- **Record DMX from another program or a desk** (LED / DMX › Record DMX › what comes in): LightJams, a console,
  anything sending Art-Net or sACN to this computer; play it back here (the first step to a Raspberry Pi that runs
  a show on its own).
- **Stage layout** (Outputs › Stage): a big black canvas of the venue with every output live where it really
  is: drag an output into place, size it by its corner, edges snap to each other; scroll or drag the black to move
  around, pinch to zoom; a picture of the venue behind them if you like (Venue picture). Saved with the project.
  The earlier side-by-side view is still there (Tiles). **LED / DMX fixtures show there too**, each light in the
  color it's being sent (the picture, a recording playing back, Flash / Chase), true to scale with the outputs; drag
  them into place like the outputs.
- **Every project in Recent gets a copy on this computer while its drive is connected** (at launch and when the
  Projects window opens), not only the ones you open, so each opens later with the drive away. A project that has
  no copy yet says so on its card.
- **LED / DMX: send out of a chosen network adapter** (Send out of): a rig on its own network (an Ethernet cable)
  while the Wi-Fi stays on. sACN multicast and Art-Net broadcast go out of that adapter. A warning says so when the
  controllers are on a network this computer isn't on.
- **Find PixLites:** Advatek PixLite controllers on the network are found and their setup read (Phosphor only
  asks; nothing on them changes). **Add** makes one LED strip per output, patched exactly as the boxes are.
- **Flash and Chase** on every LED strip: light just that string (everything else dark), or run one pixel along it
  from its first pixel, to find which string is where and which way it runs.
- **DMX in** listens on every network adapter, to as many sACN universes as you set (32 unless you change it; it
  was 16 on the default network only).
- **Footage on a drive that isn't plugged in keeps its pictures.** Clips and media tiles show the thumbnail from
  the last time the file was there, with a "Not connected" band across the top. Dimmed means it can't play right
  now; not dimmed means a copy on this computer still plays it.
- **Cache settings** (brightness (sun) menu): how much Phosphor keeps on this computer (copies of clips from other
  drives, thumbnails), a **Clear** button, **Clean up after** (clip copies and thumbnails not used for that many
  days are removed when Phosphor starts; 30 days unless you change it, 0 = never) and **Up to** (the most the clip
  copies may take; 25 GB unless you change it).
- **Play to a Phosphor somewhere else, over the internet** (Session › Reach from the internet): Phosphor asks your
  router to let the Session in from outside and shows the address to share (it needs a password to control first).
  On the other Phosphor, **Show its picture** (Follow another Phosphor) puts that output on a new layer, live:
  no project or media needed there; or Follow it to play the same show in sync. When the router won't open the
  port, Phosphor says which port to forward by hand.
- **Link by dragging:** drag a modulator, a Control Surface widget, a MIDI / OSC monitor row, or any slider (hold
  Alt) onto a slider to link them. The slider lights up while it can take the drop.
- **LFO window:** each modulator opens in a window of its own, with a big live wave (click or drag to scrub),
  pause, reverse, retrigger, and how much each control follows it.
- **Dials:** up to eight named dials on a layer, group, clip or MASTER, saved with it, each driving any settings
  with its own part of the dial, curve and range. Map a knob to a dial; each has an OSC address.
- **Learn a row** (MIDI / OSC › Mappings): move the first and last knob of a row and the ones in between are
  mapped too (clip columns, layer opacities, a layer's dials).
- **Safer sessions:** following a Phosphor with a session password needs that password (typed next to its
  address); followers never get projector passwords; web pages from other sites can't drive the show; a device
  that keeps guessing the password waits longer each time; the session takes a sane number of connections and
  WebRTC viewers (shown in Devices, where they can be disconnected); each audience phone gets its id from the Mac
  and is held to a sane rate. An OSC question with a wildcard gets a short answer, not thousands of packets.
  (An older Phosphor can't follow a leader that has a password.)
- **Saving is safer:** a crash while saving can't leave a cut-off project or settings file, a failed backup no
  longer stops the save, and autosave backups no longer push out the backups of your own saves. Quitting while
  recording Hap finishes the movie; a stuck FFmpeg no longer hangs a recording or stream.
- **Fixes:** recalling a venue keeps masks on their slices and slices in their groups; packed shows include
  shaders used only by clip or file effects; two controls following each other settle instead of chasing each
  other; an edited project no longer reuses ids; a cue fading in keeps going to that cue when the list changes;
  very large watched folders keep all their files in Media; automatic crash reports leave out your user name.
- **Fewer stutters and less memory over a long show:** sending OSC to a computer by name, control lists, media
  sorting, account syncing, MadMapper import and the calendar file no longer hold up the screen; reconnecting OSC
  or restarting the Session no longer fails with "address in use"; Shader Editor changes and removed effects free
  their graphics memory; a screen capture removed while starting stops; converting a damaged movie no longer
  hangs; the virtual camera does less work while nothing takes its picture; less copying when streaming,
  recording, NDI and the session run together.
- Search boxes in lists (fonts, what to control, add menus) start empty each time and no longer hold the keyboard.

## 0.5.10 (2026-11-17)

- **A project on a drive that isn't plugged in still opens.** Phosphor keeps a copy of every project you open or
  save on this computer. Click the project in Recent with its drive away and that copy opens (clips on the drive
  show as missing until it's back). Save keeps your work on this computer meanwhile, and writes it to the drive
  the next time you save with the drive connected. Projects opened before this version need their drive once.
- **Report a Bug › Save a snapshot…:** one text file with everything about Phosphor at that moment (graphics
  card, every layer and how its movie decodes, outputs, the run's log, the project) to attach to a report. Save it
  while the problem is on screen. Reports also say which graphics card is in use and how many movies decode on
  the card or on the processor.
- **Windows: movies are handed to the graphics card to decode** (H.264, HEVC and VP9, any card), so many movie
  layers at once shouldn't pin the processor while the card sits idle. A movie the card can't take still plays, on
  the processor. This is new: if a movie looks or plays wrong, please tell us (Help › Report a Bug).
- **Audience play: what guests get is its own row** (Session › Audience play › Guests get): Clip columns, Surprise
  button, Game pad. Switch one off and it leaves the play page and its presses are refused.
- **Four more languages:** Nederlands, Polski, Türkçe and Korean (brightness (sun) menu › Language), so the app
  speaks the same twelve languages as the website. Korean uses the font already on your Mac or PC. The other seven
  languages are complete again: everything added since 0.4 was still in English.
- **Starter pack** (File › New from Template): five ready-made looks, each a comp of its own, made only from what
  ships in the app. Aurora (a turning kaleidoscope), Hyperspace (a tunnel with stars), Neon (mirrored glowing
  lines), Sound (moves with whatever is playing) and Bloom (sparks feeding back on themselves, built in the
  Designer). Change anything in them.
- **Only** on a comp's band (Layers and Stack, when there's more than one comp): shows that comp and switches the
  others off, so you can click through looks.

## 0.5.9 (2026-11-17)

**Designer**
- **Numbers that work on other numbers** (right-click the canvas › Numbers): Math (two numbers into one), Smooth
  (follows slowly, with its own rise and fall), Range (a part of the travel stretched onto a new range), Gate (on
  above a line), Steps, Hold (a new value each time another number rises), Count (one step up on every rise, then
  around again), Envelope (a rise and a fall on every rise), Speed (a ramp that runs as fast as the number says),
  Delay (the number a moment ago) and Formula (your own: `a * b`, `sin(t * 0.2)`, `a > b`). Wire a Number box in,
  wire the result into any setting.
- **Feedback box**: shows another box's picture as it was a frame ago. Pick the box in it, wire it back in before
  that box (through an effect, into a Mix) and the picture feeds on itself: trails, tunnels, echoes.
- **Switch box**: up to four pictures in, one out. Click which in the box, or wire a Number into Pick and it moves
  through them (a Count box steps on the beat, an LFO sweeps), cutting or fading from one to the next (Fade).
- **Type to find a box**: the add menu has a search box. Type a few letters of any box, number operator, effect or
  generator and press Enter. Tab opens the menu too (as well as Space and right-click).
- **Let a wire go on empty canvas** and pick the box it should go into: the menu lists the boxes that take that
  wire, and the one you pick comes already wired. (The menu never appeared before; Space didn't open one either.)
- **Note**: your own words on the canvas, wired to nothing (right-click the canvas › Note).
- **Rename a box** (right-click its title › Rename…); a box of boxes shows its name in the path at the top.
- **Switch an Effect box off** (right-click its title › Switch off): the picture passes straight through.

**Also**
- Donate opens the new donation page, and the Donate button has an x to put it away (it stays in Help and can be
  brought back from the brightness menu).
- The stutter warning counts frames over the last few seconds, not since the movie started.

## 0.5.8 (2026-11-16)

**Undo**
- Undo works again. A project left playing made an undo step about twice a second by itself, so Undo stepped
  through copies that looked the same and your real edits fell off the end.
- Launching a clip or changing what's on a layer is not an undo step: Undo leaves the show playing and steps back
  through settings, effects and values. (Brightness menu › Undo includes clip launches, if you want them in.)
- Undo never moves the view: the open comp, what's folded and the screen an output fills stay as they are.
- Designer: Undo and Redo are the app's own. A deleted box comes back whole, and a changed setting is a step.
- The first Cmd-Z no longer does nothing.

**Media**
- Skip (don't play): a skipped file stays in Media, dimmed, and can't go live from there. A click shows what it
  is. Unskip beside Random brings back every skipped file on show.
- Files from a watched folder offer Skip instead of Remove (the folder brought them straight back).
- Taking away a watched folder or a collection asks first, with Don't ask again.
- The source list's headings (This Mac, Online, Collections) fold away with a click.
- Holding the playhead at the very end of a movie that's playing shows its last frame the whole time (the first
  frame flashed up).

**Looks and feel**
- Every command that removes something is red.
- Messages (Saved, Undone…) are a small note above the status line. They no longer shift the window.
- A layer's long file name is cut with an ellipsis, so its buttons stay on the card.
- Each slider can have its own click way (Jump or Drag); one button uses it for every slider.
- The Donate button can be put away: right-click it › Hide this button.

**Mixer, Designer, Effects**
- Mixer strips have a right-click menu: Duplicate, Move, Clear source, Delete.
- Designer: a right-click anywhere on a box opens that box's menu, with Delete.
- Effects: choose the picture the tiles are shown on: the selected layer, the whole mix, or one layer that stays put.

**Movies that will stutter say so**
- A warning sign on a layer's card while its movie drops frames, takes most of a CPU core, waits when played
  backwards, or plays from a network share. Hover for what to do.
- File info › How it will play: what to know about any movie, the conversion that suits it, and Convert a click away.

**Mapping Studio**
- Snap follows the mouse exactly (it stuck, lagged and jumped). A dragged or resized slice or mask lands on the grid without bending. Hold Cmd
  (Ctrl on Windows) to place freely.
- Masks from an EPS drawing as well as an SVG: Import mask… in the toolbar, and in every Add mask menu.

**Safer**
- Updates are only installed when they are signed by Phosphor's developer and unbroken (Mac), and wait for a show
  to end.
- Messages from the network can no longer freeze the app or stick a broken value in a control, and a project
  file from someone else can no longer start another program.
- Damaged files from other apps (Resolume, MadMapper) and damaged movies are refused instead of crashing.

**Fixed**
- Projects: a project whose drive wasn't seen can still be clicked. It opens if the drive is there (also when the
  drive came back under a slightly different name), and it stays in Recent when it isn't.
- Effect-style launch fades and masked slices no longer rebuild their pictures every frame.
- Closing a clip on a pulled drive or a stalled share no longer freezes the app.
- Control Surface "Moves by itself" and Designer "Save as a box…" stay open while you use them.

## 0.5.7 (2026-11-15)

**OSC**
- One controller page for any project: `/phosphor/layers/2/opacity` is the second layer from the bottom,
  `/phosphor/selected/layer/…` is the selected layer, `/phosphor/groups/2/…` the second group, and `fx/1/…` after
  a layer is its first effect.
- Ask for a value: send `"?"` to an address and the value comes back (a menu also sends its item's name).
- Nudge a value with `"+" 0.1`, `"-" 0.1` or `"*" 0.5`. On a menu, `"+"` is the next item.
- Pick a menu item by number or by name: `/phosphor/layer/3/blend "Add"`. Blend mode can be controlled and mapped.
  (A whole number sent to a menu now picks that item, counted from 0; it used to mean the last item.)
- Send all to (MIDI / OSC panel): every control that changes goes out as OSC to another computer.

**Linking controls**
- Any control can follow another: right-click it › Follow another control.
- Each thing a Control Surface fader drives can listen to just a part of the fader, with its own steps, curve or
  formula. One knob can play several things one after another.
- Links (MIDI / OSC panel): one list of what drives what.

**LFOs & Modulators**
- Phase and pulse width, and four more shapes: ramp down, exponential, smooth random, noise.
- Each LFO draws its wave with a playhead, and says what follows it.
- A project holds 32 modulators (was 16).
- Saved: keep your modulators as a named set. Four starters come with it.

**Audience play**
- Game pad: people at your show get a D-pad, A and B on their phones, in turns. Each press can be mapped in
  Phosphor and goes out as OSC to a 3D project. "Kit for 3D artists…" writes a Unity script, an Unreal component
  and the steps. (New: the Unity and Unreal files haven't been tried in those apps yet.)

**Outputs and mapping**
- A mask on a slice: right-click a slice › Add a mask on it. It cuts only that slice and moves with it.
- Two more slice blends: Lighten and Subtract.

**Designer**
- Layer box: bring one of your own layers into the network.
- A box's source row fits inside the box, so its buttons can be clicked.
- A comp can't be picked as its own source any more (it drew nothing and its movies stopped).

**Media**
- Files dragged onto the Media panel go into your media only: no layer or clips are made and nothing starts
  playing. With a collection showing, they go into it.
- Each tile shows the layers it's playing on.
- Skip: right-click a file › Skip. It stays in Media, but Random, Shuffle, autopilot and collections pass it by.
- Favorite what's playing: a star by the file name in the Inspector, and in a layer's menu.
- Long names in dropdowns are cut short (a long layer name made the grid jump between 3 and 4 columns).

**Effects**
- Transform: move, scale, rotate and flip the picture. Put it on MASTER to move the whole output.
- Effect menus open again (they closed as they opened).
- Every setting that picks one of a few things is a menu, not a number slider: Rutt-Etra Draw and Displace by,
  Mirror, Trails Mode, Slit-scan Slit and others. Saved projects keep their values.

**Layers and mixer**
- Layers keep their names when they load a file or clip.
- Each movie layer shows how much CPU it takes; the status bar's CPU is the whole computer's share.
- Crossfader: A and B buttons glide to that side over the fade time, with the easing you pick. They can be mapped.
  Moving the crossfader during a fade takes over.
- Layer cards pick their crossfader side (A / B).
- Controllers can select a layer.
- Scrubbing to the very end of a movie shows its last frame, not its first few.

**Sliders**
- A slider that something moves (an LFO, the sound, a modulator) shows it: a wave by its name and a thin outline.
- The right-click menu lights up what's on: what modulates it, what it's mapped to, Locked, snap points, limits.

**Menus**
- With one menu open, moving onto the next title opens it. No second click.

**Converting files**
- The Convert window keeps its size whatever you pick, and shows where the new file goes, with Change… to pick
  another folder. Clips from followed accounts convert into your library folder.

**Following accounts**
- When macOS keeps Phosphor from reading your browser's sign-in, it says so, with a button to the Full Disk Access
  settings.

**Updates**
- Updates never install or pop up while an output window is open: they wait until the show is over.
- Windows: Phosphor installs updates by itself, like on the Mac (from the next update after this one).

## 0.5.6 (2026-11-14)

**Outputs and mapping**
- Undo and Redo work in the output window (Cmd+Z / Ctrl+Z, Shift for Redo), with Undo / Redo buttons while its
  mapping handles are out. One drag is one step.
- A new slice leaves the output as it was: the first one covers the whole output, later ones show the part of the
  picture under them. Each new slice gets a name of its own.
- Slices and masks are listed as layer rows: eye, name and opacity on each, Solo and Lock on a slice, Invert on a
  mask. Drag a row onto a layout, a group or another row to move it there. Double-click a row to rename it.
- Rename opens a small window in the middle of the screen everywhere (it was a field tucked in a menu).
- Link X and Y scale on slices and masks: one Scale slider that keeps the proportions.
- The alignment grid is centered on the output: its lines mirror round the middle.

**Layers**
- New layers blend Add, so you can see them mix with what's below.
- A layer with depth or tilt keeps its Fill / Fit / Stretch (a touch of depth squashed the picture).
- Layers whose video is decoded on the CPU say so, with how to convert the file to Hap (plays on the GPU).
- The layer card's playhead and Speed line up with Opacity, with a play / pause button.
- Dragging along a movie's timeline shows the pictures as you go and plays on from where you let go.
- The loop marks sit right at the ends of the timeline and can be dragged on every layer card.

**Sliders**
- Right-clicking a slider on a layer card opens the slider's own menu (type a value, Modulate, Learn, Reset), the
  same as everywhere else.
- Choose how sliders take a click: Jump (the value goes where you click) or Drag (it moves from where it is). In
  any slider's right-click menu, or the brightness menu.
- A long setting name is cut short instead of disappearing.

**Following accounts**
- Refresh brings in new posts for the account you're looking at.
- Videos too: an X account can bring in its videos as well as its animated GIFs.
- Sign in to X / Instagram opens the sign-in page in the browser Phosphor reads from.

**Windows and Linux**
- Updating from inside Phosphor also brings the new and fixed shaders, color looks and transitions.

## 0.5.5 (2026-11-14)

**Inspector**
- An effect whose setting is a menu with long names no longer pushes the panel's buttons (hide, up / down, remove)
  out of sight: the menu fits the panel and its text is cut short.

**ISF shaders**
- A shader or LUT you drop into your ISF or LUT folder appears within a few seconds, without restarting Phosphor.
- Windows and Linux: File › Open ISF Shader Folder opens the folder (it only showed a message before).

## 0.5.4 (2026-11-13)

**Windows**
- An output sent to a screen is true full screen: the taskbar no longer shows over it and there's no white border
  round the edge. F, Esc or a double-click turn it back into a normal window.

## 0.5.3 (2026-11-11)

**Windows**
- Phosphor has its icon in the Start menu, on the desktop shortcut, in Explorer and on the taskbar.
- A fullscreen output shows the mouse pointer while you edit its mapping (Edit on output, or E), so you can drag the
  corners; it hides again when you're done.

**Phone remote**
- A text field on your Control Surface can be typed in: the phone's keyboard no longer closes as soon as it opens.

**Smaller screens**
- When the top bar runs out of room, File, Edit, Quick, View, Output and Help fold into one menu button.
- In a narrow layer strip, a "more" button holds Browse sources, Open a file and every live input (camera, screen,
  Syphon, NDI, stream).

**Sign-in**
- The sign-in card shows once, not at every launch. Sign in any time from File › Account & Sign In… or the top right.

**Fixes**
- Lasers: Undo and Redo never switch armed lasers back on. A computer following another Phosphor keeps its own laser
  projectors and arming, and takes the leader's laser looks.
- MIDI / OSC: moving one setting of an effect, generator, mixer or transition no longer resets its other settings.
- Effects panel: picking another effect no longer shows the last one's big picture while the new one loads.
- Patches: "Look at this box" ends when you leave the Shader Editor, so the effect is the whole patch again (also in a
  Shader Editor in its own window).
- Designer: "Wrap in a box" won't drop wires; it's grayed out when the boxes can't share one output.
- Control Surface: Arrange never moves or resizes a locked widget.
- MadMapper projects with rotations import.
- A table file in a data box is read in the background (a slow drive no longer stalls the show).
- MIDI / OSC panel: the Timecode out menu stays open while you switch Time of day.
- Linux: the status bar shows how much memory Phosphor uses.

## 0.5.2 (2026-11-10)

**Windows**
- Fixed: with an output window open, Phosphor could stop responding: the output stayed frozen on top and no button,
  not even close or minimise, did anything. Both windows now keep drawing and answering the mouse and keyboard.
- No more terminal window opening beside Phosphor, and none flashing up when it converts or downloads a video.

## 0.5.1 (2026-11-09)

Installs that just work, and tidier panels.

**Installing**
- Windows: Phosphor starts on a PC that never had Microsoft's Visual C++ runtime installed (it used to stop with
  "VCRUNTIME140.dll was not found").
- Intel Macs: the download is signed and checked by Apple like the Apple Silicon one, so it opens without the
  "could not verify" warning.
- Every download is unpacked and checked the ways people's computers do it before a release goes out.

**See an effect big before you use it**
- Effects panel: pick a tile and it shows center stage, big and live, beside its settings, on the selected layer's
  picture (or the whole mix). Change the settings and watch it; when it looks right, add it to the layer, clip,
  media file or MASTER, or drag the tile. Nothing changes in the show until you do.

**Tidier panels**
- Control Surface: in a narrow panel the toolbar wraps instead of running off the edge, and the empty canvas's hint
  wraps too.
- LED / DMX: a light's card stays inside the panel (Bright and Gamma share a row; the kind is a drop-down).
- MIDI / OSC: the settings sit in three rows by job (takeover, feedback, clock and timecode out); the mapping search
  box appears once there are more than six mappings; phone step 3 reads as one line.
- Effects: the tiles fill the panel's width.
- Stage and Scopes: the frame is the size of the picture instead of a tall black box.
- Mapping Studio: the Input view's caption no longer sits on top of the picture.
- Stack in a narrow panel: the source list no longer covers the layer's name (Open an image or movie is in the list).
- Outputs: the stray "Off" after a switch that's already off is gone (it read as "Sound Off" beside NDI).

## 0.5.0 (2026-11-09)

Lasers with a Laser Designer, the Designer for building visuals as boxes wired together, AI assistants that can run
the show with you, and old MadMapper, VDMX and Resolume shows opening in Phosphor.

**Lasers**
- Send looks to laser projectors through their controller boxes: Ether Dream, Helios, LaserCube (network and USB)
  and any IDN (ILDA Digital Network) laser. Phosphor finds them by itself.
- **Laser Designer** (Designer area › Lasers): make your own looks from circles, lines, polygons, stars, waves,
  Lissajous figures, spirals and beams. Spin them, draw them on, run rainbows along them, move them with LFOs and
  the music. The canvas draws the look the way the laser will, within the laser's points a second.
- Words as laser looks: type text (several lines too) in six single-stroke styles (Simple, Bold, Serif, Script,
  Italic, Gothic), the kind of letters lasers draw cleanly.
- Laser show files (.ild, ILDA) as part of a look: they play at their own speed, placed, sized, spun and drawn on
  like any shape, mixed with your own shapes and words.
- Video trace: any layer, the whole mix, or an image file, traced into laser outlines in the picture's colors.
  Bright shapes on dark work best: a silhouette, a logo, a camera with Remove background.
- Drawing shapes: click on the Laser Designer's canvas to draw a line, drag its corners to adjust it.
- A transform box round the picked laser shape: drag its corners to size it, the knob to turn it, the middle to move
  it; Fill area sizes it to fill the laser's area.
- Laser looks on the Timeline: each projector gets a lane of looks (Timeline › + Laser look adds one at the
  playhead); drag a look to move when it starts, right-click for another look.
- Laser looks in the clip grid: a row per laser under the layers, a look in each cell (right-click to place one);
  click a cell to switch the laser to it, and launching a column switches the lasers along with the video.
- Laser looks on the Control Surface: Add › Laser look buttons makes a button per look (lit while it shows), and
  switching a laser's look is a control like any other (MIDI, OSC /phosphor/laser/<laser>/look/<look>, events).
- Laser cues: a cue remembers each laser's look and brightness and the lasers' master; going to it switches the
  looks and glides the brightness (it never arms the lasers). Each cue shows its look, and you can change it there.
- Laser shape colors as sliders (red, green, blue and a hue sweep), so color can be keyed on the timeline, cued or
  mapped like any other setting.
- Onion skin: a picture shown faintly behind the Laser Designer's canvas, to trace over by hand or line shapes up
  with (the laser never shows it).
- Laser zones: split a projector's area into zones, each showing its own look with its own brightness, placed by
  dragging its corners (straighten a wall or screen seen at an angle). Dark areas: parts of the area the beam never
  lights, whatever is drawn (a balcony, a doorway).
- A test pattern per projector for lining lasers up (in each zone when it has zones): the edge of its area, a circle, a cross, an arrow pointing up
  and a corner in each color to check flips and color balance.
- When a look has more lines than a laser can draw in one frame, the shortest are left out (the Designer says how
  many) instead of the laser slowing down.
- Each projector has its look, brightness, size, position, rotation, flips and color balance.
- Safety first: lasers light up only while armed, every project opens with them off, Blackout and closing Phosphor
  turn them off, and each projector has a floor (nothing drawn below it, to keep beams off the audience).
- Laser brightness and every shape's settings can be mapped to MIDI, OSC, cues and AI assistants.

**AI assistants**
- AI apps that speak MCP can control Phosphor: list its controls, set them, press buttons (clips, cues, Blackout)
  and look at the output. MIDI / OSC panel › AI assistants › Copy MCP settings.

**Designer** (a new area, ⌘4)
- Build a comp as boxes wired together: pictures, effects, mixes and outputs, each showing its live picture.
- Number boxes (LFO, sound, beat, random, steps, knob) drive any setting; numbers from the weather, the ISS,
  earthquakes, a web address, a timer, the clock or a table file.
- Boxes inside boxes, saved by name and used again; Undo; select several and wrap them in a box.
- Points: shapes, pictures and 3D models as points in space, moved, turned into particles and drawn as dots,
  lines or a mesh with a camera and lights.

**Opening other apps' shows**
- MadMapper projects (.mad): outputs, slices, groups, masks.
- VDMX projects: layers and their effects.
- Resolume compositions: layers, effects, generators and the Advanced Output (screens, slices and masks).

**Show**
- Blackout: every output fades to black and back (top bar, mappable, OSC).
- IN / OUT activity lights in the status line; click one to open its panel.
- Live from the internet: NASA and ISS views, rocket pads, a volcano cam, and any YouTube or Twitch live page.
- NDI sound as the audio input. G-Drop music visualizers as layers. A 360 View effect for panoramas and 360 video.
- Online: LottieFiles animations and the Cleveland Museum of Art's open collection.
- Layer cards show the playhead and speed; a clip can keep its own speed and loop.
- Text size and outline, fade settings and mixer settings can be mapped and keyed on the timeline.
- Mapping clashes are pointed out (one knob moving several things, two inputs fighting over one control).

**Control Surface designer and phones**
- Right-click an empty spot on the Control Surface to add a button, fader, pad or any other widget right there;
  right-click a widget for Edit, Duplicate, Copy, Bring to front, Send to back and Delete. Paste a copied widget on
  another page or in another project (right-click an empty spot › Paste).
- Snap on or off (the magnet next to Add): on, widgets land on whole grid cells; off, anywhere, to a quarter of a
  cell. Delete removes the selected widget, the arrow keys nudge it (Shift = a whole cell), Cmd+D duplicates,
  Cmd+C / Cmd+V copy and paste.
- MIDI / OSC panel › **Phone or tablet**: the three steps to run Phosphor from TouchOSC (or any OSC app): this
  Mac's address and ports to type into the app, the layout sent to the phone by scanning a QR code (Get it on the
  phone; the phone downloads it from the session), or saved as a file, and a line that says which devices are
  sending right now.
- Menus with a field, a slider or a switch in them (Saved, View, Changes, Render, Brightness, the Rename fields on
  tabs, outputs and pages, and twenty more) stay open while you use them. Clicking the name field in a Saved menu
  used to close the menu.
- Several widgets at once: Shift-click (or Cmd-click) adds one to the selection, dragging a band on empty space
  selects everything it touches, Cmd+A selects the page, Escape selects nothing. Selected widgets drag, nudge,
  duplicate, copy, delete and go to the front or back together. **Arrange** (toolbar, right-click, and the side
  panel) lines them up by any edge or center, spreads them out evenly, or gives them the same width, height or
  size. A widget's exact X, Y, width and height can be typed in its editor.
- **Lock** a widget (right-click › Lock, the Lock switch in its editor, or Cmd+L): it stays where it is through
  drags, nudges and Arrange until you unlock it. A small padlock shows in its corner: click it to unlock.
- The tab of the panel you're in has a soft wash of its color under the words instead of a solid fill, and open
  tabs no longer have an outline. Rolling over a closed tab lights it with a wash of its color.

**Patches (node editor)**
- Switch a block off: right-click › Switch off. Its first input passes straight through, as if the block weren't
  there (its title reads "· off"); Turn on brings it back with its settings. A switched-off block takes no
  parameters.
- Put a block on a wire: right-click a wire (it lights up under the pointer) and pick a block; it lands between the
  two, wired in. Unplug is there too.
- Select several blocks by dragging a band over the empty canvas (Shift keeps what was selected); Delete or
  Backspace removes them, Cmd+D duplicates them, Cmd+A selects every block. Middle-drag or scroll moves around.
- Tidy (in the zoom bar) lays the blocks out left to right, sources first, nothing overlapping, and fits them in view.
- Find a block: the add menu (right-click the canvas) starts with a search box; type a word from its name or what it
  does, Enter adds the first match.
- Look at any block: right-click › Look at this box, and the picture shows what that block makes (an eye in its
  title and a "Showing …" button above the canvas) until you show the Output again. Escape clears the selection.
- Copy and paste blocks: Cmd+C copies the selected blocks with the wires among them, Cmd+V pastes them at the
  pointer, in the same patch or another one.
- Undo and redo in the patch editor: Cmd+Z and Shift+Cmd+Z (or the arrows in the zoom bar) step back and forward
  through every change; the arrow keys nudge the selected blocks (Shift: ten points); right-click › Reset settings
  puts a block's settings back to their starting values.
- Notes: right-click the canvas › Note puts a box of words on it (what this part does, what to try); it's saved
  with the patch and wired to nothing. Cmd+D now duplicates a selection with the wires among it.
- Drag a wire out of a block and let go on empty canvas: the add menu opens there, and the block you pick
  arrives already wired from it (a number goes into the new block's first setting).
- Space over the empty canvas opens the add menu at the pointer, like a right-click.
- Fourteen new blocks: Plasma and Dots (pictures); Levels, Vignette, Scanlines, Color split, Color cycle and
  Strobe (color); Polar, Shake and Glitch slices (warp); Zoom blur; Wipe and Chroma key (mix two).
- Numbers: a new group of blocks that make a number instead of a picture: Value (one knob for several settings),
  LFO, Pulse, Ramp (0 to 1 across the picture), Noise number and Brightness of (a picture's light as a number).
  Every setting of every block has a small dot beside it: wire a number block into it and the setting follows
  the number, per frame and per pixel (an LFO on Hue shift, a Ramp on Pixelate's size, one picture's brightness
  on another's blur…). A setting that follows a number takes no parameter.
- Five more ready-made patches in Shader Editor › + Patch: Neon Edges, Glitch TV, Tunnel Trails and Pulse Dots
  (the last two are generators) and Numbers at Work (an LFO, a Ramp and a Pulse driving settings). Open one and
  change any block. The help above the canvas says what the editor can do now.

**Designer**
- Tidy (in the Designer canvas's zoom bar) lays its boxes out left to right by their wiring, nothing overlapping.

**Effects panel**
- Right-click an effect for **Send to**: the selected layer, any layer, group or comp, the clip picked in the grid,
  a media file, or MASTER. A media file keeps the effect and brings it wherever the file plays. Right-click a
  source for **Use on**: the selected layer, any layer, a new layer or the picked clip. Each opens the Inspector on
  where it went, with the tile's settings if you set it up first.

**Fixes**
- Windows: an output window (on a projector, say) no longer freezes while you work in the main window. It used to
  update only after you clicked on it, so you couldn't watch a mapping change on the projector as you made it.

**Design system**
- docs/DESIGN.md names the look ("Phosphor CRT": blue-black charcoal, one lit accent, six kind hues, square
  sliders) and sets the rules for fonts, colors, spacing, every control, dark and light, and what never to do.
  The tests hold the code to it: no raw egui sliders, radio rows or drop-downs in panels, and no new hand-picked
  colors. The convert window's format list and five drop-downs (Stream size, Online, Output resolution, Layer
  source, Session page) moved onto the kit.
- Colors have names now: record, danger, mapped, favorite, mask, handle, the black behind pictures and the
  quiet grays come from one place, so the light side looks right everywhere (borders, placeholders and labels
  used to stay dark-gray whatever the brightness).
- The patch editor follows the brightness too (its canvas and blocks were always dark), blocks no longer draw over
  the preview column next to the canvas, the ready-made patches open laid out with nothing overlapping, and the
  editor's help sits in its heading row.

**Interface**
- Phosphor is now called **Phosphor VJ** (menu bar, window title, installers). Your projects, settings, mappings and
  permissions carry on as before, and other apps still find its Syphon, Spout and NDI picture as "Phosphor".
- Zoom on the Designer and Patches canvases: pinch or Cmd-scroll, the −/+ buttons, the zoom (click: full size),
  and Fit (every box in view).
- Designer boxes are as tall as their settings (a Timer's or Event's last switch no longer hangs below the box).
- Designer Event boxes can send OSC / MIDI / an Arduino pin out as well as (or instead of) setting a control.
- The section you're in and the panel you last clicked show in their color; a tab's close X takes its color too
  (black on the tab you're in).
- Surprise moved from the top bar to the Quick menu and the Layers panel.
- The top bar, effect lists, slice groups and the mixer no longer run out of room, in any language.
- Fixes to translations (status lines that were half English).
- The browser version shows a loading screen with a progress bar while it opens, instead of a black window.
- Empty panels always say what to do next (Inspector with nothing selected, the Designer, an empty clip grid, Control
  Surface, mappings…), even with help shown as (i) icons.
- Panel tabs share the tab bar fairly: a long name no longer pushes the last tab off the edge.
- The preview's size and frame rate sit on the picture's corner, not the panel's.
- A cue's layer count moved into its Changes button (it was cut to "…" at the end of the row).
- Opening a project leaves nothing of the previous one behind: Undo no longer brings the old project back, and the
  old project's selection, waiting clip triggers, current cue and Designer undo steps are cleared.
- Text boxes that edit a list (OSC "also on ports", a Choices widget's names) follow the value when it changes
  elsewhere (another project opens) instead of showing the old text.
- Settings no longer keep entries from renamed or retired settings.
- The Laser Designer's transform box stays inside its canvas (a turned shape's handles drew over the shape list).
- Effects Explorer: each tile keeps one still and never redraws on its own; only the tile under the mouse and the
  one you picked animate. (The stills are taken again once when the picture they're made from changes: another
  layer selected, a clip launched on it.) Click a tile to set it up first: its controls and Mix appear above the
  tiles, the tile shows what you set, and the buttons say where it goes: **Add to layer: <name>** (the selected
  layer), **Add to clip: <name>** (the clip picked in the grid: the effect belongs to that clip and comes back
  whenever it plays) or **Add to MASTER**; the Inspector opens on it so you can bring its Mix in gradually (add it at
  Mix 0% to start switched off). Double-click or a drag onto a layer / MASTER also carries the settings (sources
  too). Reset puts the defaults back.
- Effects Explorer: drag a tile onto a clip in the grid. An effect joins that clip's own effects (the cell lights up
  as you hold it over one with something in it); a source becomes the clip, with the settings you picked. The
  Inspector opens on the clip and scrolls to its effects (the same after Add to clip), so the new effect's Mix is
  right there. An effect added to a clip that isn't playing arrives at the Mix you set (it used to be left at 0%
  with Launch › Fade on, the fade never reaching it).
- Labeled settings line up: rows that began with a bare word (When pressed, Shape, Blend, Shows, Destination,
  Format, Size, Audio, Camera, Lights, Tiles, Fade in, Each turn, Cells across, Line, Bars, Sound from, Order,
  Stream key, RTMP / SRT / WHIP URL, Token, File, Address, Password, Universe, Color, Attached to, Picture, Fade,
  Surface page, Send OSC, Plays on, Shift notes…) put the label in the same column as every other setting in
  their panel.
- The last help icons that sat alone under a row now ride in it: Stream & Record (beside Movie sound; the
  stream key field leaves room for the Secure toggle), Output's All output windows, Session's Follow another
  Phosphor and viewers' audio, the MASTER Inspector, the Mapping panel (beside Identify), a moving head's motion
  row, the Timeline's Render button, Online's mood buttons, the phone layout step, AI assistants and the Cues
  settings, and the Lasers panel (the safety note beside Arm lasers, the controller note beside + Projector, the
  Designer's beside its title) and the Mapping Studio's canvas help (beside Edit on output); the Audio panel's two
  notes are one. An empty cue list says what to do in words.
- Pick-one rows are the same buttons everywhere: the clip row menu's Autopilot (and its When the clip ends /
  After choice) and an output's Test pattern menu use the segmented buttons the rest of the app uses instead of
  round radio buttons; the Test pattern help sits in its title row.
- Headings keep their help beside them: a section's help (i) now sits at the end of its title row instead of on
  a row of its own, in the clip row menu (MIDI notes, Plays on, Autopilot), the Network panel (Session, Phone /
  tablet remote, Audience play), the MIDI / OSC panel's Phone or tablet, Online's Start a show, Media's Follow an
  account, a controller's On the way in, the Mapping panel's slices selected, and a Control Surface widget's axis.
  Same for the Mapping panel's Corners by number section and the cue Group menu (the (i) beside the name field).
- Inspector, layer groups and comps: the help (i) sits at the end of the name row instead of on a row of its own;
  Blend and a comp's In the master are label rows like the other settings.
- Inspector, movie layers: the Playback rows Section, Jump and Scratch (and a layer's Sound device and Plays on) are
  label rows like Fade style and Frame rate, so their labels line up down the panel; the loop beats menu reads
  Beats and the In / Out / Beats row fits beside its label.
- Inspector, movie and picture layers: the file row shows the file's name beside the Show in Finder button (the
  whole path on hover; right-click copies either) instead of a path cut short on a row of its own. The play
  direction buttons read Forward · Reverse · Ping-pong · Random and fit one row.
- Inspector: Surprise · Shuffle · React · Fill fit on one row (the last one read "Fill clips" and wrapped onto a row
  of its own); Fade style is a label row like Moves and Frame rate, with its menu sized to the column so its help
  stays beside it.
- Inspector, text layers: the words come first, then font / color / alignment and the size bars; Live text (clock,
  countdown, headlines…) and Parts are folded under one line, open only while in use. A plain text layer's whole
  Inspector now fits on screen. The duplicate "Text" title is gone.
- Two more rows that held nothing but a help icon are gone: the Effects Explorer's "how the tiles work" (i) sits at
  the end of the Previews row when nothing is picked, and an empty effects list's (i) sits in its Effects row.
- Presets, Live data and the Inspector's Mixer section: the help (i) sits in the section's title instead of on a
  row of its own under it. Media panel: "Plays on" and its layer list are one drop-down on one row.
- Phone remote and Audience play as a home-screen app: on the phone, Share › Add to Home Screen (iPhone / iPad) or
  the browser menu's Add to Home screen (Android) now keeps the page as an app with Phosphor's icon that opens full
  screen, with no browser bar. (The Network panel's help says so.)
- Effects Explorer: three near-empty rows are gone. The picked effect's help (i) and its Reset (shown only once
  something is changed) sit in the name row, and the "ISF: N imported · FFGL: no plugins" line only appears while
  ISF is still importing or a plugin can't be used (the counts are in the category menu's tooltip, and "Open the
  FFGL folder" is at the bottom of that menu on the Mac).
- Effects Explorer: the rows of category pills are gone: one "All categories" menu beside Effects / Sources holds
  Favorites, Hidden and the categories, so the tiles start higher. A long layer or clip name on the Add buttons is
  cut short with an ellipsis instead of running the button off the panel.
- Effects Explorer: the settings you make on a picked tile now come along every way the effect is added: a tile
  dropped on the Inspector's effects list and the + list in the Inspector used to add it with its defaults.
- Clips: the column buttons (▷ 1–6) are only lit for columns that have a clip in them; a narrow slider (Speed and
  Volume on a layer's card) shows its value alone instead of a cut-off name (the name is in its tooltip); the clip
  switch reads "Keep speed, loop and direction" so it fits the Inspector.
- Inspector: the clip picked in the grid shows its own effects even while another clip is playing ("Clip effects:
  <name> (when it plays)"), so what you add to a clip is always there to see and edit; they come in when it plays.
- Mac download: the app now opens when the zip is unpacked with another tool than Finder (The Unarchiver, Keka and
  the like). Those tools used to leave hidden "._" files inside the app, and macOS then refused to open it.

## 0.4.0 (2026-10-27)

Phosphor speaks eight languages now, maps like MadMapper, and lets you build your own control panels.

**Languages**
- English, Español, Deutsch, Français, Italiano, Português (Brasil), Japanese and Simplified Chinese: pick one in the
  brightness (sun) menu › Language. "Automatic" follows your computer's language. Japanese and Chinese use the
  fonts already on your Mac or PC.

**Mapping (Outputs)**
- **Layouts:** whole arrangements of slices and masks per output. Click one to fade to it; map them to pads, keys or OSC.
- **Groups** of slices and masks with their own on/off and opacity; masks can be grouped and faded too.
- Show a camera, screen, Syphon or NDI input on any slice.
- A Photoshop-style transform box for slices and masks (sides stretch, corners scale, the knob turns).
- Slices and masks animate: position, scale, rotation and soft edges, mappable and on the timeline and in cues.
- Every opacity slider in the Studio has an on/off switch that hides the thing without moving the slider.

**Your own panels**
- View › New Panel: buttons, faders and pads wired to anything and to OSC, docked or floating.
- Panel browser (View › Panel Browser…): every panel at a glance; show, close or bring back any of them.
- LFOs and modulators have their own place in the Show layout.

**Effects**
- Effects follow clips and media files: a clip's own effects come back whenever it plays, on any layer.
- Drag an effect from the Effects panel onto any effect list in the Inspector; panels scroll while you drag.
- ISF effects sorted into the Effects panel's categories; previews fixed (each tile shows its own effect, none stay black).

**Clips and media**
- Stop all, and a stop button on each layer.
- Media tiles and layers show badges when they carry effects, speed changes or trims.
- File info (right-click a media file): everything about it, copyable, and its effects to copy.
- Sort media by length, a "Plays on" picker, random clip on a layer, favorites from a clip.
- Clips from an external drive are copied to this computer the first time they play, so shows don't stall on a slow drive.
- Scratch moves only while you scratch; the playhead sits above Speed and Opacity in the Inspector.
- A new start screen for projects (File › Projects…).

**Controls**
- Every slider and button can be mapped (MIDI, OSC, keys), locked, given snap points and **limits**: drag the small
  brackets at a slider's ends to keep it from going lower or higher.
- Every menu command can be mapped too.
- MIDI controllers reconnect by themselves.

**Interface**
- Help sentences shrink to small (i) icons (hover or click to read); tooltips can be turned off.
- "Saved" and other news show in the status bar instead of over the panels.
- Preview before live: a layer you're preparing plays in the Inspector, then Go live fades it in.

**Reliability**
- GPU errors no longer end the show; output windows keep displays awake.
- If Phosphor ever freezes, the crash report says where, so it can be fixed.
- Many smaller fixes and speed-ups.

## 0.3.2 (2026-10-23)

A big one: the rest of the VDMX and MadMapper list, free media from the internet, and a build for older Intel Macs.

**Start with no media of your own** (Library › Online)
- **Search free libraries** for videos, pictures, icons, textures, fonts, music, MilkDrop visualizers and ISF shaders:
  NASA, Wikimedia Commons, the Internet Archive, Openverse, the Art Institute of Chicago, Iconify, Poly Haven, Google
  Fonts, netlabel music and isf.video. Click to bring one in; "Paid work OK" hides non-commercial licenses.
- **Credits** stay with each file in the project; copy them all from the Credits list.
- **Start a show:** one click builds three layers of clips for a mood (Space, Nature, Retro, Club, Gallery).
- **Live data:** weather anywhere, the space station and earthquakes as modulators; news headlines and a clock in any
  city on text layers.
- **Real lights by name** (LED / DMX › A real light…): pick your light and its DMX mode from the Open Fixture Library.

**New kinds of media**
- MilkDrop presets (.milk) as layers that move to the music; Lottie animations; laser shows (ILDA .ild); SVG drawings.
- Stream Deck keys and dials as controllers, showing what each key does.
- USB DMX (Enttec Pro and Open DMX cables) and Arduino boards (Firmata) as inputs and outputs.

**Shows and timing**
- **Timeline** with keys for any control, markers, events, a sound track and Record; render a show to a movie
  offline, frame by frame.
- Cues: choose what a cue changes, groups, schedules (on open, when idle, from a calendar).
- MIDI clock, MIDI timecode and LTC out.

**Mapping and outputs**
- Soft edges worked out from overlapping slices, split one picture across several screens, mirror outputs, a
  background picture behind slices, smooth edges.
- Mesh warp handles, input mesh, slices from dropped files and drawn lines, mapping export as SVG, PNG and PDF.
- 3D model slices: light, edges, shadows and picture wrapping.
- LED scanner: blink the lights while a camera watches and each light is placed where it was seen. Ring and curve
  fixtures, a video wall template, patch lists from CSV, record and play back DMX.

**Sound**
- Hear this Mac's sound (all apps) without a loopback driver; play-through; EQ on movie sound; each layer on its own
  output channels or sound device; NDI sends sound too; sound band modulators (kick, snare, voice).

**Looks and effects**
- Your own blend modes; blend mode per effect; Hide Face, Blur Background, Color Match and Palette effects; the
  Particles generator; deep color (16 bits a channel); hold the eye button to compare without an effect.
- Text layers in parts (lyrics, scripts), with ready-made movement, live clock / countdown / stopwatch.

**Control**
- Control Surface: Choices, Text field, Multi-slider and Computed value widgets; import TouchOSC layouts.
- Clip pad lights for Launchpad and APC mini; mappings that work only while their control is on screen; OSC Query
  client; send any control's value out over OSC or MIDI.

**Everyday**
- File › Merge Project and New from Template; edit several layers or clips at once; Lock Panels; interface accent
  color; eyedropper; save a picture of any layer.
- The top bar's buttons sit in the middle of the bar; thumbnails keep their shape.

**Older Macs:** a separate download, **Phosphor-mac-intel.zip**, for Intel Macs on macOS 10.15 Catalina or later.
It's the same app without screen and window capture or hearing the Mac's sound (they need newer macOS); hand and
body tracking need macOS 11 and Remove Background macOS 12. The main download stays Apple Silicon, macOS 13+.

## 0.3.1 (2026-10-22)

More from the VDMX and MadMapper list.

- **Shaders reload when you save them:** edit an ISF file in any editor and Phosphor picks up the change in a couple
  of seconds.
- **8 color looks built in** (Warm, Cool, Teal and Orange, Bleach Bypass, Mono Contrast, Cross Process, Faded Film,
  Night), and **LUT Split**: one look in the shadows and another in the highlights (or left / right, center / edges).
- **More picture files:** Photoshop (PSD), HEIC, EXR, HDR, TGA and QOI. BMP and TIFF now open too (they were offered but
  didn't load).
- **Backups:** every save keeps the previous version in a "Backups" folder next to the project (the last 10).
  File › Autosave saves a changed project every 5 minutes.
- **Cues:** a Random button, a countdown to the next cue that fires by itself, and Save / Read CSV for names and timings.
- **Sliders can be limited** to part of their range (right-click › Limits): a controller then covers just that part.
- **Color swatches:** save colors and reuse them on text and on shader color settings.
- **Index steps:** a step sequencer track can pick one of a few choices per step (a clip, a blend mode…).
- **DMX monitor** in the LED / DMX panel: see the values going out.
- **Permissions** in the Devices panel: camera, microphone and screen recording at a glance.
- **Graphics card** choice on machines with more than one (Output panel).
- Mapping Studio: save sets of slices to show on their own.

## 0.3.0 (2026-10-22)

The first batch of what VDMX and MadMapper have that Phosphor didn't.

**Playback**
- **Random frames:** a new play direction that jumps all over the clip (between its in and out points).
- **Black at end:** with Loop off, a movie can go to black when it ends instead of holding its last frame.
- **Jump back / forward** buttons in Playback, by a number of beats or seconds; MIDI, OSC and keys can press them.
- **1:1 pixels:** a layer can show its picture at its own size (no scaling), next to Fit, Fill and Stretch.
- **Reload** a movie or picture after changing it in another app (media right-click, or the button in Playback).
- Playback shows more about a file: frame rate, bit rate, pixel format, color space, sound. Media tiles say how
  many layers and clips use each file.

**Mixing**
- **13 more blend modes:** Soft, Hard, Vivid, Linear and Pin Light, Hard Mix, Color Burn and Dodge, Divide, Hue,
  Saturation, Color, Luminosity.
- **Crossfader curves:** both full in the middle (as before), smooth (no dip), straight, or a cut.

**Outputs**
- **Freeze** an output to hold its picture while you change things behind it (also one mappable control for all).
- **Flip** an output left-right or top-bottom (rear projection, upside-down projectors).
- **Delay** an output by up to 10 frames, to line it up with a slower projector or LED processor.
- **Snapshot** of one output, as the projector gets it.
- Mapping Studio: **Match the picture's shape** squares a slice up to its picture's proportions.

**Controllers**
- **Endless knobs** (relative MIDI) and a **dead band** for jittery faders.
- More value effects on mappings: **threshold** (a fader as a switch), **limit**, **repeat**, **jitter**, **fall**
  (peak hold) and a **drawn curve**.
- Soft takeover can **glide** the value to the fader instead of waiting, and the pickup distance can be set.
- **Several OSC ports**, and **wildcard OSC addresses** on mappings (`/deck/*/level`, `/btn/[1-4]`).
- **Copy and paste** a control's mappings (and a slider's motion) onto another control.
- Each mapping in the list has a button that **shows its control** (selects its layer and opens the panel).

**Elsewhere**
- **Notes** panel, saved with the project.
- Search in the layer source menu; **hide** effects and sources you never use from the lists.
- More imported shaders convert: functions that take a picture, `textureLod`, and shaders with a variable named `u`.

## 0.2.99 (2026-10-21)

- **53 new effects** hand-picked from Jared Bruni's lostjared collection: tunnels, kaleidoscopes, mirrors, spirals,
  stained glass, neon lattices. Several move with the music. Find them under "lostjared" in Effects.
- Imported ISF shaders that use `textureGrad` now load.

## 0.2.98 (2026-10-21)

- **Hap R:** record and convert to Hap R, Hap's best quality (better color than Hap Q, and it keeps
  transparency). Hap R movies from other apps now play too.

## 0.2.97 (2026-10-21)

- **Mapped controls stand out:** any slider, button or clip cell mapped to MIDI, OSC or a key now has a gold outline
  and tint (it was a tiny dot), so you can see at a glance what's mapped.
- **Stereo sound for shaders:** audio-reactive shaders now get left and right separately (the ISF way: one row per
  channel), so XY oscilloscopes and stereo visualizers work. New: **Curve Ink Scope** (px-stream by darosh), an XY
  scope that draws left against right. The waveform shaders see is now the newest ~11 ms in a row, as other ISF
  hosts give it.
- **Particles:** MadMapper's **Transform Particles** effect now works (shaders that draw their picture many times).

## 0.2.96 (2026-10-21)

- **Runs on macOS 13 Ventura** (was 14 and newer).
- **Windows installer:** `Phosphor-windows-setup.exe` installs Phosphor with a Start menu shortcut, opens `.phosphor`
  projects with a double-click, and uninstalls cleanly. The zip is still there for people who prefer it.
- **Raspberry Pi 5 / Linux ARM (preview):** `Phosphor-linux-arm64.tar.gz`. Use it as a player that follows a Mac's
  show (Session › Follow another Phosphor › Every time Phosphor starts). See its README.
- **Masters:** an output can show a whole comp as its picture (Outputs › Shows), so each output can have its own mix.
- **One Inspector:** it now shows whatever you selected last, a layer, a clip, a mapping slice or a Control Surface
  widget, with a switch on top.
- **Crash reports sent by themselves (optional):** Report a Bug › "Send crash reports by themselves". Off unless you
  turn it on; available once the crash server is set up.
- More older ISF shaders load (ones using words like `sample` or `filter` as names), and a new audio visualizer,
  Glitch Wave (px-stream by darosh).

## 0.2.95 (2026-10-21)

- **ProRes plays far more lightly:** ProRes 422 now goes straight from the Mac's video decoder to the graphics card
  (about half the CPU), and **ProRes 4444 with transparency** is decoded by the Mac's hardware too: four 1080p layers
  went from nearly five CPU cores to under half of one, with truer colors.
- **Record and convert to Hap Q and Hap Q Alpha:** much better color than Hap (smooth gradients, skin, logos), still
  decoded by the graphics card.
- **More MadMapper Surface FX work:** Extend, Vertex Noise and the FX template now load (their settings live in
  the vertex part, which also moves the picture).
- **Fixed:** Hap Q Alpha clips had dark fringes on their soft edges.

## 0.2.94 (2026-10-21)

- **Library › Inputs:** every camera, capture card, screen, window, Syphon and NDI source in one list, plus a stream
  address. Drag one onto a layer or a clip cell, or put it on the selected layer or a new one.
- **Drag onto a slice:** in the Mapping Studio, drop a media file, a live input or a layer on a slice to show it there.
- **The Inspector shows the clip you click:** name, how a press plays it, MIDI mapping, sound, its own settings.
- **Moving heads: extra channels** (gobo, prism, zoom, strobe…), each a control you can map and modulate.
- **Fixed:** dragging media onto a layer card did nothing; some sliders were hidden off the edge (a moving head's
  tilt and dimmer, the 3D-model mapping sliders, LED gamma).

## 0.2.93 (2026-10-21)

- **Curved slice edges:** turn on Curved edges on a slice and drag the two handles on each edge to bend it onto
  round tables, arches and curved screens; the picture follows. Works with Mesh warp too.
- **Movie sound in streams and recordings:** Stream & Record › Movie sound puts the sound of the movies playing into
  your stream or recording, in sync with the picture, mixed with your mic or interface if you pick one too.
- **Choose where movie sound plays:** Audio › Plays on (headphones, an interface, a loopback…). Remembered.
- **Step tracks fire clips:** a gate step track can play clips, fire columns or switch any control on each lit step,
  a clip sequencer on the beat.
- **Lights are controls:** a moving head's pan, tilt, dimmer and movement size, and any light's brightness, can be
  learned to MIDI, modulated, locked, put on the Control Surface, and set over OSC.

## 0.2.92 (2026-10-21)

- **Describe a shader (AI):** in the Shader Editor, Describe it… — say what it should look like and the AI writes it
  (a new effect or source, or a change to the open shader), with sliders for its settings. Shaders that don't compile
  are fixed automatically. Needs your own Anthropic API key, kept in the macOS Keychain.

- **Phosphor keeps itself up to date.** It checks for a new version as soon as it opens (and every hour), downloads
  and installs it in the background, and then asks to relaunch. Choose Later and the new version opens next time.
  Turn it off in Help › Check for Updates (Install updates by themselves).
- **From a link:** Media › From a link… brings in the video or GIF from a post on X, Instagram, TikTok, YouTube,
  Vimeo and more: download it into the media bin (a clip that loops and works offline) or play it live from the
  link. Instagram may need "Sign-in from <your browser>". Needs yt-dlp (free; the window says how to get it).
  GIFs stay GIFs: a direct GIF link is saved as is, a site's GIF is preferred over its MP4, and GIF/picture posts
  (Tumblr, Imgur…) come in through gallery-dl when it's installed. (X and Instagram only have MP4s.)
- **FFGL mixer plugins (Mac).** Mixer plugins (the kind Resolume uses to blend layers) now work: Inspector ›
  **Mixer plugin** picks one for a layer, and it blends that layer onto the layers below instead of its blend
  mode. The layer's opacity goes to the mixer's Opacity setting, like in Resolume, and its other settings are
  right there.
- **Where a layer's picture comes from.** The Inspector now says it at the top: generated (and by what), a movie
  or picture file (its full path, a Show in Finder button, and a warning if the file is missing), a camera,
  screen, Syphon, NDI or stream, another layer, or text; and which clip slot triggered it.
- **New example patch:** Shader Editor › Patch › "Example: kaleidoscope glow with trails".
- **The Session picture is live (WebRTC).** People watching your output in a browser on the network now get
  it over WebRTC (H.264): sub-second instead of the old JPEG stream, and much less network traffic. Browsers that
  can't do it still get the old picture.
- **A file straight on a slice.** A mapping slice's "Shows" list has **A file…**: pick a picture or movie and
  that slice plays it on its own, without it appearing in the mix.

- **Sharp sliders.** Every slider, meter, progress bar, video scrub bar and step-sequencer bar now has square corners, and the last few plain sliders (crossfader, interface
  brightness, stream bitrate, media tile size, layer window width) are the same slider as everywhere else: name
  and value inside, double-click to reset, right-click for an exact value. The crossfader's right-click also
  maps it.
- **Player mode.** While following another Phosphor, "Every time Phosphor starts (a player)" makes this Mac
  follow that leader at every launch: with start-at-login and outputs-on-their-screens it comes back by itself.
- The patch canvas no longer draws under the Shader Editor's preview, and a comp's picture shows in the Inspector.

## 0.2.90 (2026-10-21)

- **Follow another Phosphor.** Network › Follow another Phosphor: type the address of a Phosphor running a
  Session, and this one plays its show in sync (project, beat, clips, fades, movie positions) on its own outputs
  and mapping. Use it for several machines or projectors in one show. The media must be at the same place on
  each Mac.
- **Audience play: limits per control and per player.** In the Control Surface editor each control has
  **Guests can use it** (off hides it from guests' phones) and a guest range, so guests can push a strobe only up
  to 30%, say. With several players at once, each place can have its own page (Network › Audience play). The
  limits are checked on the Mac, not just on the phone.

## 0.2.89 (2026-10-21)

- **Clips start the moment you trigger them.** Movies now open in the background instead of holding up the app,
  and the next few movie clips in the bank on screen are kept open, paused on their first frame. A triggered clip
  shows on the very next frame instead of about a tenth of a second later, which matters on beat-quantised cuts.
  **Preload** in the launch bar turns it off.
- **Patches and your own shaders keep their settings when you edit them.** Layers already using one keep each
  setting, its modulation and its MIDI/OSC mapping by name, even when blocks are added or removed.
- **Scan the stage with a camera.** In the Mapping Studio, **Stage photo › Scan the stage with a camera…**: the
  projector shows black, white and striped pictures while a camera watches, and Phosphor draws the stage as the
  projector sees it. That becomes the output's stage photo, so you can draw slices straight onto the real objects
  (MadMapper's spatial scanner). Any layer showing a camera works; it can stay hidden. "The output itself" runs a
  test without a camera.
- **Comps: canvases of their own.** **+ Comp** (above Clips, Layers and the Mixer) makes another comp. A comp has
  its own layers, its own size, its own effects, opacity and blend, and the master mixes the comps in order.
  - The tabs pick which comp the Clips, Layers and Mixer panels show. Right-click a tab to rename it, open its
    settings, preview it in a window, change the order or delete it (its layers move to the first comp).
  - In the Inspector a comp can have its own size (fit, fill or stretch into the master), its own effects, and
    can stay out of the master mix to go only to outputs of its own (the screen button, as for layers).
  - A layer can show a comp (source: Feed › Comp), a mapping slice can show a comp, and a layer's right-click
    menu has **Move to comp**.
  - Comps share one tempo. Surprise acts on the comp you have open; column triggers (keys 1–9, mapped buttons)
    fire every comp, so a controller does the same whichever comp is on screen. Solo works inside a comp.
  - Projects from earlier versions open as one comp, "Main", and look the same.
- **FFGL plugins (Mac).** Phosphor now loads FFGL effect and source plugins, the kind Resolume and VDMX use.
  It looks in ~/Library/Graphics/FreeFrame Plug-Ins, /Library/Graphics/FreeFrame Plug-Ins, Resolume's Extra
  Effects folders and Phosphor's own FFGL folder (right-click "FFGL: …" under the Effects list to open it).
  Plugins show in Effects and Sources under **FFGL**, and their settings work like any other: MIDI, modulation,
  cues. Each new plugin is tried out in a separate process first, so a broken one can't take Phosphor down when
  it loads. A slow plugin updates less often instead of slowing the show. Not yet: plugins that mix two pictures,
  text and file settings, and Windows.
- Fixed a crash in development builds when showing hardware-decoded video.

## 0.2.88 (2026-10-21)

- **Patches: build an effect from blocks, no code.** In the Shader Editor, **+ Patch** opens a canvas: right-click
  to add blocks (pictures like noise, rings and stripes; color; warps like kaleidoscope, ripple and swirl; blur,
  glow and edges; ways to mix two pictures; and **Last frame** for trails), then drag from one block's dot to the
  next to wire them. The result is a normal effect or generator: it shows in the Effects list, and every block
  slider becomes one of its settings, so you can map it to MIDI and modulate it. **Code** shows the shader the
  blocks make, and **Turn into code** carries on from there by hand.
- Your own shaders can now use extra passes and trails (`@pass` and `@feedback`) together.

## 0.2.87 (2026-10-21)

- **Fix:** 0.2.86 froze when the Mapping Studio opened. Fixed, and every release now opens each panel once
  before it ships.

## 0.2.86 (2026-10-21)

- **Fixes:**
  - a mapping with Delay dropped most fader moves while soft takeover was on;
  - "Only selected" in the Mapping Studio now ends when you leave the Studio, and selecting a mask no longer
    blacks the output;
  - image sequences no longer count as missing media in imports;
  - the hidden "._" files macOS leaves on external drives no longer turn into a broken extra clip;
  - a daily cue doesn't fire again when the computer's clock is set back a little;
  - Remove Background does no work on Windows (where it can't cut yet) or in effect previews.
- **Several "show only inside" masks work together:** two inverted masks now show two windows of the picture.
  Before, each one blacked out the other's window and the output went black.
- **Scopes** (as in VDMX): a new Scopes panel (View › Panels, or the Outputs area) shows a waveform, RGB parade,
  vectorscope or histogram of the mix or any layer, for matching colors between cameras, clips and projectors.
  It only measures while it's on screen.

## 0.2.85 (2026-10-21)

- **Effects on one slice** (MadMapper's surface FX): select a slice in the Mapping Studio; under its settings,
  Effects › Add effect works as on a layer. The effects run on that slice's part of the picture only: pixelate one
  window of a building, invert one panel. Their settings can be mapped and modulated like any effect.
- **One look for small switches:** solo "S", the "3 fx" bypass badges, the show/hide eyes on masks and slices and the
  invert arrow in mappings now share the same two small switch styles.
- **Daily cues** (for installations): a cue can fire every day at a set time on the computer's clock ("daily"), on
  the days you pick: lights up at 18:00, off at 02:00, weekdays only.
- **Corner pin a layer** (VDMX's quad mode): Inspector › Transform › Corner pin, then drag the layer's four
  corners right on the preview (or type them). The picture stretches into them with perspective, inside the mix,
  before any output mapping. Each corner can be mapped to a knob or OSC (right-click its field › Learn).
- **Your own shaders with several passes:** in the Shader Editor, `// @pass name 0.5` lines add steps drawn before
  the main one (at a size you choose), each read by the next with `read_name(uv)`, for blurs, glows and bloom.
  New template: "Passes: soft glow".
- **Image sequences** (as in VDMX): drop a folder of numbered pictures (frame_0001.png, frame_0002.png…, as rendered
  from After Effects, Blender or TouchDesigner) and it comes in as one clip that plays at 30 frames a second, loops,
  scrubs and syncs like a movie. Watched folders and Export Show handle them too.
- **Only selected** (MadMapper's "show only selected"): a Mapping Studio switch that makes the output (and the
  projector) show only the selected slice(s) while you line them up.
- **Mask soft edge inside or outside:** with a soft edge on a mask, Fade picks where it sits: centered on the
  outline, all inside the shape, or all outside it (as in MadMapper).
- **Flip a slice's picture** (as in MadMapper): a slice's Input region has Flip left-right and Flip upside down
  (both = turned half round), for rear projection or a projector hung from the ceiling.

## 0.2.84 (2026-10-21)

- **Video tracking** (as in VDMX, Mac): Modulators › Video tracking. Pick what to watch (usually a camera layer),
  switch on Faces, Hands and/or Body, and Phosphor follows them with Apple Vision: the face's position and size, the
  index fingertip and a thumb-to-finger pinch, the hips and both wrists. Each one is a modulator ("Track Face X",
  "Track Pinch"…) that any slider can follow: right-click it › Modulate. A small picture shows what it sees, with a
  dot on each find; Smoothing takes out the jitter. Nothing runs while it's off.
- **Remove Background** (Mac): a new effect (Key) that keeps the people in a picture and drops everything else,
  using Apple Vision. Put it on a camera layer and the person stands on whatever is underneath. Edge and Softness
  tune the outline; Invert keeps the background and cuts the people out instead.
- **Projector control (PJLink)** (as in MadMapper): Mapping Studio › select an output › Projector › Add its
  projector, type its network address (and its PJLink password, if it has one). Then Switch on, Switch off, close or
  open the Shutter, or Check how it is (on, warming up, cooling down, its name). Outputs › Projectors has All on /
  All off / Shutter for every projector at once, and each of those can be mapped to a pad or key. Works with most
  Epson, Panasonic, NEC, Sony, Optoma, Christie and Barco projectors.
- **Crossfader Auto-fade** (as in VDMX): Mixer › Auto glides the crossfader to the other side over the time beside
  it (2 s to start with); press again on the way to turn back. Auto can be mapped to a pad or key.
- **DMX in from a lighting desk** (as in VDMX): Controllers › DMX in. Phosphor listens for Art-Net and sACN, and
  any channel can drive any control like a MIDI fader: right-click a slider › Learn, then move the desk's fader.
  Phosphor's own LED output is never mistaken for a desk.
- **Delay on controller mappings:** Controllers › a mapping › On the way in › + Delay: each move of that knob or
  fader lands a set time later (with Smooth, it glides there).
- **Bezier handles on mask points** (as in MadMapper): right-click a mask point › Bezier handles, then drag either
  handle to bend the outline there (the other side mirrors it).
- Masks now redraw on the output straight away when you switch Smooth or a sharp corner.

## 0.2.83 (2026-10-20)

- **Slice groups** (as in MadMapper): in the Mapping Studio, right-click slices › Group these slices (or right-click
  the canvas with several selected). Groups are saved with the project, fold open and shut, and can sit inside other
  groups. Click a group to select all its slices; its eye shows or hides them all. Right-click a group to rename it,
  move it into another group, ungroup it, or delete it with its slices. Right-click a slice › Move to group.
- **Groups are controls:** a group's on/off and opacity can be mapped to MIDI, OSC, keys or a Control Surface
  button like a single slice (right-click the group › Learn, or pick "(group)" in any target list).

## 0.2.82 (2026-10-20)

- **LUT Mix** (as in VDMX): with two or more LUTs in your LUT folder, a LUT Mix effect blends between any two of
  them: pick LUT A and LUT B by name, slide Mix between them (or put an LFO on it), Amount over the picture.
- **Effect menus show their names:** ISF effects with a menu setting (a mode, a shape, a direction) now show a
  list of named choices instead of a number slider.
- **One look for switches and choices everywhere:** the remaining tick boxes for on/off settings are now the same
  lit switches as elsewhere, and the remaining rows of pick-one buttons (view, order, timing, alignment, loop
  length, "add to slider / sweep a range") are joined segments.
- **Mapping Studio in a narrow tab:** instead of squeezing three columns over each other, it shows Slices,
  Canvas or Properties one at a time (pick at the top).

## 0.2.81 (2026-10-20)

- **Preview windows as an XY pad** (as in VDMX): switch on XY in a preview window, then click or drag on the
  picture. Two modulators, "Preview 1 X" and "Preview 1 Y", follow the pointer; any slider can follow them
  (right-click › Modulate › pick one). Handy for moving a layer or an effect's center by pointing at the picture.
- **Select several slices** (as in MadMapper): Shift-click slices on the canvas or in the list. Drag one to move
  them all, arrows nudge them all, and Properties sets on/off, lock, opacity and blend for all of them together.
- **Draw a mask by hand:** Mapping Studio › Draw mask, then drag around what to hide. It becomes a smooth mask you
  can edit point by point, invert or soften like any other.
- **Attach a mask to a slice:** a mask's Attached to setting makes it move and warp with that slice (it stays put
  if the slice is deleted).
- **Zoom to slice:** a Mapping Studio button that fills the view with the selected slice(s) for close-up work.

## 0.2.80 (2026-10-20)

Projection mapping, more like MadMapper:
- **Control slices from MIDI, OSC or a phone:** every slice's opacity and ON can be learned (right-click › Listen)
  or sent to `/phosphor/slice/<id>/opacity` and `/phosphor/slice/<id>/on`, and they can be locked like any control.
- **Cues remember the mapping:** a recorded cue now keeps every slice's on/off, opacity, corners and mesh points;
  GO glides the slices into place over the cue's fade (switch stage layouts between songs). Older cues leave the
  mapping as it is.
- **Edit a mesh line by line:** select a mesh point, then right-click the canvas to add a column or row beside it,
  or remove its column or row. The picture keeps its shape.
- **Copy a slice's look:** right-click a slice › Copy its look to another slice or every slice on the output
  (opacity, soft edges, color, blend, shape; not its place or picture).
- **Fine-tune one point:** click a corner or mesh point (or press Tab) in the Mapping Studio. Tab and Shift-Tab
  go to the next and previous point, the arrows nudge it one pixel (Shift = 10), and Properties shows its X and Y
  in pixels to type. Esc goes back to moving the whole slice.
- **Snap to other slices:** with Snap on, a dragged point lands on another slice's point when it comes within a
  few pixels (otherwise on the grid), so neighboring slices meet exactly.
- **Test patterns:** right-click an output's GRID: Grid, Test card (color bars, gray ramp and a different color in
  each corner, so a flipped projector is obvious), Color bars, White, Checkerboard, Gray ramp.
- **Stage photo:** Mapping Studio › Stage photo: a photo of the real stage taken from the projector shows behind
  the slices while you line them up (never on the output).
- **Blend per slice:** Normal, Add, Screen or Multiply: overlapping slices can add up instead of covering.
- Fixed: preview windows could stay empty or show another window's picture after opening several.

## 0.2.78 (2026-10-20)

- **Preview windows** (as in VDMX): open as many as you like (+ on the Preview bar, View › New Preview Window,
  or right-click a layer or group › Preview in a window, or the screen button on an output). Each one shows the
  mix, the output window, one layer, one group, or one output after its mapping; pick it at the top of the window.
  Drag a preview anywhere, or detach it into its own window for a second screen.

## 0.2.77 (2026-10-20)

- **Capture a screen or another app's window as a layer** (as in VDMX): a layer's Live menu › Screens and
  windows. Full Retina size at up to 60 fps, straight to the GPU. macOS asks for the Screen Recording permission
  the first time (System Settings › Privacy & Security › Screen & System Audio Recording).
- **Step sequencer** (as in VDMX): Modulators › Step track adds a track of 4 to 64 steps that plays on the beat
  (a step lasts a bar, a beat, or 1/8, 1/16, 1/32). Draw levels, or switch on Gates and click steps on and off;
  Glide slides between steps; shift the pattern, Random, Clear. Add several tracks for a multi-track sequencer.
  Any slider can follow a track: right-click › Modulate › pick it. An old 8-step modulator turns into a track
  with More steps….
- **Crop a layer:** Inspector › Transform has Crop left / right / top / bottom; the cut stays with the picture
  when you move, scale or rotate it.
- **Play once, then clear:** a layer's autopilot has a new rule, Clear the layer: when the clip ends (or after
  the beats you set) the layer empties, with the launch fade if Fade is on.

## 0.2.76 (2026-10-20)

- **Buttons look like what they do.** Play, triggers, Surprise and Rec are solid, bold buttons. On/off switches
  (ON, Loop, Syphon, Link, Mute…) are pills with a light that glows when on. Pick-one choices (Cut / Fade,
  Now / Beat / Bar, Forward / Reverse, the media filters) are joined segments. Delete is red.
- **Type a slider's value:** right-click a slider and the value is already selected; type a number and press Enter.
- **Lock any control:** right-click › Lock. A locked slider, button, clip or column can't be changed by the
  mouse, a controller, OSC or a phone until you unlock it. Locked sliders turn gray with a lock.
- **Snap points:** hold Shift while dragging a slider to land on the ends, the default or 100%. Right-click ›
  Snap points to add your own (they show as small ticks).
- **Soft edge per side** (as in MadMapper): a slice can fade only the side that overlaps the next projector
  (Soft edge per side: left, right, top, bottom).
- **Lock a slice:** once it's lined up, Lock stops its points being dragged or nudged by accident.

## 0.2.75 (2026-10-20)

- **Game controllers** (as in VDMX): buttons, sticks and triggers on a connected gamepad (Xbox, PlayStation,
  Switch Pro and most USB / Bluetooth pads) are control sources like MIDI: press Listen in MIDI / OSC (or right-click
  a slider › Listen) and move a stick. Buttons act like pads; sticks and triggers like faders.

- **LUT color grades as effects** (as in VDMX): drop `.cube` files (from grading apps, cameras or LUT packs) into
  *Help › Open LUT Folder*, and each one is an effect (category LUT) with an Amount slider at the next launch.

- **MIDI / OSC monitor:** the MIDI / OSC panel lists every message as it comes in (which knob, pad or OSC address,
  its value, and what it's mapped to), with pause and clear. No more guessing what a controller sends.
- **Value effects on mappings** (like VDMX's): the ~ button on a mapping adds *Smooth* (glide to each new value),
  *Steps* (snap to a few values), *Curve* (ease in or out) or a *Formula* such as `1 - $VAL`.
- **Data looper** (as in VDMX): a Hand modulator (the one a knob drives) can record what you do with the knob for 1
  to 16 beats, starting on the beat, then play it back looped in time with the music. Map anything to that
  modulator and your gesture repeats by itself.

- **Soft takeover for MIDI and OSC faders** (as in VDMX): a fader or knob only changes a value once it reaches it
  (or moves past it), so nothing jumps when the hardware was left somewhere else, or after you moved the value with
  the mouse, a phone or a Surprise. On by default; the switch is in the MIDI / OSC panel.

- **Stopping a collection is easy to find:** a stop button on the layer's strip in Clips (next to the collection's
  name) and in the collection's header ("Playing on: … Stop"). Putting any clip or file on that layer yourself
  also stops it following the collection.
- Fixed: Phosphor's own test runs could save their test project over yours when they finished (that's where
  "Show A" and a stray test clip came from). They now never touch your project or settings.

## 0.2.70 (2026-10-20)

- **Files you import land where you're looking:** importing while a collection is showing puts the files in that
  collection (before, they went to the bin only, so you didn't see them).
- **Watch folder… makes a collection** of that folder (named after it; new files join as they arrive), ready to
  *Play on* a layer, like a VDMX media bin page.
- **What's playing is marked** in the Media panel: an outlined tile with a ▶ (hover: which layers).
- **A layer playing a collection keeps the collection's name** instead of taking each file's name.
- Tidier Media panel: one row of actions, and inside a collection only *Random* (its *Play on* does the rest);
  folders show by name (full path on hover).

- **Stage:** a tab in the Outputs area that shows every output on one screen, live and as big as fits, with each
  output's name, size, GRID button and where it goes. Click one to pick it in the Mapping Studio.
- **Comps to outputs:** the "Shows on" screen button is on comps (groups) too, next to their name in the Inspector.
- Fixed: the alignment grid blacked out the output's picture underneath it.

## 0.2.68 (2026-10-20)

- **Alignment grid on any output:** the GRID button on an output (Outputs panel, or the strip in the Outputs
  area) draws cells, a center crosshair, a circle, the diagonals and a border over that output, to line up a
  projector. Right-click it for the number of cells, line width and color. The old per-slice pattern is now
  called "Slice test pattern".
- **Corners by number:** a slice's four corners can be typed or nudged as percentages in its settings, for
  fine alignment (arrow keys on the canvas still nudge the selected slice; Shift = 10 px).

- **Collections that work:** *New collection* in the Media panel makes one straight away (rename it in its
  header). Put files in it (right-click › Collections) or **Add folder…** so every clip in a folder, and new ones
  as they arrive, belong to it. **Play on ▸** a layer: the layer steps through the collection by itself, next /
  previous / random, when a clip ends or after so many beats (Inspector).
- **Send a layer or comp to an output:** the screen button next to a layer's name in the Inspector lists your
  outputs; tick one and the layer shows there as a slice of its own (shape it in the Outputs area), besides the mix.
- **Surprise says where:** the top button reads "Surprise · Layer 2" (the selected layer) or "Surprise · all
  layers", and its arrow lets you tick several layers and surprise just those.
- **Media open from the start:** the Library column (Media, Effects, Presets) is open in the Show area by default.

## 0.2.66 (2026-10-20)

- **Shader transition settings:** a shader transition's own controls (shadow, bounces, angle, color…) are in the
  Inspector under the transition you picked, and each layer remembers them.
- **Readable effect names:** imported effects and transitions show proper names ("Book Flip", "Multi Pass
  Gaussian Blur") instead of file ids.
- **130 shader transitions for clip changes:** set a layer's (or every layer's) *Fade style* to *Shader
  transition* and pick one: cube, doorway, page curl, book flip, star wipe, ripple, glitch, burn, kaleidoscope,
  mosaic and more. They come from two free collections that now ship with Phosphor (Vidvox's ISF transitions,
  which didn't work before, and gl-transitions).
- **11 new VJ effects:** datamosh, pixel sort, flow smear, motion heat and other glitch effects from
  Daito Manabe's free isf-shaders-for-vj collection.
- **Import from Shadertoy:** in the Shader Editor, *Import from Shadertoy…*: paste a shader's code from
  shadertoy.com, name it, and it becomes a source (or an effect, if it reads the layer's picture). Check a shader's
  license before sharing a show that uses it.

## 0.2.64 (2026-10-20)

- **Reverse and ping-pong are smooth:** switching a clip to reverse starts at once (no pause), looping backwards
  round to the end doesn't stop, and switching to ping-pong no longer restarts the clip. Checked on 42 clips and
  every kind of file on a 4,600-clip footage drive: no pause longer than one frame. Big ProRes 4444 and short MPEG
  clips play backwards properly now too.
- **Files that are slow backwards say so:** a file with almost no keyframes can't play backwards smoothly in any
  app; the playback line now tells you, and points to *Convert…*, which fixes it.
- **Footage drives from Windows PCs:** the hidden "._" files macOS makes on those drives are ignored (watch
  folders, drops, ISF folders), and old ISF 1 shaders convert.
- **AV1 on Windows** plays (it showed nothing before).

## 0.2.63 (2026-10-20)

- **Control Surface → other apps:** give any button, fader, XY pad or color on your Control Surface a *Send OSC*
  address, and set *OSC out* (the other computer's address and port) at the top of the panel. Whenever it moves,
  from your Mac, a guest's phone, a MIDI knob or a modulator, its value goes to TouchDesigner, a lighting desk,
  Resolume or anything that speaks OSC. XY pads send x and y, colors red, green and blue.
- **327 more effects for everyone:** Phosphor now ships Vidvox's free ISF collection (blurs, glitches, color,
  distortions, generators and transitions), so Windows and Macs without VDMX get all of them too.
- **Feedback in your own effects:** add `// @feedback` to a shader in the Shader Editor and `last(uv)` gives
  its picture from the frame before, for trails, echoes and tunnels. New template: *Feedback: trails*.
- **See who changed what from the web:** the Devices panel lists every change made from a phone or browser, with
  the time and who (a fader dragged from a phone is one line).

## 0.2.62 (2026-10-20)

- **Make your own effects from a template:** Shader Editor › *New from template…* gives eight starters that each do
  one thing, with every line explained: color tint and hue spin, wave warp, pixelate, kaleidoscope, soft circle
  mask, glow, pulsing rings and noise clouds. Change a number and watch it update live; right-click any of its
  sliders › Modulate to make it move with the music.

## 0.2.61 (2026-10-20)

- **Take over from the web in one click:** when phones or browsers control the visuals (the remote page or
  audience play), you always see it: the status line shows how many can control and who is changing things right
  now, and the preview shows "… is controlling from the web · Take over". One click (or *Output › Web Control
  On / Off*, or a pad you map) and phones can only watch; their screens say the visuals are run from the booth.
  Click again to hand control back.
- **Mute all sound** is also in the Output menu.
- **Simpler sliders in every panel:** mapping, output color, LEDs, modulators, text layers and the
  modulation editor use the new bars too.
- **Plays every common format:** checked 27 formats, from H.264, HEVC, AV1, VP9 with alpha and ProRes 4444 to DNxHR,
  Cineform, Hap and Resolume DXV.

## 0.2.60 (2026-10-19)

- **Mute all sound:** one speaker button on the MASTER bar (and in the Audio panel) silences everything Phosphor
  plays. Streams and recordings started while it's on have no audio. A red "Sound muted" in the status line
  reminds you; click it to turn sound back on. It can be mapped to a pad or key.
- **Even out volume levels:** turn it on in the Audio panel and every movie is brought towards the same
  loudness as it plays, so a loud clip and a quiet one come out about the same. Silence isn't boosted, and no clip
  is turned up or down more than 4×. Each layer's own volume still works on top.
- The Audio panel's input controls use the new simple bars too.

## 0.2.59 (2026-10-19)

- **Simpler sliders everywhere:** every level and effect control is now a plain bar with its name and value
  inside. Click or drag anywhere on it, double-click to reset, right-click to type an exact value, map it to a
  controller, or make it move. When something moves a bar on its own, a white line shows where it really is.
- **Hide a layer in one click:** an eye next to each layer's opacity shows or hides it.
- **Volume on each layer:** layers playing a movie have a volume bar (and mute) right under their opacity.
- **Surprise is easier to undo:** Surprise now says what it did; ⌘Z undoes it, and the new *Quick › Stop the
  Motion* keeps the look but stops everything moving with the sound. *Reset to default* on a control now also
  stops it moving (before, it kept jumping with the music).
- **Watch Folder works again:** a watched folder now fills the Media panel straight away and picks up new files
  every few seconds (it only loaded when another file window was used).
- **Show folders on disk:** each subfolder of a watched folder is its own group in the Media panel (for example
  one folder per show). Right-click a folder's title for **Random**, **Shuffle on a new layer** or **Fill clips of
  the selected layer** from just that folder.

## 0.2.58 (2026-10-19)
- **Smooth reverse and ping-pong:** movies play backwards at full frame rate and turn around without a hitch
  (before, phone and web videos stuttered backwards: each step re-decoded seconds of video).
- **Mute:** a speaker button on each layer (in its clip row and the Inspector) and *Mute sound* on any clip
  (right-click); muted clips show it on their cell. The volume is kept for when you unmute.
- **Media remembers how it played:** speed, direction, loop, effects and mute stick to the file, so the next
  time you drop it into a clip or onto a layer it comes back the same.
- **Play on ▸** (right-click a media file) picks the layer; hovering a file says where a click plays it.
- **Convert movies for the show:** right-click a movie › *Convert…* and pick Hap (smoothest on any computer,
  Mac or Windows), ProRes, or H.264 with every frame a keyframe (small, keeps sound), how much to compress, and
  an optional smaller size. You see the size it will take and the free disk space first; the converted file
  goes next to the original and this project switches to it. Converted files play backwards perfectly.
- **Show folders:** put files in a Collection, pick it in the Media panel, then *Random* plays one of them on
  the selected layer, or *Shuffle on a new layer* makes a layer that plays them in random order by itself.

## 0.2.57 (2026-10-19)
- **Three areas, each arranged your way:** Show, Outputs and Control. Drag any panel anywhere (split, stack, pop
  it out into its own window) and each area remembers its arrangement, also after a restart. View › Reset
  Layout brings the current area back to its default. (No separate "Custom" mode any more.)
- **Simpler Show:** a big preview, the clip grid under it, and each clip row starts with its layer: live
  picture, ON and opacity. Click a layer's picture to edit it in the Inspector.
- **Library button** (bottom right) opens media, effects and presets as a column on the left, and closes it.
- Asking for a panel (search, a hint) opens the area it belongs to.
- New installs start tidy (before, every panel landed in the first area).
- The Library's sort, group-by-folder and tile size are in one *View* menu (nothing cropped).

## 0.2.56 (2026-10-19)
- **Interface brightness:** the sun button in the top bar sets how dark or light Phosphor looks, from *Darkest*
  (for dark rooms and shows) through *Dark* (the usual) and *Dim* to *Soft light* and *Light* (daylight), or
  anywhere in between with the slider. Text and the accent color adjust so everything stays readable.
- **Nothing hidden in narrow columns:** the Library's search box no longer sits under its buttons, the Effects
  list's controls wrap instead of running off the edge, layer cards always have room, and the side columns
  shrink with the window.
- **The Library no longer creeps wider by itself:** the side columns keep their width until you drag their edge.
- **Donate is GCarve orange** (same button as GCarve and the website).
- **A calmer top bar:** the areas come first; frame rate and CPU moved to the status line (they turn orange below
  50 fps); + Layer, the launch settings and the screen chooser are in the areas (Layers, the Clips toolbar, the
  Outputs strip), so they're not repeated up top.
- **Hide the side columns:** *Library* and *Inspector* toggles at the bottom right give the stage the whole
  width (handy on a laptop).
- **Session log:** Phosphor now keeps a plain log of each session (what was clicked, messages, warnings,
  errors) in its settings folder, only on your computer, so problems can be traced afterwards.
- The Syphon / Spout and NDI menu items work on Windows too.

## 0.2.55 (2026-10-19)
- **A new, unified layout.** Three areas instead of a wall of panels, each with the same shape: your
  **Library** on the left (media, effects and generators, presets), the area's stage in the middle, one
  **Inspector** on the right, and a status line along the bottom.
  - **Show** (⌘1): preview, layers, clip grid (with Mixer, Cues and the Shader Editor beside the clips).
  - **Outputs** (⌘2): every output live side by side, the selected one's mapping, and screens, streaming,
    session, LEDs, audio in and devices underneath.
  - **Control** (⌘3): MIDI / OSC and TouchOSC, your Control Surface, modulators.
- **See all your outputs at once while mapping:** a strip of every output, live, with its name and where it's
  going. Click to edit; double-click opens or closes its window; right-click to send it to a screen, identify,
  rename, switch it off or remove it.
- The status line shows, wherever you are, which outputs are on screen, LIVE / REC, the phone session,
  Syphon / Spout / NDI, and MIDI / OSC activity (click the outputs to jump to the Outputs area).
- Prefer arranging panels yourself? **Custom** in the top bar brings back the free layout, with your saved layouts.

## 0.2.54 (2026-10-19)
- **WebRTC streaming (WHIP):** a new destination in Stream & Record for under-a-second delay to WebRTC services
  (Cloudflare Stream, Dolby / Millicast, OBS, MediaMTX…): paste the WHIP address and token.
- **Save Control Surfaces and MIDI/OSC mappings by name** (the *Saved* menu in each panel), e.g. one mapping set
  per controller, and reuse them in any project.
- **Your named saves follow your account:** looks, layers, effect chains, venues, surfaces and mapping sets
  saved on one computer appear on the others you sign in on (nothing is overwritten or deleted by syncing).
- **Other Phosphors on the network** are listed in the Devices panel, each by its computer's name, with the
  address to send it OSC. Several Phosphors on one network no longer share the same name.
- After an unexpected quit, the recovery banner has a **Report it** button that fills in a bug report for you.
- Projects saved by a newer Phosphor open with a warning to update before saving over them.
- (The Mac download of 0.2.53 already had some of these.)

## 0.2.53 (2026-10-19)
- **The Mac app opens on macOS 14 and 15 again.** The video libraries inside recent downloads only ran on
  macOS 26, so on older Macs Phosphor wouldn't start. They're now built for macOS 14 and later, and the
  download is smaller (52 MB instead of 66).
- **Spout on Windows:** turn on Spout in Output & Stats and pick "Phosphor" in Resolume, TouchDesigner, OBS
  (Spout2 plugin), MadMapper or any Spout app. Off until you turn it on (it copies every frame while on).
- **Export Show on Windows:** packs the project, its media, shaders and mappings into a folder with its own .exe
  that runs on another PC without installing Phosphor.

## 0.2.52 (2026-10-19)
- **Stream health at a glance:** while you stream, the LIVE row shows a small graph of the last two minutes
  (bitrate, with red where frames were dropped or the stream fell behind) and a verdict: *Healthy · 4.1 Mbit/s*,
  or a warning to lower the bitrate or size when the connection can't keep up.
- **NDI on Windows:** send the composition as NDI and receive NDI sources as layers, with the free NDI Tools or
  NDI Runtime installed.

## 0.2.51 (2026-10-18)
- **Windows updates itself**, like the Mac: Phosphor downloads the new version, swaps its files and restarts.
  If anything goes wrong halfway, the old version is put back.
- **Masks with sharp corners:** on a Smooth mask, right-click a point and tick *Sharp corner*. The outline curves
  through the other points and makes a corner there, so arches, doorways and rounded booths are one mask.
- Every change is now built, tested and opened on Windows automatically before it ships.

## 0.2.50 (2026-10-18)
- **Windows (preview):** a Windows build is now on every release (Phosphor-windows.zip): unzip anywhere and run
  Phosphor.exe. Displays, projector outputs, start at login, CPU and memory stats and the crash watchdog work
  there. Not yet on Windows: Spout (the Windows Syphon), NDI, Export Show. Windows warns once because the app
  isn't signed: *More info*, *Run anyway*.
- Mapping Studio right-click on 3D surfaces: Calibrate, Clear pins, Choose another model.
- Show in Finder / Open folder now work the platform's way (Explorer on Windows).

## 0.2.49 (2026-10-17)
- **3D mapping calibration:** pin points of the model to where they land on the real object and Phosphor works
  out the projector's position and lens (from 6 pins).

## 0.2.48 (2026-10-17)
- Modulators can follow your hand: a MIDI knob, OSC or the phone remote, with a learnable fader.

## 0.2.47 (2026-10-17)
- Shared LFOs keep their phase when you change their speed (no jumps); new *Speed* chain mode.

## 0.2.46 (2026-10-17)
- **Modulators:** shared LFOs and audio followers in one panel. Any control can follow one (Modulate menu), and
  modulators can be chained (multiply, add, min, max), VDMX-style. The separate VDMX workspace is gone.

## 0.2.45 (2026-10-17)
- **Mapping Studio right-click menu** on the canvas: mesh warp sizes, slice shape, fill, line, 3D model,
  duplicate, delete, add a slice here, view options.

## 0.2.44 (2026-10-17)
- **3D projection mapping:** load an OBJ model as a surface and project onto it through a virtual projector,
  with a wireframe on the canvas.

## 0.2.43 (2026-10-17)
- Update button in the top bar beside Donate when a new version is out; if installing fails, it offers the
  download instead.

## 0.2.42 (2026-10-17)
- **Moving heads (DMX):** color taken from the picture, smooth 16-bit pan/tilt, beat-timed circle, figure-8 and
  sweep motions; 8, 9 and 10 channel layouts.

## 0.2.41 (2026-10-17)
- ISF shaders with curve inputs get five editable heights.

## 0.2.40 (2026-10-17)
- ISF shaders with their own vertex stage now work: all 327 shaders in the standard ISF collection import.

## 0.2.39 (2026-10-17)
- Hap Q Alpha movies play on the GPU.

## 0.2.38 (2026-10-17)
- The Session (phone remote and audience play) is reachable at **phosphor.local**; an easy-to-type address in the panel.

## 0.2.37 (2026-10-17)
- New effect: **Motion Flow** (displace by movement, show the flow, or keep only what moves).

## 0.2.36 (2026-10-17)
- New generators: **Spectrum Bars** and **Waveform**, drawn from the live audio.

## 0.2.35 (2026-10-17)
- ISF shaders that need high-precision buffers render correctly.

## 0.2.34 (2026-10-17)
- Output & Stats shows how long the GPU takes per frame.

## 0.2.33 (2026-10-17)
- **Line slices** for mapping: a path with a width, for LED strips, edges and outlines.

## 0.2.32 (2026-10-17)
- Streaming: Secure (RTMPS) option for YouTube and Twitch, on by default.

## 0.2.31 (2026-10-17)
- Streaming: send to a second destination and record a copy at the same time.

## 0.2.30 (2026-10-17)
- Recording: HEVC (H.265) files, smaller at the same quality.

## 0.2.29 (2026-10-17)
- Devices panel: a level meter per audio input.

## 0.2.28 (2026-10-17)
- **Start at login** for installations that should run by themselves.

## 0.2.27 (2026-10-17)
- Phone remote: Auto show toggle and Surprise button.

## 0.2.26 (2026-10-17)
- A welcome card on first launch.

## 0.2.25 (2026-10-17)
- Auto show makes every layer react to the music.
- Help › Open ISF Shader Folder.

## 0.2.24 (2026-10-17)
- Streaming and recording work without installing FFmpeg (it ships inside the app).

## 0.2.23 (2026-10-17)
- Beat detection: fast tempos (170 BPM) no longer read as half speed; off-beat kicks no longer move the downbeat.

## 0.2.22 (2026-10-17)
- Beat detection is steadier.

## 0.2.21 (2026-10-17)
- Better downbeat (bar start) detection.

## 0.2.20 (2026-10-17)
- WAV and AIFF clips play their sound (they were silent).

## 0.2.19 (2026-10-17)
- **Automatic beat detection** follows the music's tempo and finds the downbeat, on by default.

## 0.2.18 (2026-10-17)
- **Auto show:** moves to the next column every few bars and throws a Surprise on drops.

## 0.2.17 (2026-10-17)
- Visuals react to the music Phosphor itself plays, automatically when no other audio source is chosen.
- Match the beat is on by default for new projects.

## 0.2.16 (2026-10-17)
- Imported shaders compile in the background: no hitch the first time one is used.

## 0.2.15 (2026-10-17)
- ISF shaders that read audio (waveform and spectrum) react to the live sound.
- On the Mac, the File / Edit / View menus live only in the macOS menu bar.

## 0.2.14 (2026-10-17)
- Sound files play as clips.

## 0.2.13 (2026-10-17)
- Audio source *Clip sound*: visuals react to the music in your clips.
- Fixed a crash with some imported shaders (Radial Spectrogram).

## 0.2.12 (2026-10-17)
- New fade style: switch clips **through any effect**.

## 0.2.11 (2026-10-17)
- Render rate: display rate, 60 fps (default) or 30 fps; Phosphor uses less power.

## 0.2.10 (2026-10-17)
- More ISF shaders import (324 of 327).

## 0.2.9 (2026-10-17)
- Match the beat leaves clips alone when their rhythm is too weak to trust.

## 0.2.8 (2026-10-17)
- Audience play: a rest between turns. More MadMapper materials import.

## 0.2.7 (2026-10-17)
- Most MadMapper materials import (39 of 42).

## 0.2.6 (2026-10-16)
- Session over HTTPS too, so phones allow the microphone.
- Match the beat picks a natural speed from the music's tempo.

## 0.2.5 (2026-10-16)
- Match the beat shows the tempo it found (with ÷2 / ×2), can match every movie in a row, and can match new
  movies automatically. First MadMapper materials import.

## 0.2.4 (2026-10-16)
- **Match the beat:** Phosphor finds a movie's visual rhythm and lines its hits up with the music's beats.

## 0.2.3 (2026-10-16)
- **Lock Controls** (player mode, optional password), audience play with several players and names, more ISF
  shaders, 60 shader parameters.

## 0.2.2 (2026-10-16)
- All clip columns in one scrolling grid; QR code color styles; audience guests keep their place if they reconnect.

## 0.2.1 (2026-10-16)
- QR card with a title and address; a thanks moment on the guest page.

## 0.2.0 (2026-10-16)
First public release of Phosphor, a free VJ and projection-mapping app.
- Layers, groups, clips, effects, generators, text, transitions, presets and cues.
- Projection mapping: slices, mesh warp, masks, soft-edge blending, several outputs, venues, Mapping Studio.
- Movies with sound, Hap on the GPU, zero-copy hardware video, Hap recording.
- ISF shaders, MadMapper materials, Resolume and VDMX project import.
- Control: MIDI, OSC (with OSC Query), TouchOSC layouts, Control Surface, phone remote, audience play by QR code.
- Sync: Ableton Link, MIDI clock, MIDI and audio (LTC) timecode.
- Outputs: Syphon, NDI in, streaming and recording, LED / DMX pixel mapping (Art-Net, sACN).
- Quick visuals (Surprise, Shuffle, React, Instant Set), donate, bug reports and in-app updates.
