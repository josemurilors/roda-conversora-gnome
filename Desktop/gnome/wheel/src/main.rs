//! Round drop target for the GNOME extension. Usage: roda-conversora <python> <convert.py>
//! It stays fully transparent until a file drag enters, so a false trigger shows nothing.
mod logic;

use gtk4::prelude::*;
use gtk4::{cairo, gdk, gio, glib};
use logic::{INNER, OUTER, SIZE};
use std::cell::RefCell;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::rc::Rc;

const HEIGHT: f64 = 404.0;
/// On-screen size; drawing and hit tests stay in the `logic::SIZE` coordinates.
const SCALE: f64 = 0.55;
const ORANGE: (f64, f64, f64) = (1.0, 0.33, 0.0);
const INK: (f64, f64, f64) = (0.09, 0.09, 0.09);

#[derive(Default)]
struct State {
    inside: bool,
    targets: Vec<&'static str>,
    hover: Option<usize>,
}

fn ffmpeg_available() -> bool {
    glib::find_program_in_path("ffmpeg").is_some()
}

/// Local files only; one remote item rejects the whole drag.
fn local_paths(value: &glib::Value) -> Vec<PathBuf> {
    let Ok(list) = value.get::<gdk::FileList>() else { return vec![] };
    let files = list.files();
    let paths: Vec<PathBuf> = files.iter().filter_map(|f| f.path()).collect();
    if paths.len() == files.len() { paths } else { vec![] }
}

/// Slice under a pointer position in window pixels.
fn slice(x: f64, y: f64, n: usize) -> Option<usize> {
    logic::sector(x / SCALE - SIZE / 2.0, y / SCALE - SIZE / 2.0, n)
}

fn text(cr: &cairo::Context, s: &str, x: f64, y: f64, size: f64) {
    cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(size);
    if let Ok(e) = cr.text_extents(s) {
        cr.move_to(x - e.width() / 2.0 - e.x_bearing(), y - e.height() / 2.0 - e.y_bearing());
        let _ = cr.show_text(s);
    }
}

fn rgb(cr: &cairo::Context, (r, g, b): (f64, f64, f64)) {
    cr.set_source_rgb(r, g, b);
}

fn draw(cr: &cairo::Context, state: &State) {
    if !state.inside {
        return;
    }
    let c = SIZE / 2.0;
    cr.set_source_rgba(0.90, 0.90, 0.91, 0.97);
    cr.arc(c, c, OUTER + 6.0, 0.0, TAU);
    let _ = cr.fill();

    // One empty slice ring still shows when nothing is convertible.
    let n = state.targets.len().max(1);
    let step = TAU / n as f64;
    let round = 7.0; // corner radius, drawn as a round-joined stroke around a shrunk slice
    let (outer, inner) = (OUTER - round, INNER + 6.0 + round);
    for i in 0..n {
        let mid = i as f64 * step - FRAC_PI_2;
        let (a, b) = (mid - step / 2.0, mid + step / 2.0);
        let pad = |r: f64| if n == 1 { 0.001 } else { (round + 2.0) / r };
        cr.new_path();
        cr.arc(c, c, outer, a + pad(outer), b - pad(outer));
        cr.arc_negative(c, c, inner, b - pad(inner), a + pad(inner));
        cr.close_path();
        let selected = state.hover == Some(i) && !state.targets.is_empty();
        rgb(cr, if selected { ORANGE } else { (0.965, 0.965, 0.972) });
        cr.set_line_width(round * 2.0);
        cr.set_line_join(cairo::LineJoin::Round);
        let _ = cr.stroke_preserve();
        let _ = cr.fill();
        if let Some(target) = state.targets.get(i) {
            let r = (OUTER + INNER) / 2.0 + 3.0;
            rgb(cr, if selected { (1.0, 1.0, 1.0) } else { INK });
            text(cr, logic::label(target), c + r * mid.cos(), c + r * mid.sin(), 21.0);
        }
    }

    cr.new_path();
    cr.arc(c, c, INNER - 6.0, 0.0, TAU);
    cr.set_source_rgb(1.0, 1.0, 1.0);
    let _ = cr.fill();

    let chosen = state.hover.and_then(|i| state.targets.get(i)).map(|t| logic::label(t));
    let (hub, caption) = match chosen {
        _ if state.targets.is_empty() => ("—", "Sem formato".to_string()),
        Some(name) => (name, format!("Converter para {name}")),
        None => ("•", "Solte em um formato".to_string()),
    };
    rgb(cr, INK);
    text(cr, hub, c, c, 19.0);

    let (w, y) = (320.0, SIZE + 22.0);
    cr.new_path();
    cr.arc(c + w / 2.0 - 16.0, y, 16.0, -FRAC_PI_2, FRAC_PI_2);
    cr.arc(c - w / 2.0 + 16.0, y, 16.0, FRAC_PI_2, 3.0 * FRAC_PI_2);
    cr.close_path();
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.97);
    let _ = cr.fill_preserve();
    cr.set_source_rgb(0.82, 0.82, 0.84); // edge, so the pill shows over white windows
    cr.set_line_width(1.0);
    let _ = cr.stroke();
    rgb(cr, INK);
    text(cr, &caption, c, y, 20.0);
}

