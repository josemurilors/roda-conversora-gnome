// Shift while dragging out of Files: open the wheel under the pointer, close it on release.
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const FILE_MANAGER = 'org.gnome.Nautilus';
const MIN_DRAG = 24;
// Time for the wheel to receive a drop before it is closed.
const CLOSE_DELAY = 500;

export default class extends Extension {
    enable() {
        const [, bytes] = this.dir.get_child('command.json').load_contents(null);
        this._command = JSON.parse(new TextDecoder().decode(bytes));
        this._press = null;
        this._wheel = null;
        this._closing = 0;
        this._frames = new Map();
        this._created = global.display.connect('window-created', (_display, win) => this._watch(win));
        // shortcut: polls 20 times a second; Mutter offers no drag signal for Wayland clients.
        this._poll = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 50, () => {
            this._check();
            return GLib.SOURCE_CONTINUE;
        });
    }

    disable() {
        GLib.source_remove(this._poll);
        if (this._closing)
            GLib.source_remove(this._closing);
        global.display.disconnect(this._created);
        for (const [actor, id] of this._frames)
            actor.disconnect(id);
        this._frames.clear();
        this._wheel?.force_exit();
        this._wheel = null;
        this._press = null;
        this._closing = 0;
    }

    _check() {
        const [x, y, mods] = global.get_pointer();
        const button = mods & Clutter.ModifierType.BUTTON1_MASK;
        const shift = mods & Clutter.ModifierType.SHIFT_MASK;
        if (!button)
            this._press = null;
        else
            this._press ??= {x, y, app: global.display.focus_window?.get_wm_class()};

        if (button && shift) {
            if (!this._wheel && this._press.app === FILE_MANAGER &&
                Math.hypot(x - this._press.x, y - this._press.y) > MIN_DRAG)
                this._open();
        } else if (this._wheel && !this._closing) {
            const wheel = this._wheel;
            this._closing = GLib.timeout_add(GLib.PRIORITY_DEFAULT, CLOSE_DELAY, () => {
                this._closing = 0;
                wheel.force_exit();
                return GLib.SOURCE_REMOVE;
            });
        }
    }

    _open() {
        try {
            const wheel = Gio.Subprocess.new(this._command, Gio.SubprocessFlags.NONE);
            this._wheel = wheel;
            wheel.wait_async(null, () => {
                if (this._wheel === wheel)
                    this._wheel = null;
            });
        } catch (error) {
            console.error(`Roda conversora: ${error.message}`);
            this._press.app = null; // do not retry on every tick of this drag
        }
    }

    _watch(win) {
        // Only the window of the process we started, not anything borrowing the title.
        if (String(win.get_pid()) !== this._wheel?.get_identifier())
            return;
        const actor = win.get_compositor_private();
        const id = actor.connect('first-frame', () => {
            actor.disconnect(id);
            this._frames.delete(actor);
            if (win.get_title() === 'roda-conversora')
                this._place(win);
        });
        this._frames.set(actor, id);
    }

    _place(win) {
        const [x, y] = global.get_pointer();
        const {width, height} = win.get_frame_rect();
        const area = win.get_work_area_for_monitor(global.display.get_current_monitor());
        const clamp = (value, low, high) => Math.max(low, Math.min(value, high));
        // The ring is centred width/2 from the top; the caption hangs below it.
        win.move_frame(true,
            clamp(x - width / 2, area.x, area.x + area.width - width),
            clamp(y - width / 2, area.y, area.y + area.height - height));
        win.make_above();
    }
}
