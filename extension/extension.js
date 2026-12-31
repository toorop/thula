// What only GNOME itself can do for Thula: draw the wave above the windows, and tell when
// Right Alt is held. The rest is in Thula, which says what to draw (crates/thula/src/linux/shell.rs).
//
// It only acts while Thula is on the session bus: when Thula ends, even by a crash, the wave
// goes away and the key is given back.

import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const THULA = 'com.dppst.thula';
const NAME = 'com.dppst.thula.Shell';
const OBJECT = '/com/dppst/thula/Shell';
// An old extension stays in GNOME until its user logs in again: a newer Thula must still
// understand it.
const API = `<node><interface name="${NAME}">
  <method name="Draw"><arg type="s" direction="in"/><arg type="ay" direction="in"/></method>
  <method name="Hide"/>
  <method name="Writing"><arg type="b" direction="in"/></method>
  <signal name="Key"><arg type="s"/></signal>
</interface></node>`;

// The same drawing as crates/thula-core/src/wave.rs and plugin/Wave.qml.
const COLUMNS = 20;
const INK = [0, 0, 0];
const FIELD = [0xa9 / 255, 0xe6 / 255, 0xbd / 255];

class Wave {
  constructor() {
    this._area = new St.DrawingArea({reactive: false, visible: false});
    this._area.connect('repaint', () => this._paint());
    Main.layoutManager.uiGroup.add_child(this._area);
  }

  // What and its numbers: 'voice', how many squares each column has above its middle;
  // 'working', which of the three marks is full; 'deaf', a cross.
  draw(what, numbers) {
    [this._what, this._numbers] = [what, numbers];
    if (!this._area.visible) {
      this._place();
      this._area.show();
    }
    this._area.queue_repaint();
  }

  hide() {
    this._area.hide();
  }

  // Whole pixels of the screen, whatever its scale: the squares stay sharp and even.
  _sizes() {
    const ratio = this._area.get_resource_scale() || 1;
    const unit = St.ThemeContext.get_for_stage(global.stage).scale_factor;
    const px = n => Math.max(1, Math.round(n * unit * ratio)) / ratio;
    const [dot, gap, line] = [px(3), px(1), px(2)];
    const step = dot + gap;
    return {
      px, dot, gap, line,
      width: COLUMNS * step - gap + 2 * (line + px(8)),
      height: 7 * step - gap + 2 * (line + px(2)),
    };
  }

  // In the middle, 16 px above the bottom of the window in use, never off its screen.
  _place() {
    const window = global.display.focus_window;
    const monitors = Main.layoutManager.monitors;
    const screen = monitors[window?.get_monitor() ?? global.display.get_current_monitor()] ??
      Main.layoutManager.primaryMonitor;
    const box = window?.get_frame_rect() ?? screen;
    const {px, width, height} = this._sizes();
    const within = (at, from, to) => Math.round(Math.max(from, Math.min(at, to)));
    this._area.set_size(Math.ceil(width), Math.ceil(height));
    this._area.set_position(
      within(box.x + (box.width - width) / 2, screen.x, screen.x + screen.width - width),
      within(box.y + box.height - height - px(16), screen.y, screen.y + screen.height - height));
  }

  _paint() {
    const paper = this._area.get_context();
    const {width, height} = this._area;
    const {px, dot, gap, line} = this._sizes();
    const fill = (x, y, w, h) => {
      paper.rectangle(x, y, w, h);
      paper.fill();
    };
    // A drawing made of squares. `on(x, y)` says which ones are there.
    const squares = (columns, rows, between, on, left = null) => {
      const step = dot + between;
      left ??= px((width - columns * step + between) / 2);
      const top = px((height - rows * step + between) / 2);
      for (let x = 0; x < columns; x++) {
        for (let y = 0; y < rows; y++) {
          if (on(x, y))
            fill(left + x * step, top + y * step, dot, dot);
        }
      }
    };
    paper.setAntialias(1); // none
    paper.setSourceRGB(...INK);
    fill(0, 0, width, height);
    paper.setSourceRGB(...FIELD);
    fill(line, line, width - 2 * line, height - 2 * line);
    paper.setSourceRGB(...INK);
    if (this._what === 'voice') {
      squares(COLUMNS, 7, gap, (x, y) => Math.abs(y - 3) <= (this._numbers[x] ?? 0));
    } else if (this._what === 'deaf') {
      squares(5, 5, 0, (x, y) => x === y || x + y === 4);
    } else {
      const left = px((width - 11 * dot) / 2);
      for (let mark = 0; mark < 3; mark++)
        squares(3, 3, 0, (x, y) => this._numbers[0] === mark || (x + y) % 2 === 0, left + mark * 4 * dot);
    }
    paper.$dispose();
  }

  destroy() {
    this._area.destroy();
  }
}