/// Hand the job to the converter, which outlives this window. Paths travel as JSON, never via a shell.
fn start_conversion(command: &[String], paths: &[PathBuf], target: &str) -> std::io::Result<()> {
    let names: Option<Vec<&str>> = paths.iter().map(|p| p.to_str()).collect();
    let names = names.ok_or_else(|| std::io::Error::other("file name is not valid UTF-8"))?;
    let job = serde_json::json!({ "paths": names, "target": target }).to_string();
    let mut child = Command::new(&command[0]).args(&command[1..]).stdin(Stdio::piped()).spawn()?;
    child.stdin.take().expect("piped").write_all(job.as_bytes())
}

fn activate(app: &gtk4::Application, command: Rc<Vec<String>>) {
    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .title("roda-conversora")
        .decorated(false)
        .resizable(false)
        .build();
    let css = gtk4::CssProvider::new();
    css.load_from_string(
        "window.wheel, window.wheel * { background: transparent; border: none; box-shadow: none; outline: none; }",
    );
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(&display, &css, gtk4::STYLE_PROVIDER_PRIORITY_USER + 1);
    }
    window.add_css_class("wheel");

    let state = Rc::new(RefCell::new(State::default()));
    let area = gtk4::DrawingArea::builder().content_width((SIZE * SCALE) as i32).content_height((HEIGHT * SCALE).ceil() as i32).build();
    let shared = state.clone();
    area.set_draw_func(move |_, cr, _, _| {
        cr.scale(SCALE, SCALE);
        draw(cr, &shared.borrow())
    });

    let target = gtk4::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    target.set_preload(true); // file names are needed while hovering, to pick the slices

    let update = {
        let (state, area) = (state.clone(), area.clone());
        Rc::new(move |drop: &gtk4::DropTarget, point: Option<(f64, f64)>| {
            let mut s = state.borrow_mut();
            s.inside = true;
            if let Some(value) = drop.value() {
                s.targets = logic::formats(&local_paths(&value), ffmpeg_available());
            }
            if let Some((x, y)) = point {
                s.hover = slice(x, y, s.targets.len());
            }
            area.queue_draw();
        })
    };
    let u = update.clone();
    target.connect_enter(move |t, x, y| {
        u(t, Some((x, y)));
        gdk::DragAction::COPY
    });
    let u = update.clone();
    target.connect_motion(move |t, x, y| {
        u(t, Some((x, y)));
        gdk::DragAction::COPY
    });
    let u = update.clone();
    target.connect_value_notify(move |t| u(t, None));
    let (shared, canvas) = (state.clone(), area.clone());
    target.connect_leave(move |_| {
        shared.borrow_mut().hover = None;
        canvas.queue_draw();
    });

    let app_handle = app.clone();
    target.connect_drop(move |_, value, x, y| {
        let paths = local_paths(value);
        let targets = logic::formats(&paths, ffmpeg_available());
        let Some(i) = slice(x, y, targets.len()) else { return false };
        if let Err(error) = start_conversion(&command, &paths, targets[i]) {
            eprintln!("roda-conversora: {error}");
            let note = gio::Notification::new("Roda conversora: não foi possível converter");
            note.set_body(Some(&error.to_string()));
            app_handle.send_notification(None, &note);
            return false;
        }
        let app = app_handle.clone();
        glib::idle_add_local_once(move || app.quit()); // after GTK finishes the drop
        true
    });
    area.add_controller(target);
    window.set_child(Some(&area));
    window.present();
    // The extension closes us on release; this only covers the extension going away.
    let app = app.clone();
    glib::timeout_add_seconds_local_once(60, move || app.quit());
}

fn main() -> glib::ExitCode {
    let command: Rc<Vec<String>> = Rc::new(std::env::args().skip(1).collect());
    if command.is_empty() {
        eprintln!("usage: roda-conversora <python> <convert.py>");
        return glib::ExitCode::FAILURE;
    }
    let app = gtk4::Application::builder()
        .application_id("local.rodaconversora.wheel")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| activate(app, command.clone()));
    app.run_with_args::<&str>(&[])
}
