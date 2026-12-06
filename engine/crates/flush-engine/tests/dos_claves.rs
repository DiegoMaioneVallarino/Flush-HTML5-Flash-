#![cfg(feature="wire")]
use flush_commands::{Access,Context,Dispatcher,Envelope,Command,Edit};
use flush_document::{Project,SceneSettings,PositiveRational,ComponentMap,Appearance,EntityKind};
use flush_types::{ProjectId,Vec2,Paint,Color};
use flush_geometry::Rectangle;
use flush_animation::{Channel,Time,Value};
use flush_engine::{Session,Query,Data};
use std::fs;
struct Temp(std::path::PathBuf);impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
#[test]fn two_keys_reopen_and_export(){
 let dir=std::env::temp_dir().join(format!("loosh-two-keys-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&dir).unwrap();let _guard=Temp(dir.clone());
 let mut p=Project::new(ProjectId::from_u128(91).unwrap(),"Two keys".into(),SceneSettings::from_frames(64,32,PositiveRational::new(24,1).unwrap(),25).unwrap()).unwrap();
 let c=p.scene_order()[0];let l=p.composition(c).unwrap().layer_order[0];let entity=p.create_entity(c,l,"Rectangle".into(),EntityKind::Object,ComponentMap{rectangle:Some(Rectangle{width:8.,height:8.,radii:[0.;4]}),appearance:Some(Appearance{fill:Paint::Solid(Color{r:1.,g:0.,b:0.,a:1.}),..Default::default()}),..Default::default()}).unwrap();
 let mut d=Dispatcher::new(p).unwrap();let access=Access{read_document:true,edit_document:true,context:Context::Timeline};
 fn send(d:&mut Dispatcher,edit:Edit,a:Access){let e=Envelope{request_id:1,project_id:d.project().id(),expected_revision:d.revision(),command:Command::Edit(edit)};d.dispatch(e,a).unwrap();}
 send(&mut d,Edit::CreateTrack{composition:c,entity,channel:Channel::Position},access);let track=*d.project().composition(c).unwrap().tracks.keys().next().unwrap();
 for (t,x) in [(0,4.),(1,36.)]{send(&mut d,Edit::CreateKey{composition:c,track,time:Time::new(t,1).unwrap(),value:Value::Position(Vec2::new(x,4.))},access);}
 let file=dir.join("two.flush");flush_io::archive::save(&file,d.project(),None).unwrap();let (reopened,_)=flush_io::archive::load(&file).unwrap();assert_eq!(&reopened,d.project());
 let s=Session::new(1,reopened).unwrap();let Data::Geometry{rows}=s.query(1,Query::GeometryAt{composition:c,time:Time::new(1,2).unwrap()},access).unwrap().data else{panic!()};assert_eq!(rows[0].matrix[4],20.);
 let a=dir.join("a");let b=dir.join("b");flush_engine::export::export_saved(&file,&a,0,24).unwrap();flush_engine::export::export_saved(&file,&b,0,24).unwrap();for i in 0..=24{let name=format!("frame-{i:06}.png");assert_eq!(fs::read(a.join(&name)).unwrap(),fs::read(b.join(&name)).unwrap());}assert_ne!(fs::read(a.join("frame-000000.png")).unwrap(),fs::read(a.join("frame-000024.png")).unwrap());assert!(a.join("COMPLETE").is_file());assert!(flush_engine::export::export_saved(&file,&a,0,24).is_err());assert!(flush_engine::export::export_saved(&file,&dir.join("invalid"),0,25).is_err());
}
