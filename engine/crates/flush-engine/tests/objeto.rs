//! V01 vertical acceptance of the native document (not an interactive UI test).
#![cfg(feature = "wire")]
use flush_commands::{Access, Command, Context, Dispatcher, Edit, Envelope, Space};
use flush_document::{Appearance, PositiveRational, Project, SceneSettings};
use flush_engine::{Data, Query, Session};
use flush_geometry::Rectangle;
use flush_types::{Color, EntityAddress, Paint, ProjectId, Vec2};

struct Temp(std::path::PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn send(d: &mut Dispatcher, command: Command) {
    let e = Envelope { request_id: 1, project_id: d.project().id(), expected_revision: d.revision(), command };
    d.dispatch(e, Access { read_document: true, edit_document: true, context: Context::Object }).unwrap();
}

#[test]
fn rectangle_move_undo_redo_save_reopen_identity() {
    let settings = SceneSettings::from_frames(640, 480, PositiveRational::new(24, 1).unwrap(), 24).unwrap();
    let p = Project::new(ProjectId::from_u128(123).unwrap(), "V01 acceptance".into(), settings).unwrap();
    let c = p.scene_order()[0];
    let l = p.composition(c).unwrap().layer_order[0];
    let mut d = Dispatcher::new(p).unwrap();
    send(&mut d, Command::Edit(Edit::CreateRectangle {
        composition: c, layer: l, origin: Vec2::new(20., 30.),
        rectangle: Rectangle { width: 80., height: 40., radii: [6.; 4] },
        appearance: Appearance { fill: Paint::Solid(Color { r: 1., g: 0.8, b: 0.2, a: 1. }), ..Default::default() },
    }));
    let id = d.project().composition(c).unwrap().layers[&l].ordered_root_entities[0];
    let original = d.project().clone();
    send(&mut d, Command::Edit(Edit::Translate {
        targets: vec![EntityAddress { root: c, entity: id, instance_path: vec![] }],
        delta: Vec2::new(25., -10.), space: Space::Scene,
    }));
    let moved = d.project().clone();
    assert_eq!(moved.entity(c, id).unwrap().components.transform.position, Vec2::new(45., 20.));
    send(&mut d, Command::Undo);
    assert_eq!(d.project(), &original);
    send(&mut d, Command::Redo);
    assert_eq!(d.project(), &moved);
    let dir = std::env::temp_dir().join(format!("loosh-v01-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    let _guard = Temp(dir.clone());
    let file = dir.join("objeto.flush");
    let fingerprint = flush_io::archive::save(&file, d.project(), None).unwrap();
    let (reopened, actual) = flush_io::archive::load(&file).unwrap();
    assert_eq!(fingerprint, actual);
    assert_eq!(reopened, moved);
    let s = Session::new(1, reopened).unwrap();
    let access = Access { read_document: true, edit_document: false, context: Context::Object };
    let Data::Geometry { rows } = s.query(1, Query::Geometry { composition: c }, access).unwrap().data else { panic!("geometry expected") };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, id);
    assert_eq!((rows[0].matrix[4], rows[0].matrix[5]), (45., 20.));
    assert_eq!((rows[0].width, rows[0].height), (80., 40.));
}
