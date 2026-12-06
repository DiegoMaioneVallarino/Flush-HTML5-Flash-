#[path = "../../common/native.rs"] mod native;
use eframe::egui;
use std::time::Instant;
struct Lab { s:native::Scene,count:u32,animated:bool,frame:u32,bench:Option<native::Bench>,result:String,note:String }
impl eframe::App for Lab {
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
  let begin=Instant::now();
  egui::TopBottomPanel::top("controls").show(ctx,|ui|{
   ui.horizontal(|ui|{
    ui.heading("FLUSH LAB · egui / wgpu");
    ui.add_enabled_ui(self.bench.is_none(),|ui|{
     egui::ComboBox::from_label("Objetos").selected_text(self.count.to_string()).show_ui(ui,|ui|{for n in &self.s.counts{ui.selectable_value(&mut self.count,*n,n.to_string());}});
     ui.checkbox(&mut self.animated,"Animado");
     if ui.button("Medir").clicked(){self.frame=0;self.bench=Some(native::Bench::new());self.result.clear();}
    });
    if ui.button("Cancelar").clicked(){self.bench=None;}
   });
   ui.horizontal(|ui|{ui.label("Entrada de texto");ui.text_edit_singleline(&mut self.note); if let Some(b)=&self.bench {ui.label(format!("{}/{}",b.ticks,self.s.warmup_frames+self.s.sample_frames));}});
   if !self.result.is_empty(){ui.label(&self.result);if ui.button("Copiar JSON").clicked(){ctx.copy_text(self.result.clone());}}
  });
  let mut submit=0.0;
  egui::CentralPanel::default().show(ctx,|ui|{
   let size=egui::vec2(self.s.width as f32,self.s.height as f32);
   let (area,response)=ui.allocate_exact_size(size,egui::Sense::hover());
   let painter=ui.painter_at(area); let b=native::rgb(&self.s.background);
   let start=Instant::now();painter.rect_filled(area,0.,egui::Color32::from_rgb(b[0],b[1],b[2]));
   for i in 0..self.count {let r=native::rect_at(&self.s,i,self.frame,self.animated);let c=native::rgb(&self.s.palette[r.color]);painter.rect_filled(egui::Rect::from_min_size(area.min+egui::vec2(r.x as f32,r.y as f32),egui::vec2(r.w as f32,r.h as f32)),0.,egui::Color32::from_rgb(c[0],c[1],c[2]));}
   submit=start.elapsed().as_secs_f64()*1000.;
   if let Some(pos)=response.hover_pos(){ui.label(format!("Cursor: {:.0}, {:.0} · presión no medida",pos.x-area.min.x,pos.y-area.min.y));}
  });
  let done=self.bench.as_mut().is_some_and(|b|b.record(&self.s,begin,submit));
  if done {let b=self.bench.take().unwrap();self.result=b.report("egui","wgpu",self.count,self.animated);println!("FLUSH_LAB {}",self.result);}
  self.frame=(self.frame+1)%self.s.period;
  ctx.request_repaint_after(std::time::Duration::from_secs_f64(1.0/self.s.fps as f64));
 }
}
fn main()->eframe::Result<()> {let s=native::scene();let count=s.default_count;let opts=eframe::NativeOptions{renderer:eframe::Renderer::Wgpu,viewport:egui::ViewportBuilder::default().with_inner_size([1100.,760.]),..Default::default()};eframe::run_native("FLUSH Technology Lab",opts,Box::new(|_|Ok(Box::new(Lab{s,count,animated:false,frame:0,bench:None,result:String::new(),note:String::new()}))))}
