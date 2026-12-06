use flush_commands::*;
use flush_document::*;
use flush_geometry::Rectangle;
use flush_types::{ProjectId,Vec2};
fn fixture()->(Dispatcher,flush_types::CompositionId,flush_types::LayerId){let p=Project::new(ProjectId::from_u128(99).unwrap(),"Test".into(),SceneSettings::from_frames(960,540,PositiveRational::new(24,1).unwrap(),24).unwrap()).unwrap();let c=p.scene_order()[0];let l=p.composition(c).unwrap().layer_order[0];(Dispatcher::new(p).unwrap(),c,l)}
fn send(d:&mut Dispatcher,command:Command)->Result<Outcome,CommandError>{let e=Envelope{request_id:1,project_id:d.project().id(),expected_revision:d.revision(),command};d.dispatch(e,Access{read_document:true,edit_document:true,context:Context::Object})}
fn create(c:flush_types::CompositionId,l:flush_types::LayerId,w:f64)->Command{Command::Edit(Edit::CreateRectangle{composition:c,layer:l,origin:Vec2::new(10.,20.),rectangle:Rectangle{width:w,height:30.,radii:[3.;4]},appearance:Appearance::default()})}
#[test]fn exact_replay_and_no_reuse(){let(mut d,c,l)=fixture();send(&mut d,create(c,l,40.)).unwrap();let id=d.project().composition(c).unwrap().layers[&l].ordered_root_entities[0];let entity=d.project().entity(c,id).unwrap().clone();send(&mut d,Command::Undo).unwrap();assert!(d.project().entity(c,id).is_err());send(&mut d,Command::Redo).unwrap();assert_eq!(d.project().entity(c,id).unwrap(),&entity);send(&mut d,Command::Undo).unwrap();send(&mut d,create(c,l,50.)).unwrap();assert!(d.project().composition(c).unwrap().layers[&l].ordered_root_entities[0].as_u128()>id.as_u128());assert!(send(&mut d,Command::Redo).is_err());}
#[test]fn bad_rect_no_mutation(){let(mut d,c,l)=fixture();let before=d.project().clone();assert!(send(&mut d,create(c,l,0.)).is_err());assert_eq!(d.project(),&before);assert_eq!(d.revision(),0);}
