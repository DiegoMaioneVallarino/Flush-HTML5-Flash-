//! Authored vector paths (ADR-0010 experimental). No document, renderer or
//! planar arrangement dependencies. All controls are absolute local coordinates.
use flush_types::{GeometryId, SegmentId, Vec2, VertexId};
use std::collections::BTreeSet;

pub const MAX_SEGMENTS: usize = 16_384;
pub const MAX_CONTOURS: usize = 1_024;
pub const MAX_COORDINATE: f64 = 1e9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindingRule { NonZero, EvenOdd }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex { pub id: VertexId, pub position: Vec2 }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicSegment {
    pub id: SegmentId,
    pub from: VertexId,
    pub to: VertexId,
    pub control1: Vec2,
    pub control2: Vec2,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Contour {
    pub closed: bool,
    pub vertices: Vec<Vertex>,
    pub segments: Vec<CubicSegment>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct VectorPath {
    id: GeometryId,
    winding: WindingRule,
    contours: Vec<Contour>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    Empty, ComplexityLimit, InvalidCoordinate, InvalidChain, DuplicateVertex,
    DuplicateSegment, UnknownVertex, UnknownSegment, UnknownContour, InvalidParameter,
}
impl std::fmt::Display for PathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "invalid vector path: {self:?}") }
}
impl std::error::Error for PathError {}

