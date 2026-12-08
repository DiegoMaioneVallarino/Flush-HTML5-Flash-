//! Bounded reference CPU rasterizer for canonical paths. Not a production GPU backend.
use std::io;
use flush_geometry::{CubicBezier,VectorPath,WidthSample,WindingRule};
use flush_types::{BlendMode,Color,GradientKind,GradientSpread,LineCap,LineJoin,Paint,StrokeSpec,Vec2};
use crate::sequence::{invalid,over,composite,MAX_WORK};

const MAX_EDGES:usize=16_384;
const MAX_COORD:f64=1e12;
const SAMPLES:[(f64,f64);4]=[(0.25,0.25),(0.75,0.25),(0.25,0.75),(0.75,0.75)];
#[derive(Debug,Clone)]
pub struct PathRow {pub path:VectorPath,pub matrix:[f64;6],pub fill:Paint,pub stroke:StrokeSpec,pub profile:Vec<WidthSample>,pub opacity:f64,pub blend:BlendMode}
struct Ring{points:Vec<Vec2>,closed:bool}
fn err(s:&str)->io::Error{invalid(s)}
fn sub(a:Vec2,b:Vec2)->Vec2{Vec2::new(a.x-b.x,a.y-b.y)}
fn dot(a:Vec2,b:Vec2)->f64{a.x*b.x+a.y*b.y}
fn dist2(a:Vec2,b:Vec2)->f64{let d=sub(a,b);dot(d,d)}
fn cross(a:Vec2,b:Vec2)->f64{a.x*b.y-a.y*b.x}

