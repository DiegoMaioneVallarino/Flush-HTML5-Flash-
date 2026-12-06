//! Editable rectangle, local origin at top left. Radii TL, TR, BR, BL.
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Rectangle {pub width:f64,pub height:f64,pub radii:[f64;4]}
impl Rectangle {
 pub fn valid(self)->bool{self.width.is_finite()&&self.height.is_finite()&&self.width>0.0&&self.height>0.0&&self.width<=1e9&&self.height<=1e9&&self.radii.iter().all(|r|r.is_finite()&&*r>=0.0&&*r<=1e9)}
 /// Common scale preserves proportions when adjacent corners overlap.
 pub fn effective_radii(self)->Option<[f64;4]>{if !self.valid(){return None;}let [a,b,c,d]=self.radii;let mut k=1.0_f64;for (edge,sum) in [(self.width,a+b),(self.height,b+c),(self.width,c+d),(self.height,d+a)]{if sum>0.0{k=k.min(edge/sum);}}Some(self.radii.map(|r|r*k))}
 pub fn svg_path(self)->Option<String>{let [a,b,c,d]=self.effective_radii()?;let w=self.width;let h=self.height;Some(format!("M {a} 0 H {} A {b} {b} 0 0 1 {w} {b} V {} A {c} {c} 0 0 1 {} {h} H {d} A {d} {d} 0 0 1 0 {} V {a} A {a} {a} 0 0 1 {a} 0 Z",w-b,h-c,w-c,h-d))}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn normalize(){let r=Rectangle{width:20.,height:10.,radii:[10.;4]};assert_eq!(r.effective_radii(),Some([5.;4]));assert!(r.svg_path().unwrap().ends_with('Z'));}
#[test]fn reject(){for w in [0.,-1.,f64::NAN,f64::INFINITY]{assert!(!Rectangle{width:w,height:1.,radii:[0.;4]}.valid());}assert!(Rectangle{width:1.,height:1.,radii:[-1.;4]}.svg_path().is_none());}
}

