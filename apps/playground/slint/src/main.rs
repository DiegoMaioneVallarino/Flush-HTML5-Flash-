#[path = "../../common/native.rs"] mod native;
use std::{cell::RefCell,rc::Rc,time::{Instant,Duration}};
use slint::{ModelRc,VecModel,Color,SharedString};
slint::include_modules!();
struct State{count:u32,animated:bool,frame:u32,bench:Option<native::Bench>}
fn main()->Result<(),slint::PlatformError>{
 std::env::set_var("SLINT_BACKEND","winit-femtovg");
 let ui=Lab::new()?;let s=Rc::new(native::scene());let state=Rc::new(RefCell::new(State{count:s.default_count,animated:false,frame:0,bench:None}));
 ui.set_scene_width(s.width as f32);ui.set_scene_height(s.height as f32);let bg=native::rgb(&s.background);ui.set_scene_background(Color::from_rgb_u8(bg[0],bg[1],bg[2]));
 ui.set_counts(ModelRc::new(VecModel::from(s.counts.iter().map(|n|SharedString::from(n.to_string())).collect::<Vec<_>>())));ui.set_initial_index(s.counts.iter().position(|n|*n==s.default_count).unwrap_or(0) as i32);
 {let st=state.clone();let sc=s.clone();let weak=ui.as_weak();ui.on_measure(move|idx,animated|{if let (Some(u),Some(&count))=(weak.upgrade(),sc.counts.get(idx as usize)){let mut a=st.borrow_mut();a.count=count;a.animated=animated;a.frame=0;a.bench=Some(native::Bench::new());u.set_running(true);u.set_result("Midiendo…".into());}});}
 {let st=state.clone();let weak=ui.as_weak();ui.on_cancel(move||{st.borrow_mut().bench=None;if let Some(u)=weak.upgrade(){u.set_running(false);u.set_result("Cancelado".into());}});}
 let timer=slint::Timer::default();let weak=ui.as_weak();let sc=s.clone();let st=state.clone();timer.start(slint::TimerMode::Repeated,Duration::from_secs_f64(1.0/s.fps as f64),move||{
  let Some(u)=weak.upgrade() else{return};let begin=Instant::now();let mut a=st.borrow_mut();let shapes=(0..a.count).map(|i|{let r=native::rect_at(&sc,i,a.frame,a.animated);let c=native::rgb(&sc.palette[r.color]);LabRect{x:r.x as f32,y:r.y as f32,w:r.w as f32,h:r.h as f32,tint:Color::from_rgb_u8(c[0],c[1],c[2])}}).collect::<Vec<_>>();
  u.set_shapes(ModelRc::new(VecModel::from(shapes)));let submit=begin.elapsed().as_secs_f64()*1000.;let done=a.bench.as_mut().is_some_and(|b|b.record(&sc,begin,submit));
  if done{let b=a.bench.take().unwrap();let r=b.report("slint","femtovg",a.count,a.animated);println!("FLUSH_LAB {}",r);u.set_result(r.into());u.set_running(false);}
  a.frame=(a.frame+1)%sc.period;
 });ui.run()
}