pub(crate) fn sample(p:Paint,q:Vec2,min:Vec2,max:Vec2)->Option<Color>{
 match p {Paint::None=>None,Paint::Solid(c)=>Some(c),Paint::Gradient(g)=>{
  let x=(q.x-min.x)/(max.x-min.x)-g.start.x;let y=(q.y-min.y)/(max.y-min.y)-g.start.y;
  let d=sub(g.end,g.start);let t=match g.kind{GradientKind::Linear=>(x*d.x+y*d.y)/dot(d,d),GradientKind::Radial=>x.hypot(y)/d.x.hypot(d.y)};
  let t=match g.spread{GradientSpread::Pad=>t.clamp(0.,1.),GradientSpread::Repeat=>t.rem_euclid(1.),GradientSpread::Reflect=>1.-(t.rem_euclid(2.)-1.).abs()};
  let [a,b]=g.colors;let mix=|x:f64,y:f64|x+(y-x)*t;Some(Color{r:mix(a.r,b.r),g:mix(a.g,b.g),b:mix(a.b,b.b),a:mix(a.a,b.a)})
 }}
}
fn winding(rings:&[Ring],p:Vec2,rule:WindingRule)->bool{
 let mut n=0i32;
 for r in rings {if !r.closed{continue;}for e in r.points.windows(2){let (a,b)=(e[0],e[1]);let side=cross(sub(b,a),sub(p,a));if a.y<=p.y&&b.y>p.y&&side>0.{n+=1;}else if b.y<=p.y&&a.y>p.y&&side<0.{n-=1;}}}
 match rule{WindingRule::NonZero=>n!=0,WindingRule::EvenOdd=>n%2!=0}
}
fn triangle(p:Vec2,a:Vec2,b:Vec2,c:Vec2)->bool{
 let area=cross(sub(b,a),sub(c,a));if area.abs()<1e-24{return false;}
 let v=[cross(sub(b,a),sub(p,a)),cross(sub(c,b),sub(p,b)),cross(sub(a,c),sub(p,c))];
 v.iter().all(|x|*x>=0.)||v.iter().all(|x|*x<=0.)
}
fn join_hit(p:Vec2,prev:Vec2,v:Vec2,next:Vec2,r:f64,join:LineJoin)->bool{
 if join==LineJoin::Round{return dist2(p,v)<=r*r;}
 let a=sub(v,prev);let b=sub(next,v);let la=dot(a,a).sqrt();let lb=dot(b,b).sqrt();if la<=1e-12||lb<=1e-12{return false;}
 let u=Vec2::new(a.x/la,a.y/la);let w=Vec2::new(b.x/lb,b.y/lb);let turn=cross(u,w);if turn.abs()<1e-12{return false;}
 let sign=turn.signum();let x=Vec2::new(v.x+sign*u.y*r,v.y-sign*u.x*r);let y=Vec2::new(v.x+sign*w.y*r,v.y-sign*w.x*r);
 if triangle(p,v,x,y){return true;}
 if join==LineJoin::Miter{let t=cross(sub(y,x),w)/turn;let m=Vec2::new(x.x+t*u.x,x.y+t*u.y);if dist2(m,v)<=16.*r*r{return triangle(p,x,m,y);}}
 false
}
fn stroke_hit(rings:&[Ring],p:Vec2,r:f64,cap:LineCap,join:LineJoin)->bool{
 for ring in rings{let n=ring.points.len();for (i,e) in ring.points.windows(2).enumerate(){
  let a=e[0];let b=e[1];let d=sub(b,a);let l2=dot(d,d);if l2<=1e-24{continue;}
  let len=l2.sqrt();let v=sub(p,a);let t=dot(v,d)/l2;let lo=if !ring.closed&&i==0&&cap==LineCap::Square{-r/len}else{0.};let hi=if !ring.closed&&i+2==n&&cap==LineCap::Square{1.+r/len}else{1.};
  if t>=lo&&t<=hi&&cross(v,d).abs()<=r*len{return true;}
 }
 // Apply joins to the flattened polyline; closed contours repeat the first point.
 for i in 1..n-1{if join_hit(p,ring.points[i-1],ring.points[i],ring.points[i+1],r,join){return true;}}
 if ring.closed{if join_hit(p,ring.points[n-2],ring.points[0],ring.points[1],r,join){return true;}}
 else if cap==LineCap::Round&&(dist2(p,ring.points[0])<=r*r||dist2(p,ring.points[n-1])<=r*r){return true;}
 }false
}
fn flatten(row:&PathRow,scale:f64)->io::Result<Vec<Ring>>{
 let mut rings=Vec::new();let mut remaining=MAX_EDGES;
 for c in row.path.contours(){let mut points=vec![c.vertices[0].position];for (i,s) in c.segments.iter().enumerate(){
  let a=c.vertices[i].position;let b=c.vertices[(i+1)%c.vertices.len()].position;
  let curve=CubicBezier::new([a,s.control1,s.control2,b]).map_err(|_|err("invalid cubic"))?;
  let samples=curve.flatten(0.125/scale,remaining).map_err(|_|err("vector flatten precision or edge budget"))?;
  remaining-=samples.len()-1;for p in samples.into_iter().skip(1){if points.last()!=Some(&p.position){points.push(p.position);}}
 }if points.len()<2||(c.closed&&points.len()<3){return Err(err("degenerate stroke or contour"));}rings.push(Ring{points,closed:c.closed});}
 Ok(rings)
}
/// Rasterize one path over an existing RGBA8 buffer. Work budget is shared by all rows.
pub(crate) fn paint_path(width:u32,height:u32,out:&mut [u8],row:&PathRow,work:&mut u64)->io::Result<()> {
 row.path.validate().map_err(|_|err("invalid path"))?;
 if !row.fill.is_valid()||!row.stroke.is_valid()||row.stroke.width>MAX_COORD||!(0. ..=1.).contains(&row.opacity)||row.blend!=BlendMode::Normal||!row.matrix.iter().all(|x|x.abs()<=MAX_COORD){return Err(err("unsupported path appearance or matrix"));}
 let [a,b,c,d,e,f]=row.matrix;let det=a*d-b*c;let scale=a.hypot(b)+c.hypot(d);
 if !det.is_finite()||det.abs()<1e-12||!scale.is_finite()||scale<=0.{return Err(err("singular path transform"));}
 let has_stroke=row.stroke.paint!=Paint::None&&row.stroke.width>0.;
 if row.fill!=Paint::None&&row.path.contours().iter().any(|c|!c.closed){return Err(err("open contour fill unsupported"));}
 let mut bounds=row.path.bounds().map_err(|_|err("path bounds"))?;
 let (rings,fill,stroke)=if !row.profile.is_empty(){
  if row.fill!=Paint::None||!has_stroke||row.stroke.cap!=LineCap::Butt{return Err(err("unsupported width profile appearance"));}
  let mut points=row.path.width_outline(&row.profile).map_err(|_|err("invalid width profile"))?;
  for p in &points{bounds.min.x=bounds.min.x.min(p.x);bounds.min.y=bounds.min.y.min(p.y);bounds.max.x=bounds.max.x.max(p.x);bounds.max.y=bounds.max.y.max(p.y);}points.push(points[0]);
  (vec![Ring{points,closed:true}],row.stroke.paint,false)
 }else{
  (flatten(row,scale)?,row.fill,has_stroke)
 };
 if matches!(fill,Paint::Gradient(_))&&(bounds.max.x<=bounds.min.x||bounds.max.y<=bounds.min.y){return Err(err("degenerate gradient bounds"));}
 let s=if stroke{row.stroke.width*0.5*4.+0.125/scale}else{0.125/scale};
 let corners=[(bounds.min.x-s,bounds.min.y-s),(bounds.max.x+s,bounds.min.y-s),(bounds.min.x-s,bounds.max.y+s),(bounds.max.x+s,bounds.max.y+s)].map(|(x,y)|(a*x+c*y+e,b*x+d*y+f));
 if corners.iter().any(|(x,y)|!x.is_finite()||!y.is_finite()){return Err(err("path bounds overflow"));}
 let x0=corners.iter().map(|p|p.0).fold(f64::INFINITY,f64::min).floor().clamp(0.,width as f64) as u32;
 let y0=corners.iter().map(|p|p.1).fold(f64::INFINITY,f64::min).floor().clamp(0.,height as f64) as u32;
 let x1=corners.iter().map(|p|p.0).fold(f64::NEG_INFINITY,f64::max).ceil().clamp(0.,width as f64) as u32;
 let y1=corners.iter().map(|p|p.1).fold(f64::NEG_INFINITY,f64::max).ceil().clamp(0.,height as f64) as u32;
 let edges=rings.iter().map(|r|r.points.len() as u64).sum::<u64>().max(1);
 let cost=u64::from(x1-x0).checked_mul(u64::from(y1-y0)).and_then(|x|x.checked_mul(4*edges*(if stroke{4}else{1}))).ok_or_else(||err("vector paint budget"))?;
 *work=work.checked_add(cost).filter(|v|*v<=MAX_WORK).ok_or_else(||err("vector paint budget"))?;
 for y in y0..y1{for x in x0..x1{
  let mut acc=[0.;4];
  for (sx,sy) in SAMPLES{let u=x as f64+sx-e;let v=y as f64+sy-f;let q=Vec2::new((d*u-c*v)/det,(-b*u+a*v)/det);let mut src=[0.;4];
   if fill!=Paint::None&&winding(&rings,q,row.path.winding()){if let Some(p)=sample(fill,q,bounds.min,bounds.max){src=over(src,p);}}
   if stroke&&stroke_hit(&rings,q,row.stroke.width/2.,row.stroke.cap,row.stroke.join){if let Some(p)=sample(row.stroke.paint,q,bounds.min,bounds.max){src=over(src,p);}}
   for j in 0..3{acc[j]+=src[j]*src[3];}acc[3]+=src[3];
  }
  if acc[3]>0.{let src=[acc[0]/acc[3],acc[1]/acc[3],acc[2]/acc[3],acc[3]*row.opacity/4.];composite(out,(y as usize*width as usize+x as usize)*4,src);}
 }} Ok(())
}