use flush_types::{Vec2,GeometryId,VertexId,SegmentId};
use crate::{VectorPath,Contour,Vertex,CubicSegment,WindingRule,PathError};
/// Authored parameters. Arc angles are degrees clockwise in y-down space.
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize),serde(tag="kind",rename_all="snake_case",deny_unknown_fields))]
#[derive(Debug,Clone,Copy,PartialEq)]
pub enum ShapeKind { Ellipse, Arc{start:f64,sweep:f64}, Polygon{sides:u32,inner_ratio:f64,corner_radius:f64} }
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize),serde(deny_unknown_fields))]
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct ParametricShape {pub width:f64,pub height:f64,pub shape:ShapeKind}
fn lerp(a:Vec2,b:Vec2,t:f64)->Vec2{Vec2::new(a.x+(b.x-a.x)*t,a.y+(b.y-a.y)*t)}
fn line(a:Vec2,b:Vec2)->[Vec2;4]{[a,lerp(a,b,1./3.),lerp(a,b,2./3.),b]}
impl ParametricShape {
 pub fn valid(self)->bool{self.width.is_finite()&&self.height.is_finite()&&self.width>=1.&&self.height>=1.&&self.width<=1e9&&self.height<=1e9&&match self.shape{ShapeKind::Ellipse=>true,ShapeKind::Arc{start,sweep}=>start.is_finite()&&start.abs()<=360.&&sweep.is_finite()&&sweep.abs()>=0.01&&sweep.abs()<360.,ShapeKind::Polygon{sides,inner_ratio,corner_radius}=>(3..=64).contains(&sides)&&(0.05..=1.).contains(&inner_ratio)&&corner_radius.is_finite()&&(0.0..=1e9).contains(&corner_radius)}}
 pub fn name(self)->&'static str{match self.shape{ShapeKind::Ellipse=>"Ellipse",ShapeKind::Arc{..}=>"Arc",ShapeKind::Polygon{inner_ratio,..} if inner_ratio<1.=>"Star",_=>"Polygon"}}
 pub fn closed(self)->bool{!matches!(self.shape,ShapeKind::Arc{..})}
 /// Cubic approximation; arcs are split into spans <= 90 degrees. Rounded
 /// polygon corners use quadratic fillets, not exact circular arcs.
 pub fn curves(self)->Result<Vec<[Vec2;4]>,PathError>{
  if !self.valid(){return Err(PathError::InvalidParameter)}
  let rx=self.width/2.;let ry=self.height/2.;let at=|a:f64,r:f64|Vec2::new(rx+rx*r*a.cos(),ry+ry*r*a.sin());
  match self.shape{
   ShapeKind::Ellipse|ShapeKind::Arc{..}=>{let (start,sweep)=match self.shape{ShapeKind::Arc{start,sweep}=>(start,sweep),_=>(0.,360.)};let n=(sweep.abs()/90.).ceil() as usize;let step=sweep.to_radians()/n as f64;let mut out=Vec::with_capacity(n);for i in 0..n{let a=start.to_radians()+i as f64*step;let b=a+step;let k=4./3.*(step/4.).tan();let p=out.last().map(|c:&[Vec2;4]|c[3]).unwrap_or_else(||at(a,1.));let q=if self.closed()&&i+1==n{out.first().map(|c|c[0]).unwrap_or(p)}else{at(b,1.)};out.push([p,Vec2::new(p.x-k*rx*a.sin(),p.y+k*ry*a.cos()),Vec2::new(q.x+k*rx*b.sin(),q.y-k*ry*b.cos()),q]);}Ok(out)},
   ShapeKind::Polygon{sides,inner_ratio,corner_radius}=>{let n=sides as usize*if inner_ratio<1.{2}else{1};let vertices:Vec<_>=(0..n).map(|i|at(-std::f64::consts::FRAC_PI_2+std::f64::consts::TAU*i as f64/n as f64,if inner_ratio<1.&&i%2==1{inner_ratio}else{1.})).collect();if corner_radius==0.{return Ok((0..n).map(|i|line(vertices[i],vertices[(i+1)%n])).collect())}let cut=|a:Vec2,b:Vec2|{let dist=(a.x-b.x).hypot(a.y-b.y);lerp(a,b,if dist==0.{0.}else{(corner_radius/dist).min(0.49)})};let ins:Vec<_>=(0..n).map(|i|cut(vertices[i],vertices[(i+n-1)%n])).collect();let outs:Vec<_>=(0..n).map(|i|cut(vertices[i],vertices[(i+1)%n])).collect();let mut result=Vec::with_capacity(n*2);for i in 0..n{result.push([ins[i],lerp(ins[i],vertices[i],2./3.),lerp(outs[i],vertices[i],2./3.),outs[i]]);result.push(line(outs[i],ins[(i+1)%n]));}Ok(result)}
  }
 }
 pub fn to_path(self,base:u128)->Result<VectorPath,PathError>{let curves=self.curves()?;let m=curves.len();let n=m+((!self.closed()) as usize);let id=|i:usize|base.checked_add(i as u128).ok_or(PathError::ComplexityLimit);let mut vertices=Vec::with_capacity(n);for i in 0..n{let position=if i==m{curves[m-1][3]}else{curves[i][0]};vertices.push(Vertex{id:VertexId::from_u128(id(1+i)?).map_err(|_|PathError::InvalidParameter)?,position});}let mut segments=Vec::with_capacity(m);for (i,c) in curves.iter().enumerate(){segments.push(CubicSegment{id:SegmentId::from_u128(id(1+n+i)?).map_err(|_|PathError::InvalidParameter)?,from:vertices[i].id,to:vertices[(i+1)%n].id,control1:c[1],control2:c[2]});}VectorPath::new(GeometryId::from_u128(base).map_err(|_|PathError::InvalidParameter)?,WindingRule::NonZero,vec![Contour{closed:self.closed(),vertices,segments}])}
 pub fn id_count(self)->Result<u128,PathError>{let m=self.curves()?.len();Ok((1+2*m+((!self.closed()) as usize)) as u128)}
 /// Verify that the persisted cache matches the authored parameters, allowing
 /// small cross-platform differences in trigonometric implementations.
 pub fn matches_path(self,path:&VectorPath)->bool{let Ok(expected)=self.to_path(path.id().as_u128())else{return false};let close=|a:Vec2,b:Vec2|(a.x-b.x).abs()<=1e-7_f64.max(self.width*1e-12)&&(a.y-b.y).abs()<=1e-7_f64.max(self.height*1e-12);let [a]=expected.contours()else{return false};let [b]=path.contours()else{return false};a.closed==b.closed&&expected.winding()==path.winding()&&a.vertices.len()==b.vertices.len()&&a.segments.len()==b.segments.len()&&a.vertices.iter().zip(&b.vertices).all(|(x,y)|x.id==y.id&&close(x.position,y.position))&&a.segments.iter().zip(&b.segments).all(|(x,y)|x.id==y.id&&x.from==y.from&&x.to==y.to&&close(x.control1,y.control1)&&close(x.control2,y.control2))}
}
#[cfg(test)]mod shapes_tests{use super::*;
fn shape(shape:ShapeKind)->ParametricShape{ParametricShape{width:100.,height:60.,shape}}
#[test]fn ellipse_closed_and_bounds(){let s=shape(ShapeKind::Ellipse);let p=s.to_path(20).unwrap();assert_eq!(p.contours()[0].segments.len(),4);assert!(p.contours()[0].closed);let b=p.bounds().unwrap();assert!(b.min.x.abs()<1e-9&&b.min.y.abs()<1e-9&&(b.max.x-100.).abs()<1e-9&&(b.max.y-60.).abs()<1e-9);assert!(s.matches_path(&p));}
#[test]fn arc_direction_and_open(){for sweep in [-180.,180.]{let s=shape(ShapeKind::Arc{start:0.,sweep});let p=s.to_path(20).unwrap();assert!(!p.contours()[0].closed);assert_eq!(p.contours()[0].vertices.len(),3);assert_eq!(s.id_count().unwrap(),6);assert!(s.matches_path(&p));}}
#[test]fn polygon_star_rounding(){for (ratio,r,n) in [(1.,0.,5),(0.5,0.,10),(0.5,1000.,20)]{let s=shape(ShapeKind::Polygon{sides:5,inner_ratio:ratio,corner_radius:r});let p=s.to_path(20).unwrap();assert_eq!(p.contours()[0].segments.len(),n);assert!(s.matches_path(&p));}}
#[test]fn invalid_parameters(){assert!(shape(ShapeKind::Arc{start:0.,sweep:360.}).to_path(1).is_err());assert!(shape(ShapeKind::Polygon{sides:2,inner_ratio:0.5,corner_radius:0.}).to_path(1).is_err());assert!(shape(ShapeKind::Ellipse).to_path(u128::MAX).is_err());}
}
