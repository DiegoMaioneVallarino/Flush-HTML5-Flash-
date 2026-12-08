use std::{fs,io,path::Path};
use flush_types::{Paint,BlendMode,LineJoin,Color,Vec2};
use crate::vector::{PathRow,paint_path,sample};
#[derive(Debug,Clone)]
pub enum DrawRow { Rectangle(Rect), Path(PathRow) }
#[derive(Debug,Clone,Copy)]
pub struct Rect {pub width:f64,pub height:f64,pub radii:[f64;4],pub matrix:[f64;6],pub fill:Paint,pub stroke:Paint,pub stroke_width:f64,pub join:LineJoin,pub opacity:f64,pub blend:BlendMode}
pub(crate) const MAX_WORK:u64=134_217_728;
pub const MAX_FRAMES:u64=600;
pub const MAX_SEQUENCE_PIXELS:u64=500_000_000;
pub(crate) fn invalid(s:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidData,s)}
fn inside(x:f64,y:f64,w:f64,h:f64,r:[f64;4])->bool{
 if x<0.||y<0.||x>=w||y>=h{return false;}
 let corners=[(r[0],r[0],x<r[0]&&y<r[0]),(w-r[1],r[1],x>w-r[1]&&y<r[1]),(w-r[2],h-r[2],x>w-r[2]&&y>h-r[2]),(r[3],h-r[3],x<r[3]&&y>h-r[3])];
 for (i,(cx,cy,active)) in corners.into_iter().enumerate(){if active&&(x-cx).powi(2)+(y-cy).powi(2)>r[i]*r[i]{return false;}}true
}
pub(crate) fn over(dst:[f64;4],src:Color)->[f64;4]{let a=src.a+dst[3]*(1.-src.a);if a==0.{return [0.;4]}[(src.r*src.a+dst[0]*dst[3]*(1.-src.a))/a,(src.g*src.a+dst[1]*dst[3]*(1.-src.a))/a,(src.b*src.a+dst[2]*dst[3]*(1.-src.a))/a,a]}
pub(crate) fn composite(out:&mut [u8],i:usize,src:[f64;4]){
 if src[3]==0.{return;}let dst=[out[i] as f64/255.,out[i+1] as f64/255.,out[i+2] as f64/255.,out[i+3] as f64/255.];
 let result=over(dst,Color{r:src[0],g:src[1],b:src[2],a:src[3]});for j in 0..4{out[i+j]=(result[j].clamp(0.,1.)*255.).round() as u8;}
}
/// Retains the original rectangle reference behavior and API.
pub fn raster(width:u32,height:u32,rows:&[Rect])->io::Result<Vec<u8>>{
 if rows.len()>2048{return Err(invalid("rectangle count"));}
 raster_scene(width,height,&rows.iter().copied().map(DrawRow::Rectangle).collect::<Vec<_>>())
}
/// Mixed geometry, painter order, shared frame work budget; no partial frame returned.
pub fn raster_scene(width:u32,height:u32,rows:&[DrawRow])->io::Result<Vec<u8>>{
 let pixels=u64::from(width)*u64::from(height);if pixels==0||pixels>flush_render::MAX_PIXELS||rows.len()>2048{return Err(invalid("surface/row limit"));}
 let len=(pixels*4) as usize;let mut out=Vec::new();out.try_reserve_exact(len).map_err(|_|invalid("frame allocation"))?;out.resize(len,0u8);let mut work=0u64;
 for row in rows {match row{DrawRow::Rectangle(r)=>paint_rect(width,height,&mut out,r,&mut work)?,DrawRow::Path(p)=>paint_path(width,height,&mut out,p,&mut work)?}}
 Ok(out)
}
fn paint_rect(width:u32,height:u32,out:&mut [u8],r:&Rect,work:&mut u64)->io::Result<()> {
  if ![r.width,r.height,r.stroke_width,r.opacity].iter().chain(r.radii.iter()).chain(r.matrix.iter()).all(|v|v.is_finite())||r.width<=0.||r.height<=0.||r.stroke_width<0.||!(0. ..=1.).contains(&r.opacity)||r.radii.iter().any(|x|*x<0.)||!r.fill.is_valid()||!r.stroke.is_valid()||r.blend!=BlendMode::Normal{return Err(invalid("unsupported or invalid appearance"));}
  if matches!(r.stroke,Paint::Gradient(_)){return Err(invalid("gradient stroke unsupported"));}
  let stroke=r.stroke!=Paint::None&&r.stroke_width>0.;if stroke&&r.join==LineJoin::Bevel{return Err(invalid("bevel stroke unsupported"));}
  let s=if stroke{r.stroke_width/2.}else{0.};let [a,b,c,d,e,f]=r.matrix;let det=a*d-b*c;if !det.is_finite()||det.abs()<1e-12{return Err(invalid("singular transform"));}
  let corners=[(-s,-s),(r.width+s,-s),(-s,r.height+s),(r.width+s,r.height+s)].map(|(x,y)|(a*x+c*y+e,b*x+d*y+f));
  if corners.iter().any(|(x,y)|!x.is_finite()||!y.is_finite()){return Err(invalid("invalid bounds"));}
  let x0=corners.iter().map(|p|p.0).fold(f64::INFINITY,f64::min).floor().clamp(0.,width as f64) as u32;
  let y0=corners.iter().map(|p|p.1).fold(f64::INFINITY,f64::min).floor().clamp(0.,height as f64) as u32;
  let x1=corners.iter().map(|p|p.0).fold(f64::NEG_INFINITY,f64::max).ceil().clamp(0.,width as f64) as u32;
  let y1=corners.iter().map(|p|p.1).fold(f64::NEG_INFINITY,f64::max).ceil().clamp(0.,height as f64) as u32;
  *work=work.checked_add(u64::from(x1-x0)*u64::from(y1-y0)).filter(|v|*v<=MAX_WORK).ok_or_else(||invalid("frame paint budget"))?;
  let outer=r.radii.map(|v|if v==0.&&r.join==LineJoin::Miter{0.}else{v+s});let inner=r.radii.map(|v|(v-s).max(0.));
  for y in y0..y1{for x in x0..x1{let u=x as f64+0.5-e;let v=y as f64+0.5-f;let lx=(d*u-c*v)/det;let ly=(-b*u+a*v)/det;let mut src=[0.;4];
   if inside(lx,ly,r.width,r.height,r.radii){if let Some(p)=sample(r.fill,Vec2::new(lx,ly),Vec2::ZERO,Vec2::new(r.width,r.height)){src=over(src,p);}}
   if stroke&&inside(lx+s,ly+s,r.width+2.*s,r.height+2.*s,outer)&&!inside(lx-s,ly-s,r.width-2.*s,r.height-2.*s,inner){if let Paint::Solid(p)=r.stroke{src=over(src,p);}}
   src[3]*=r.opacity;if src[3]==0.{continue;}let i=((y as usize*width as usize+x as usize)*4) as usize;
   composite(out,i,src);
  }} Ok(())
}
/// New directory only. Each image is completed before the next. On failure remove only
/// files created by this invocation; no overwrite or recursive deletion. COMPLETE is last.
pub fn write_sequence<F>(dir:&Path,width:u32,height:u32,first:u64,last:u64,mut sample:F)->io::Result<()> where F:FnMut(u64)->io::Result<Vec<Rect>>{
 write_frames(dir,width,height,first,last,|frame|raster(width,height,&sample(frame)?))
}
pub fn write_scene_sequence<F>(dir:&Path,width:u32,height:u32,first:u64,last:u64,mut sample:F)->io::Result<()> where F:FnMut(u64)->io::Result<Vec<DrawRow>>{
 write_frames(dir,width,height,first,last,|frame|raster_scene(width,height,&sample(frame)?))
}
fn write_frames<F>(dir:&Path,width:u32,height:u32,first:u64,last:u64,mut render:F)->io::Result<()> where F:FnMut(u64)->io::Result<Vec<u8>>{
 let count=last.checked_sub(first).and_then(|n|n.checked_add(1)).ok_or_else(||invalid("invalid frame range"))?;
 if width==0||height==0||count>MAX_FRAMES||u64::from(width)*u64::from(height)>flush_render::MAX_PIXELS||u64::from(width)*u64::from(height)*count>MAX_SEQUENCE_PIXELS{return Err(invalid("sequence budget"));}
 fs::create_dir(dir)?;let mut created=Vec::new();let result=(||{for frame in first..=last{let rgba=render(frame)?;let path=dir.join(format!("frame-{frame:06}.png"));let file=fs::OpenOptions::new().write(true).create_new(true).open(&path)?;created.push(path);flush_render::write_rgba_png(width,height,&rgba,file).map_err(|e|invalid(&e.to_string()))?;}let path=dir.join("COMPLETE");let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&path)?;created.push(path);use std::io::Write;writeln!(file,"frames {first}..={last}")?;file.sync_all()?;Ok(())})();
 if result.is_err(){for f in created.iter().rev(){let _=fs::remove_file(f);}let _=fs::remove_dir(dir);}result
}
#[cfg(test)]mod tests{use super::*;fn rect()->Rect{Rect{width:2.,height:2.,radii:[0.;4],matrix:[1.,0.,0.,1.,1.,1.],fill:Paint::Solid(Color{r:1.,g:0.,b:0.,a:1.}),stroke:Paint::None,stroke_width:0.,join:LineJoin::Miter,opacity:0.5,blend:BlendMode::Normal}}
 #[test]fn pixels_and_alpha(){let p=raster(4,4,&[rect()]).unwrap();assert_eq!(&p[0..4],&[0,0,0,0]);assert_eq!(&p[20..24],&[255,0,0,128]);let p=raster(4,4,&[rect(),rect()]).unwrap();assert_eq!(&p[20..24],&[255,0,0,192]);}
 #[test]fn reflected_and_unsupported(){let mut r=rect();r.matrix=[-1.,0.,0.,1.,3.,1.];assert_eq!(raster(4,4,&[r]).unwrap(),raster(4,4,&[rect()]).unwrap());r.blend=BlendMode::Multiply;assert!(raster(4,4,&[r]).is_err());}
 #[test]fn rounded_and_stroke(){let mut r=rect();r.width=8.;r.height=8.;r.radii=[4.;4];r.matrix=[1.,0.,0.,1.,0.,0.];let p=raster(10,10,&[r]).unwrap();assert_eq!(p[3],0);assert_eq!(p[(4*10+4)*4+3],128);r.stroke=Paint::Solid(Color::BLACK);r.stroke_width=2.;assert!(raster(10,10,&[r]).is_ok());}
 #[test]fn rectangle_gradient_is_supported(){use flush_types::{GradientSpec,GradientKind,GradientSpread,Vec2};let mut r=rect();r.fill=Paint::Gradient(GradientSpec{kind:GradientKind::Linear,start:Vec2::ZERO,end:Vec2::ONE,colors:[Color::BLACK,Color::BLACK],spread:GradientSpread::Pad});assert_eq!(&raster(4,4,&[r]).unwrap()[20..24],&[0,0,0,128]);}
}