// Its place on the keyboard, not its name, which is Alt_R or ISO_Level3_Shift: GNOME 50 never gives
// back a name that the keyboard in use does not have, and the key is then lost until the end of the
// session.
const RIGHT_ALT = '0x6c';
// In milliseconds. Held that long without another key before it dictates: on many keyboards
// it is AltGr, which writes € or @.
const ALONE = 150;
// After that, another key does not cancel any more: something has been said.
const EARLY = 1000;
const LOOK = 20;
// The same event is not always given the same time.
const SAME = 10;
// For what Thula has just written to reach the application.
const WRITTEN = 100;

const now = () => GLib.get_monotonic_time() / 1000;

// GNOME tells when a key such as this one goes down, never when it comes back up: as long as it
// is held, and only then, this looks at it. It does not see the other keys, only that one of
// them was used.
class RightAlt {
  constructor(tell) {
    this._tell = tell;
    // The number that GNOME gives to what it lends, 0 without it.
    this._action = 0;
    this._timer = 0;
    this._writing = false;
    this._written = 0;
    this._signal = global.display.connect('accelerator-activated', (_display, action) => {
      if (action === this._action)
        this._down();
    });
  }

  grab() {
    this.release();
    this._action = global.display.grab_accelerator(RIGHT_ALT, Meta.KeyBindingFlags.TRIGGER_RELEASE);
    if (this._action !== Meta.KeyBindingAction.NONE)
      Main.wm.allowKeybinding(Meta.external_binding_name_for_action(this._action), Shell.ActionMode.ALL);
  }

  // Thula writes a text: for GNOME, it is as if somebody had used the keyboard. The next
  // dictation may already have begun.
  writing(on) {
    this._writing = on;
    this._written = now();
  }

  release() {
    this._writing = false;
    // Nobody will tell when it comes back up.
    this._up();
    if (this._action === Meta.KeyBindingAction.NONE)
      return;
    Main.wm.allowKeybinding(Meta.external_binding_name_for_action(this._action), Shell.ActionMode.NONE);
    global.display.ungrab_accelerator(this._action);
    this._action = Meta.KeyBindingAction.NONE;
  }

  // Told again and again while it is held.
  _down() {
    if (this._timer)
      return;
    this._since = this._used = now();
    this._mouse = global.get_pointer().slice(0, 2);
    // null, then 'start', then 'cancel' if it was not to dictate.
    this._told = null;
    this._timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, LOOK, () => this._look());
  }

  _look() {
    const [x, y, held] = global.get_pointer();
    if (!(held & (Clutter.ModifierType.MOD1_MASK | Clutter.ModifierType.MOD5_MASK))) {
      this._timer = 0;
      this._end();
      return GLib.SOURCE_REMOVE;
    }
    const time = now() - this._since;
    if (this._another(x, y) && time < EARLY && this._told !== 'cancel') {
      if (this._told)
        this._tell('cancel');
      this._told = 'cancel';
    } else if (!this._told && time >= ALONE) {
      this._told = 'start';
      this._tell('start');
    }
    return GLib.SOURCE_CONTINUE;
  }

  // Something was used since the last look, and it is not the mouse that moves.
  _another(x, y) {
    const used = now() - global.backend.get_core_idle_monitor().get_idletime();
    const moved = x !== this._mouse[0] || y !== this._mouse[1];
    const thula = this._writing || used < this._written + WRITTEN;
    const another = used > this._used + SAME && !moved && !thula;
    this._used = Math.max(this._used, used);
    this._mouse = [x, y];
    return another;
  }

  _up() {
    if (!this._timer)
      return;
    GLib.source_remove(this._timer);
    this._timer = 0;
    this._end();
  }

  _end() {
    if (this._told === 'start')
      this._tell('stop');
  }

  destroy() {
    this.release();
    global.display.disconnect(this._signal);
  }
}

export default class Thula extends Extension {
  enable() {
    this._wave = new Wave();
    this._bus = Gio.DBusExportedObject.wrapJSObject(API, this);
    this._bus.export(Gio.DBus.session, OBJECT);
    this._key = new RightAlt(what => this._bus.emit_signal('Key', new GLib.Variant('(s)', [what])));
    this._name = Gio.bus_own_name_on_connection(Gio.DBus.session, NAME, Gio.BusNameOwnerFlags.NONE, null, null);
    this._watch = Gio.bus_watch_name_on_connection(Gio.DBus.session, THULA, Gio.BusNameWatcherFlags.NONE,
      () => {
        this._there = true;
        this._key.grab();
      },
      () => {
        this._there = false;
        this._key.release();
        this._wave.hide();
      });
  }

  // GNOME also calls it when the screen is locked: what was being said ends there.
  disable() {
    Gio.bus_unwatch_name(this._watch);
    // First, while Thula still listens to this name.
    this._key.destroy();
    Gio.bus_unown_name(this._name);
    this._bus.unexport();
    this._wave.destroy();
    this._there = false;
    this._wave = this._key = this._bus = null;
  }

  Draw(what, numbers) {
    if (this._there)
      this._wave.draw(what, numbers);
  }

  Hide() {
    this._wave.hide();
  }

  Writing(on) {
    this._key.writing(on);
  }
}