/// The original segment ID survives on the first half. Consumers of a
/// whole-segment selection can expand it to both IDs; parametric selections
/// must remap their parameter using split_t. The caller allocates fresh IDs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitRemap {
    pub original: SegmentId,
    pub first: SegmentId,
    pub second: SegmentId,
    pub inserted_vertex: VertexId,
    pub split_t: f64,
}
impl SplitRemap {
    pub fn map_parameter(self, t: f64) -> Result<(SegmentId, f64), PathError> {
        if !(0.0..=1.0).contains(&t) || !(self.split_t>0.0 && self.split_t<1.0) { return Err(PathError::InvalidParameter); }
        if t <= self.split_t { Ok((self.first, t / self.split_t)) }
        else { Ok((self.second, (t - self.split_t) / (1.0 - self.split_t))) }
    }
}
fn valid_point(p: Vec2) -> bool {
    p.is_finite() && p.x.abs() <= MAX_COORDINATE && p.y.abs() <= MAX_COORDINATE
}
fn mix(a: Vec2, b: Vec2, t: f64) -> Vec2 {
    Vec2::new(a.x * (1.0-t) + b.x*t, a.y * (1.0-t) + b.y*t)
}
fn translate(p: Vec2, delta: Vec2) -> Vec2 { Vec2::new(p.x+delta.x,p.y+delta.y) }
impl CubicSegment {
    /// Exact degree elevation of a line, in the canonical cubic representation.
    pub fn line(id: SegmentId, a: Vertex, b: Vertex) -> Self {
        Self { id, from:a.id, to:b.id, control1:mix(a.position,b.position,1.0/3.0), control2:mix(a.position,b.position,2.0/3.0) }
    }
    /// Exact degree elevation of a quadratic Bézier.
    pub fn quadratic(id: SegmentId, a: Vertex, control: Vec2, b: Vertex) -> Self {
        Self { id, from:a.id, to:b.id, control1:mix(a.position,control,2.0/3.0), control2:mix(b.position,control,2.0/3.0) }
    }
}
impl VectorPath {
    pub fn new(id: GeometryId, winding: WindingRule, contours: Vec<Contour>) -> Result<Self, PathError> {
        let path = Self { id, winding, contours }; path.validate()?; Ok(path)
    }
    pub fn id(&self) -> GeometryId { self.id }
    pub fn winding(&self) -> WindingRule { self.winding }
    pub fn set_winding(&mut self, winding: WindingRule) { self.winding = winding; }
    pub fn contours(&self) -> &[Contour] { &self.contours }
    /// Validate the authored chain, not planar simplicity. Crossing and
    /// coincident curves are legitimate authored input, not yet fill regions.
    pub fn validate(&self) -> Result<(), PathError> {
        if self.contours.is_empty() { return Err(PathError::Empty); }
        if self.contours.len() > MAX_CONTOURS { return Err(PathError::ComplexityLimit); }
        let mut total=0usize; let mut vertices=BTreeSet::new(); let mut segments=BTreeSet::new();
        for c in &self.contours {
            if c.vertices.len() < 2 { return Err(PathError::InvalidChain); }
            let n=c.vertices.len(); let expected=if c.closed {n} else {n-1};
            if c.segments.len()!=expected { return Err(PathError::InvalidChain); }
            total=total.checked_add(expected).ok_or(PathError::ComplexityLimit)?;
            if total>MAX_SEGMENTS { return Err(PathError::ComplexityLimit); }
            for v in &c.vertices {
                if !valid_point(v.position) { return Err(PathError::InvalidCoordinate); }
                if !vertices.insert(v.id) { return Err(PathError::DuplicateVertex); }
            }
            for (i,s) in c.segments.iter().enumerate() {
                if !segments.insert(s.id) { return Err(PathError::DuplicateSegment); }
                if s.from!=c.vertices[i].id || s.to!=c.vertices[(i+1)%n].id { return Err(PathError::InvalidChain); }
                if !valid_point(s.control1)||!valid_point(s.control2) { return Err(PathError::InvalidCoordinate); }
            }
        }
        Ok(())
    }
    fn locate_segment(&self, id: SegmentId) -> Result<(usize,usize),PathError> {
        self.contours.iter().enumerate().find_map(|(ci,c)|c.segments.iter().position(|s|s.id==id).map(|si|(ci,si))).ok_or(PathError::UnknownSegment)
    }
    pub fn evaluate(&self, id: SegmentId, t: f64) -> Result<Vec2,PathError> {
        if !(0.0..=1.0).contains(&t) { return Err(PathError::InvalidParameter); }
        let (ci,si)=self.locate_segment(id)?; let c=&self.contours[ci]; let s=c.segments[si];
        let a=mix(c.vertices[si].position,s.control1,t);
        let b=mix(s.control1,s.control2,t);
        let d=mix(s.control2,c.vertices[(si+1)%c.vertices.len()].position,t);
        Ok(mix(mix(a,b,t),mix(b,d,t),t))
    }
    /// Move an anchor and its incident handles by the same delta, preserving
    /// handle offsets. Validate a temporary copy before replacing the source.
    pub fn move_vertex(&mut self,id:VertexId,position:Vec2)->Result<(),PathError> {
        if !valid_point(position) { return Err(PathError::InvalidCoordinate); }
        let mut candidate=self.clone();
        let c=candidate.contours.iter_mut().find(|c|c.vertices.iter().any(|v|v.id==id)).ok_or(PathError::UnknownVertex)?;
        let v=c.vertices.iter_mut().find(|v|v.id==id).ok_or(PathError::UnknownVertex)?;
        let delta=Vec2::new(position.x-v.position.x,position.y-v.position.y); v.position=position;
        for s in &mut c.segments {
            if s.from==id {s.control1=translate(s.control1,delta);}
            if s.to==id {s.control2=translate(s.control2,delta);}
        }
        candidate.validate()?; *self=candidate; Ok(())
    }
    pub fn set_controls(&mut self,id:SegmentId,first:Vec2,second:Vec2)->Result<(),PathError> {
        if !valid_point(first)||!valid_point(second) {return Err(PathError::InvalidCoordinate);}
        let (ci,si)=self.locate_segment(id)?;
        let s=&mut self.contours[ci].segments[si];s.control1=first;s.control2=second;Ok(())
    }
    /// de Casteljau subdivision, including the closing segment of a contour.
    /// No implicit ID allocation or reuse; freshness across edits is a caller invariant.
    pub fn split_segment(&mut self,id:SegmentId,t:f64,new_vertex:VertexId,new_segment:SegmentId)->Result<SplitRemap,PathError> {
        if !(t>0.0&&t<1.0) {return Err(PathError::InvalidParameter);}
        if self.contours.iter().any(|c|c.vertices.iter().any(|v|v.id==new_vertex)) {return Err(PathError::DuplicateVertex);}
        if self.contours.iter().any(|c|c.segments.iter().any(|s|s.id==new_segment)) {return Err(PathError::DuplicateSegment);}
        if self.contours.iter().map(|c|c.segments.len()).sum::<usize>()>=MAX_SEGMENTS {return Err(PathError::ComplexityLimit);}
        let (ci,si)=self.locate_segment(id)?;let mut candidate=self.clone();let c=&mut candidate.contours[ci];let s=c.segments[si];
        let a=mix(c.vertices[si].position,s.control1,t);let b=mix(s.control1,s.control2,t);let d=mix(s.control2,c.vertices[(si+1)%c.vertices.len()].position,t);
        let e=mix(a,b,t);let f=mix(b,d,t);let p=mix(e,f,t);
        c.vertices.insert(si+1,Vertex{id:new_vertex,position:p});
        c.segments[si]=CubicSegment{id,from:s.from,to:new_vertex,control1:a,control2:e};
        c.segments.insert(si+1,CubicSegment{id:new_segment,from:new_vertex,to:s.to,control1:f,control2:d});
        candidate.validate()?;*self=candidate;
        Ok(SplitRemap{original:id,first:id,second:new_segment,inserted_vertex:new_vertex,split_t:t})
    }
    /// Reversal preserves every ID. A segment parameter t maps to 1-t.
    /// Closed contours retain the first anchor to avoid gratuitous rotation.
    pub fn reverse_contour(&mut self,index:usize)->Result<(),PathError> {
        let c=self.contours.get_mut(index).ok_or(PathError::UnknownContour)?;
        if c.closed {c.vertices[1..].reverse();} else {c.vertices.reverse();}
        c.segments.reverse();for s in &mut c.segments {std::mem::swap(&mut s.from,&mut s.to);std::mem::swap(&mut s.control1,&mut s.control2);}
        debug_assert!(self.validate().is_ok());Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(id:u128,x:f64,y:f64)->Vertex {Vertex{id:VertexId::from_u128(id).unwrap(),position:Vec2::new(x,y)}}
    fn s(id:u128)->SegmentId {SegmentId::from_u128(id).unwrap()}
    fn make(closed:bool)->VectorPath {
        let vertices=vec![v(1,0.,0.),v(2,100.,0.),v(3,100.,100.)];
        let mut segments=vec![CubicSegment::quadratic(s(1),vertices[0],Vec2::new(50.,80.),vertices[1]),CubicSegment::line(s(2),vertices[1],vertices[2])];
        if closed {segments.push(CubicSegment::line(s(3),vertices[2],vertices[0]));}
        VectorPath::new(GeometryId::from_u128(1).unwrap(),WindingRule::NonZero,vec![Contour{closed,vertices,segments}]).unwrap()
    }
    fn near(a:Vec2,b:Vec2){assert!((a.x-b.x).abs()<1e-9&&(a.y-b.y).abs()<1e-9,"{a:?} != {b:?}");}
    #[test]fn open_closed_and_winding(){let mut p=make(false);assert!(p.validate().is_ok());assert!(make(true).validate().is_ok());p.set_winding(WindingRule::EvenOdd);assert_eq!(p.winding(),WindingRule::EvenOdd);}
    #[test]fn rejects_broken_chain(){let mut p=make(true);p.contours[0].segments[2].to=v(99,0.,0.).id;assert_eq!(p.validate(),Err(PathError::InvalidChain));}
    #[test]fn rejects_duplicate_ids_across_contours(){let mut p=make(false);p.contours.push(p.contours[0].clone());assert_eq!(p.validate(),Err(PathError::DuplicateVertex));let mut p=make(true);p.contours[0].segments[2].id=s(1);assert_eq!(p.validate(),Err(PathError::DuplicateSegment));}
    #[test]fn line_and_quadratic_degree_elevation(){let p=make(false);near(p.evaluate(s(1),0.5).unwrap(),Vec2::new(50.,40.));near(p.evaluate(s(2),0.25).unwrap(),Vec2::new(100.,25.));}
    #[test]fn split_preserves_curve_and_remaps_parameters(){let mut p=make(false);let before=p.clone();let remap=p.split_segment(s(1),0.37,v(4,0.,0.).id,s(4)).unwrap();for i in 0..=100{let t=i as f64/100.;let (id,u)=remap.map_parameter(t).unwrap();near(before.evaluate(s(1),t).unwrap(),p.evaluate(id,u).unwrap());}assert_eq!(remap.first,s(1));assert_eq!(p.contours()[0].vertices[1].id,v(4,0.,0.).id);}
    #[test]fn split_closing_segment(){let mut p=make(true);let before=p.clone();let remap=p.split_segment(s(3),0.6,v(4,0.,0.).id,s(4)).unwrap();assert_eq!(p.contours()[0].segments.last().unwrap().to,v(1,0.,0.).id);let (id,t)=remap.map_parameter(0.8).unwrap();near(before.evaluate(s(3),0.8).unwrap(),p.evaluate(id,t).unwrap());assert!(p.validate().is_ok());}
    #[test]fn move_keeps_tangent_offsets(){let mut p=make(false);let before=p.contours()[0].segments.clone();p.move_vertex(v(2,0.,0.).id,Vec2::new(110.,20.)).unwrap();let after=&p.contours()[0].segments;near(after[0].control2,translate(before[0].control2,Vec2::new(10.,20.)));near(after[1].control1,translate(before[1].control1,Vec2::new(10.,20.)));assert_eq!(after[0].control1,before[0].control1);}
    #[test]fn failures_are_atomic(){let mut p=make(false);let before=p.clone();assert_eq!(p.split_segment(s(1),0.,v(4,0.,0.).id,s(4)),Err(PathError::InvalidParameter));assert_eq!(p.split_segment(s(1),0.5,v(2,0.,0.).id,s(4)),Err(PathError::DuplicateVertex));assert_eq!(p.split_segment(s(1),0.5,v(4,0.,0.).id,s(2)),Err(PathError::DuplicateSegment));assert_eq!(p.set_controls(s(1),Vec2::new(f64::NAN,0.),Vec2::ZERO),Err(PathError::InvalidCoordinate));assert_eq!(p.move_vertex(v(99,0.,0.).id,Vec2::ZERO),Err(PathError::UnknownVertex));assert_eq!(p,before);p.set_controls(s(1),Vec2::new(MAX_COORDINATE,0.),Vec2::ZERO).unwrap();let before=p.clone();assert_eq!(p.move_vertex(v(1,0.,0.).id,Vec2::new(1.,0.)),Err(PathError::InvalidCoordinate));assert_eq!(p,before);}
    #[test]fn reversal_preserves_geometry_and_ids(){for closed in [false,true]{let mut p=make(closed);let before=p.clone();p.reverse_contour(0).unwrap();for s in &before.contours()[0].segments{near(before.evaluate(s.id,0.23).unwrap(),p.evaluate(s.id,0.77).unwrap());}p.reverse_contour(0).unwrap();assert_eq!(p,before);}}
    #[test]fn multiple_contours_and_limits(){let mut p=make(true);let mut other=make(true).contours.remove(0);for v in &mut other.vertices{v.id=VertexId::from_u128(v.id.as_u128()+10).unwrap();}for seg in &mut other.segments{seg.id=s(seg.id.as_u128()+10);seg.from=VertexId::from_u128(seg.from.as_u128()+10).unwrap();seg.to=VertexId::from_u128(seg.to.as_u128()+10).unwrap();}p.contours.push(other);assert!(p.validate().is_ok());p.contours.resize(MAX_CONTOURS+1,p.contours[0].clone());assert_eq!(p.validate(),Err(PathError::ComplexityLimit));}
}
