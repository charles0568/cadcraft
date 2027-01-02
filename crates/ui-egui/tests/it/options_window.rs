//! Options ▸ Open and Save ▸ Recent drawings to keep, Show the full path of the drawing and Show
//! the Start tab instead of a new drawing: set through the OPTIONS JSON form, kept in the profile,
//! applied to the lists and the window's title, and shown in the dialog.

use cadcraft_engine::Session;
use cadcraft_ui_egui::{CadApp, MAX_RECENT_FILES, Services, menus};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

const KEYS: [&str; 3] = ["fullPathInTitle", "recentFiles", "STARTMODE"];

fn app() -> CadApp {
    CadApp::new(Session::new(), Services::default())
}

fn recent(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("/drawings/{i}.dxf")).collect()
}

fn values(app: &mut CadApp) -> Vec<Value> {
    let all = app.run("options", json!({})).unwrap();
    KEYS.iter().map(|k| all[*k].clone()).collect()
}

#[test]
fn they_are_set_checked_and_kept() {
    let mut a = app();
    let defaults = values(&mut a);
    a.run("options", json!({"fullPathInTitle": true, "recentFiles": 3, "startmode": 1})).unwrap();
    let set = values(&mut a);
    assert_eq!(set, [json!(true), json!(3), json!(1)]);

    // All or nothing: one bad value changes nothing.
    for bad in [
        json!({"fullPathInTitle": "yes"}),
        json!({"recentFiles": MAX_RECENT_FILES + 1}),
        json!({"recentFiles": -1}),
        json!({"recentFiles": 2.5}),
        json!({"STARTMODE": 2}),
        json!({"STARTMODE": "1"}),
        json!({"recentFiles": 1, "STARTMODE": 1e300}),
    ] {
        assert!(a.run("options", bad.clone()).is_err(), "{bad}");
    }
    assert_eq!(values(&mut a), set);

    let mut b = app();
    b.load_profile(&a.profile_json());
    assert_eq!(values(&mut b), set, "kept with the profile");
    // A hand-edited profile with values out of range never stops the app; they are skipped.
    let mut c = app();
    c.load_profile(r#"{"version": 1, "recentFiles": 18446744073709551615, "fullPathInTitle": null, "STARTMODE": -7}"#);
    assert_eq!(values(&mut c), defaults);

    a.run("options", json!({"reset": true})).unwrap();
    assert_eq!(values(&mut a), defaults, "reset");
}

/// The newest drawings stay, and a change of profile on the way to one that keeps as many drops
/// none of them.
#[test]
fn the_recent_drawings_follow_the_number_to_keep() {
    let mut a = app();
    a.run("options", json!({"recentFiles": 20})).unwrap();
    a.run("options.profile", json!({"action": "add", "name": "Night"})).unwrap();
    a.ui.recent_files = recent(20);
    a.run("options.profile", json!({"action": "set", "name": "Night"})).unwrap();
    assert_eq!(a.ui.recent_files, recent(20));

    let mut b = app();
    b.load_profile(&a.profile_json());
    b.load_prefs(&a.prefs_json());
    assert_eq!(b.ui.recent_files, recent(20), "the next start");

    a.run("options", json!({"recentFiles": 4})).unwrap();
    assert_eq!(a.ui.recent_files, recent(4));
    a.run("options", json!({"recentFiles": 0})).unwrap();
    assert!(a.ui.recent_files.is_empty());

    b.run("options", json!({"reset": true})).unwrap();
    assert!(b.ui.recent_files.len() < 20 && b.ui.recent_files == recent(b.ui.recent_files.len()), "{:?}", b.ui.recent_files);
}

/// One frame; the window titles it sent to the host.
fn titles(app: &mut CadApp, ctx: &egui::Context) -> Vec<String> {
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        app.logic(ui.ctx());
        app.ui(ui);
    });
    out.textures_delta.clear();
    let commands = out.viewport_output.values().flat_map(|v| v.commands.iter());
    commands.filter_map(|c| if let egui::ViewportCommand::Title(t) = c { Some(t.clone()) } else { None }).collect()
}

