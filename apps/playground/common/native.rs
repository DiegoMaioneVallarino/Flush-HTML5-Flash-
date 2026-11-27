//! Lab-only workload, deliberately independent of the production document.
use serde::Deserialize;
use std::time::Instant;
#[derive(Clone, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Scene {
 pub width: u32, pub height: u32, pub background: String, pub palette: Vec<String>,
 pub counts: Vec<u32>, pub default_count: u32, pub period: u32, pub fps: u32,
 pub warmup_frames: usize, pub sample_frames: usize,
}
pub fn scene() -> Scene { serde_json::from_str(include_str!("../../../fixtures/lab/escena-base.json")).expect("valid fixture") }
#[derive(Debug, PartialEq)]
pub struct Rect { pub x:u32,pub y:u32,pub w:u32,pub h:u32,pub color:usize }
pub fn rect_at(s:&Scene,i:u32,frame:u32,animated:bool)->Rect {
 let t=if animated {frame%s.period}else{0}; let w=8+i%35; let h=8+(i*7)%29;
 Rect{x:(i*73+t*(1+i%3))%(s.width-w),y:(i*47+t*(1+i%2))%(s.height-h),w,h,color:i as usize%s.palette.len()}
}
pub fn rgb(s:&str)->[u8;3] { let n=u32::from_str_radix(s.trim_start_matches('#'),16).unwrap(); [(n>>16) as u8,(n>>8) as u8,n as u8] }
pub fn percentiles(v:&[f64])->serde_json::Value { let mut a=v.to_vec(); a.sort_by(f64::total_cmp); let f=|p:f64| if a.is_empty(){None}else{Some(a[((a.len() as f64*p).ceil() as usize).saturating_sub(1)])}; serde_json::json!({"p50":f(0.5),"p95":f(0.95),"p99":f(0.99)}) }
pub struct Bench { pub ticks:usize, pub previous:Option<Instant>, pub intervals:Vec<f64>,pub submit:Vec<f64> }
impl Bench {
 pub fn new()->Self{Self{ticks:0,previous:None,intervals:vec![],submit:vec![]}}
 pub fn record(&mut self,s:&Scene,begin:Instant,submit_ms:f64)->bool{
  if self.ticks>=s.warmup_frames+s.sample_frames{return false;}
  if self.ticks>=s.warmup_frames { if let Some(prev)=self.previous {self.intervals.push(begin.duration_since(prev).as_secs_f64()*1000.0);} self.submit.push(submit_ms); }
  self.previous=Some(begin);self.ticks+=1; self.ticks==s.warmup_frames+s.sample_frames
 }
 pub fn report(&self,host:&str,backend:&str,count:u32,animated:bool)->String{serde_json::json!({"candidate":host,"backend":backend,"count":count,"animated":animated,"samples":self.submit.len(),"callback_interval_ms":percentiles(&self.intervals),"cpu_submit_ms":percentiles(&self.submit),"os":std::env::consts::OS,"arch":std::env::consts::ARCH}).to_string()}
}
#[cfg(test)] mod tests {use super::*; #[test] fn sample(){let s=scene();assert_eq!(rect_at(&s,0,0,false),Rect{x:0,y:0,w:8,h:8,color:0});assert_eq!(rect_at(&s,1,10,true),Rect{x:93,y:67,w:9,h:15,color:1});assert_eq!(rect_at(&s,1,0,true),rect_at(&s,1,240,true));}}