#[test]
fn the_window_title_follows_the_drawing_shown() {
    let mut a = app();
    let ctx = egui::Context::default();
    cadcraft_ui_egui::framework::install_headless(&ctx);
    let first = titles(&mut a, &ctx);
    assert!(first.len() == 1 && first[0].starts_with("CADCraft") && first[0].ends_with("Drawing1.dwg"), "{first:?}");
    assert!(titles(&mut a, &ctx).is_empty(), "sent only when it changes");

    let path = std::path::Path::new("some folder").join("plan\n2.dxf").to_string_lossy().into_owned();
    let st = a.session.state_mut().unwrap();
    (st.path, st.title) = (Some(path), "plan\n2.dxf".into());
    let name = titles(&mut a, &ctx).concat();
    assert!(name.ends_with("plan 2.dxf") && !name.contains("some folder"), "{name:?}");
    a.run("options", json!({"fullPathInTitle": true})).unwrap();
    let full = titles(&mut a, &ctx).concat();
    assert!(full.contains("some folder") && full.ends_with("plan 2.dxf"), "{full:?}");
    // The path above is relative, as SAVEAS keeps one typed so.
    let here = std::env::current_dir().unwrap();
    assert!(full.contains(&*here.to_string_lossy()), "{full:?}");

    // A drawing with no file yet has no path to show, and the Start tab no drawing.
    a.run("new", json!({})).unwrap();
    let new = titles(&mut a, &ctx).concat();
    assert!(new.ends_with(".dwg") && !new.contains("some folder"), "{new:?}");
    a.ui.start_tab = true;
    let start = titles(&mut a, &ctx).concat();
    assert!(!start.is_empty() && new.starts_with(&start), "{start:?}");
}

/// With `CADCRAFT_OPTIONS_SHOTS` set to a folder, the dialog and the Start page are rendered there for a look.
const SHOTS: &str = "CADCRAFT_OPTIONS_SHOTS";

fn harness(app: CadApp) -> Harness<'static, CadApp> {
    let builder = Harness::builder().with_context_setup(cadcraft_ui_egui::framework::install_headless).with_size(egui::vec2(1400.0, 900.0));
    let builder = if std::env::var_os(SHOTS).is_some() { builder.wgpu() } else { builder };
    let mut h = builder.build_ui_state(
        |ui, app: &mut CadApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    );
    h.run_steps(3);
    h
}

fn shot(h: &mut Harness<'static, CadApp>, name: &str) {
    if let Some(dir) = std::env::var_os(SHOTS).map(std::path::PathBuf::from) {
        std::fs::create_dir_all(&dir).unwrap();
        h.render().unwrap().save(dir.join(name)).unwrap();
    }
}

#[test]
fn the_dialog_shows_and_changes_them() {
    let mut a = app();
    menus::activate(&mut a, "options");
    a.ui.dialog = Some("options:files".into());
    let mut h = harness(a);
    for label in ["Show the full path of the drawing", "Show the Start tab instead of a new drawing"] {
        h.get_by_label(label).click();
        h.run_steps(3);
    }
    h.get_by_role_and_label(egui::accesskit::Role::SpinButton, "Recent drawings to keep").focus();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowUp);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    let now = values(h.state_mut());
    assert_eq!((&now[0], &now[2]), (&json!(true), &json!(1)));
    assert!(now[1].as_u64().unwrap() > cadcraft_ui_egui::RECENT_FILES as u64, "{now:?}");
    shot(&mut h, "options-open-and-save.png");
    let unnamed = h.unnamed_widgets();
    assert!(unnamed.is_empty(), "unnamed controls: {unnamed:?}");
}

/// More recent drawings than fit: the list scrolls, and the keyboard reaches the last one.
#[test]
fn a_long_recent_list_stays_on_the_start_page() {
    let mut a = app();
    a.run("options", json!({"recentFiles": MAX_RECENT_FILES})).unwrap();
    a.ui.recent_files = recent(MAX_RECENT_FILES);
    a.ui.start_tab = true;
    let mut h = harness(a);
    shot(&mut h, "start-page.png");
    let last = format!("{}.dxf", MAX_RECENT_FILES - 1);
    // What a row shows: nothing of one that is out of view.
    let shown = |h: &Harness<'static, CadApp>| h.get_by_label_contains(&last).rect().height();
    assert!(shown(&h) <= 0.0, "the last one is out of view at first");
    h.get_by_label_contains(&last).focus();
    h.run_steps(30);
    assert!(shown(&h) >= 24.0, "{}", shown(&h));
    shot(&mut h, "start-page-end.png");
}
