//! Authored vector paths (ADR-0010 experimental). No document, renderer or
//! planar arrangement dependencies. All controls are absolute local coordinates.
use flush_types::{GeometryId, SegmentId, Vec2, VertexId};
use std::collections::BTreeSet;

pub const MAX_SEGMENTS: usize = 16_384;
pub const MAX_CONTOURS: usize = 1_024;
pub const MAX_COORDINATE: f64 = 1e9;

#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindingRule { NonZero, EvenOdd }
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex { pub id: VertexId, pub position: Vec2 }
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicSegment {
    pub id: SegmentId,
    pub from: VertexId,
    pub to: VertexId,
    pub control1: Vec2,
    pub control2: Vec2,
}
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct Contour {
    pub closed: bool,
    pub vertices: Vec<Vertex>,
    pub segments: Vec<CubicSegment>,
}
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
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
    InvalidTolerance, PrecisionLimit,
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
/// Geometric (centerline) bounds, not stroked or transformed bounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveBounds { pub min: Vec2, pub max: Vec2 }
impl CurveBounds {
    fn point(p: Vec2) -> Self { Self { min: p, max: p } }
    fn include(&mut self, p: Vec2) {
        self.min = Vec2::new(self.min.x.min(p.x), self.min.y.min(p.y));
        self.max = Vec2::new(self.max.x.max(p.x), self.max.y.max(p.y));
    }
    pub fn union(mut self, other: Self) -> Self { self.include(other.min); self.include(other.max); self }
}

/// A point on the original segment, including its original parameter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveSample { pub t: f64, pub position: Vec2 }

pub const MAX_FLATTEN_EDGES: usize = 65_536;
pub const MAX_FLATTEN_DEPTH: u8 = 32;

/// Validated cubic in local coordinates, detached from topological identity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier { points: [Vec2; 4] }

fn difference(a: Vec2, b: Vec2) -> Vec2 { Vec2::new(a.x-b.x, a.y-b.y) }
fn scaled(p: Vec2, k: f64) -> Vec2 { Vec2::new(p.x*k, p.y*k) }
fn magnitude(p: Vec2) -> f64 { p.x.hypot(p.y) }
fn parameter(t: f64) -> Result<(), PathError> {
    if (0.0..=1.0).contains(&t) { Ok(()) } else { Err(PathError::InvalidParameter) }
}

// Roots of a*t^2 + b*t + c. Normalize first and avoid cancellation in
// the smaller quadratic root. An identically zero derivative contributes
// no isolated extrema (its coordinate is constant).
fn interior_roots(a: f64, b: f64, c: f64) -> Vec<f64> {
    let scale = a.abs().max(b.abs()).max(c.abs());
    if scale == 0.0 { return Vec::new(); }
    let (a,b,c) = (a/scale,b/scale,c/scale);
    let mut roots = Vec::with_capacity(2);
    if a == 0.0 {
        if b != 0.0 { roots.push(-c/b); }
    } else {
        let disc = b.mul_add(b, -4.0*a*c);
        if disc == 0.0 { roots.push(-b/(2.0*a)); }
        else if disc > 0.0 {
            let q = -0.5*(b + disc.sqrt().copysign(b));
            if q != 0.0 { roots.push(q/a); roots.push(c/q); }
        }
    }
    roots.retain(|t| *t > 0.0 && *t < 1.0);
    roots.sort_by(f64::total_cmp);
    roots.dedup_by(|a,b| *a == *b);
    roots
}

impl CubicBezier {
    pub fn new(points: [Vec2; 4]) -> Result<Self, PathError> {
        if points.iter().copied().all(valid_point) { Ok(Self { points }) }
        else { Err(PathError::InvalidCoordinate) }
    }
    pub fn points(self) -> [Vec2; 4] { self.points }
    fn subdivision(self, t: f64) -> (Self, Self) {
        let [p0,p1,p2,p3] = self.points;
        let (a,b,c) = (mix(p0,p1,t),mix(p1,p2,t),mix(p2,p3,t));
        let (d,e) = (mix(a,b,t),mix(b,c,t));
        let f = mix(d,e,t);
        (Self { points: [p0,a,d,f] }, Self { points: [f,e,c,p3] })
    }
    pub fn split(self, t: f64) -> Result<(Self, Self), PathError> {
        parameter(t)?;
        Ok(self.subdivision(t))
    }
    pub fn evaluate(self, t: f64) -> Result<Vec2, PathError> {
        parameter(t)?;
        Ok(self.subdivision(t).0.points[3])
    }
    pub fn derivative(self, t: f64) -> Result<Vec2, PathError> {
        parameter(t)?;
        let [a,b,c,d] = self.points;
        let (u,v,w) = (difference(b,a),difference(c,b),difference(d,c));
        Ok(scaled(mix(mix(u,v,t),mix(v,w,t),t),3.0))
    }
    pub fn second_derivative(self, t: f64) -> Result<Vec2, PathError> {
        parameter(t)?;
        let [a,b,c,d] = self.points;
        let (u,v,w) = (difference(b,a),difference(c,b),difference(d,c));
        Ok(scaled(mix(difference(v,u),difference(w,v),t),6.0))
    }
    /// No invented direction at a stationary parameter. One-sided tangent
    /// limits at cusps and stationary endpoints are a separate operation.
    pub fn unit_tangent(self, t: f64) -> Result<Option<Vec2>, PathError> {
        let v = self.derivative(t)?;
        let length = magnitude(v);
        Ok(if length == 0.0 { None } else { Some(Vec2::new(v.x/length,v.y/length)) })
    }
    /// Interior roots of x'(t) or y'(t), including stationary inflections.
    /// A constant coordinate has no isolated roots. Results use f64, not
    /// certified interval arithmetic.
    pub fn extrema(self) -> Vec<f64> {
        let [p0,p1,p2,p3] = self.points;
        let (u,v,w) = (difference(p1,p0),difference(p2,p1),difference(p3,p2));
        let mut roots = interior_roots(u.x-2.0*v.x+w.x,2.0*(v.x-u.x),u.x);
        roots.extend(interior_roots(u.y-2.0*v.y+w.y,2.0*(v.y-u.y),u.y));
        roots.sort_by(f64::total_cmp);
        roots.dedup_by(|a,b| *a == *b);
        roots
    }
    /// Analytic extrema and endpoints, up to floating-point rounding.
    pub fn bounds(self) -> CurveBounds {
        let mut bounds = CurveBounds::point(self.points[0]);
        bounds.include(self.points[3]);
        for t in self.extrema() { bounds.include(self.subdivision(t).0.points[3]); }
        bounds
    }
    // Degree-elevated chord has controls at 1/3 and 2/3. The difference
    // curve is itself cubic with zero endpoint controls, so its norm is
    // bounded by the maximum norm of its two interior controls. Unlike
    // distance to an infinite line, this also catches collinear backtracking.
    fn chord_error_bound(self) -> f64 {
        let [a,b,c,d] = self.points;
        magnitude(difference(b,mix(a,d,1.0/3.0)))
            .max(magnitude(difference(c,mix(a,d,2.0/3.0))))
    }
    /// Approximate by parameter-ordered chords, with tolerance in local
    /// units. The real-arithmetic error criterion is pointwise; this f64
    /// implementation reserves a scale-dependent rounding margin but is
    /// not an interval-certified bound. Fail instead of silently degrading
    /// quality when tolerance or resource budgets cannot be met.
    pub fn flatten(self, tolerance: f64, max_edges: usize) -> Result<Vec<CurveSample>, PathError> {
        if !tolerance.is_finite() || tolerance <= 0.0 { return Err(PathError::InvalidTolerance); }
        if max_edges == 0 || max_edges > MAX_FLATTEN_EDGES { return Err(PathError::ComplexityLimit); }
        let scale = self.points.iter().fold(1.0_f64, |s,p| s.max(p.x.abs()).max(p.y.abs()));
        let margin = 128.0*f64::EPSILON*scale;
        if tolerance <= margin { return Err(PathError::PrecisionLimit); }
        let mut samples = vec![CurveSample { t: 0.0, position: self.points[0] }];
        let mut stack = vec![(self,0.0,1.0,0u8)];
        while let Some((curve,lo,hi,depth)) = stack.pop() {
            if curve.chord_error_bound() <= tolerance-margin {
                samples.push(CurveSample { t: hi, position: curve.points[3] });
            } else {
                if depth >= MAX_FLATTEN_DEPTH { return Err(PathError::PrecisionLimit); }
                // Every pending interval needs at least one output edge.
                if samples.len()-1 + stack.len()+2 > max_edges { return Err(PathError::ComplexityLimit); }
                let mid = (lo+hi)*0.5;
                let (left,right) = curve.subdivision(0.5);
                stack.push((right,mid,hi,depth+1));
                stack.push((left,lo,mid,depth+1));
            }
        }
        Ok(samples)
    }
}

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
    pub fn svg_path(&self) -> Result<String, PathError> {
        use std::fmt::Write;
        self.validate()?;
        let mut out=String::new();
        for c in &self.contours {
            let p=c.vertices[0].position;
            write!(&mut out,"M {} {} ",p.x,p.y).unwrap();
            for (i,s) in c.segments.iter().enumerate() {
                let q=c.vertices[(i+1)%c.vertices.len()].position;
                write!(&mut out,"C {} {} {} {} {} {} ",s.control1.x,s.control1.y,s.control2.x,s.control2.y,q.x,q.y).unwrap();
            }
            if c.closed {out.push_str("Z ");}
        }
        Ok(out.trim_end().into())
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
    /// Resolve topology into a validated cubic without modifying the path.
    pub fn curve(&self, id: SegmentId) -> Result<CubicBezier, PathError> {
        let (ci,si) = self.locate_segment(id)?;
        let c = &self.contours[ci]; let s = c.segments[si];
        CubicBezier::new([c.vertices[si].position,s.control1,s.control2,c.vertices[(si+1)%c.vertices.len()].position])
    }
    pub fn evaluate(&self, id: SegmentId, t: f64) -> Result<Vec2,PathError> {
        parameter(t)?;
        self.curve(id)?.evaluate(t)
    }
    pub fn bounds(&self) -> Result<CurveBounds,PathError> {
        let mut result: Option<CurveBounds> = None;
        for c in &self.contours {
            for (i,s) in c.segments.iter().enumerate() {
                let curve = CubicBezier::new([c.vertices[i].position,s.control1,s.control2,c.vertices[(i+1)%c.vertices.len()].position])?;
                let bounds = curve.bounds();
                result = Some(match result { Some(previous) => previous.union(bounds), None => bounds });
            }
        }
        result.ok_or(PathError::Empty)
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
        let curve = CubicBezier::new([c.vertices[si].position,s.control1,s.control2,c.vertices[(si+1)%c.vertices.len()].position])?;
        let (left,right) = curve.split(t)?;
        let l = left.points(); let r = right.points();
        c.vertices.insert(si+1,Vertex{id:new_vertex,position:l[3]});
        c.segments[si]=CubicSegment{id,from:s.from,to:new_vertex,control1:l[1],control2:l[2]};
        c.segments.insert(si+1,CubicSegment{id:new_segment,from:new_vertex,to:s.to,control1:r[1],control2:r[2]});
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

#[cfg(test)]
mod bezier_tests {
    use super::*;
    fn curve(coords: [(f64,f64);4]) -> CubicBezier {
        CubicBezier::new(coords.map(|(x,y)|Vec2::new(x,y))).unwrap()
    }
    fn arch() -> CubicBezier { curve([(0.,0.),(0.,100.),(100.,100.),(100.,0.)]) }
    fn near(a: Vec2, b: Vec2, eps: f64) { assert!(magnitude(difference(a,b))<=eps,"{a:?} != {b:?}"); }
    #[test] fn analytic_arch_bounds() {
        let c=arch(); assert_eq!(c.extrema(),vec![0.5]);
        assert_eq!(c.bounds(),CurveBounds{min:Vec2::ZERO,max:Vec2::new(100.,75.)});
    }
    #[test] fn derivatives_and_tangent() {
        let c=arch(); near(c.derivative(0.).unwrap(),Vec2::new(0.,300.),1e-10);
        near(c.derivative(0.5).unwrap(),Vec2::new(150.,0.),1e-10);
        near(c.second_derivative(0.5).unwrap(),Vec2::new(0.,-600.),1e-10);
        near(c.unit_tangent(0.5).unwrap().unwrap(),Vec2::new(1.,0.),1e-10);
    }
    #[test] fn derivative_matches_finite_difference() {
        let c=arch(); let h=1e-5;
        for i in 1..100 { let t=i as f64/100.; let v=scaled(difference(c.evaluate(t+h).unwrap(),c.evaluate(t-h).unwrap()),0.5/h);near(v,c.derivative(t).unwrap(),1e-6); }
    }
    #[test] fn constant_curve_has_no_direction_or_isolated_extrema() {
        let c=curve([(4.,7.);4]); assert!(c.extrema().is_empty()); assert_eq!(c.unit_tangent(0.5).unwrap(),None);
        assert_eq!(c.bounds().min,c.bounds().max); assert_eq!(c.flatten(0.1,1).unwrap().len(),2);
    }
    #[test] fn closed_endpoints_do_not_hide_excursion() {
        let c=curve([(0.,0.),(100.,100.),(-100.,100.),(0.,0.)]);
        assert!(c.bounds().max.x>20. && c.bounds().min.x< -20.);
        assert!(c.flatten(0.5,1024).unwrap().len()>2);
    }
    #[test] fn collinear_backtracking_is_not_a_flat_chord() {
        let c=curve([(0.,0.),(100.,0.),(-100.,0.),(1.,0.)]);
        assert!(c.extrema().len()>=2); assert!(c.flatten(0.1,4096).unwrap().len()>2);
    }
    #[test] fn straight_line_exactly_one_edge() {
        let c=curve([(0.,0.),(10.,20.),(20.,40.),(30.,60.)]);
        let s=c.flatten(0.001,1).unwrap();assert_eq!(s[0].t,0.);assert_eq!(s[1].t,1.);assert_eq!(s.len(),2);
    }
    #[test] fn adaptive_samples_match_curve_and_error() {
        let c=arch();let loose=c.flatten(4.,4096).unwrap();let fine=c.flatten(0.1,4096).unwrap();assert!(fine.len()>loose.len());
        for pair in fine.windows(2) { let (a,b)=(pair[0],pair[1]);assert!(b.t>a.t);near(a.position,c.evaluate(a.t).unwrap(),1e-10);
            for i in 0..=20 { let t=i as f64/20.;near(mix(a.position,b.position,t),c.evaluate(a.t+(b.t-a.t)*t).unwrap(),0.1+1e-10); }
        } assert_eq!(fine.last().unwrap().position,c.points()[3]);
    }
    #[test] fn analytic_bounds_contain_dense_samples() {
        for k in 0..64 { let k=k as f64;let c=curve([(k,0.),(100.-k,50.+k),(-70.,-k*3.),(10.,30.)]);let b=c.bounds();
            for i in 0..=1000 {let p=c.evaluate(i as f64/1000.).unwrap();assert!(p.x>=b.min.x-1e-9 && p.x<=b.max.x+1e-9 && p.y>=b.min.y-1e-9 && p.y<=b.max.y+1e-9);}
        }
    }
    #[test] fn invalid_parameters_and_budgets() {
        let c=arch();assert_eq!(c.evaluate(f64::NAN),Err(PathError::InvalidParameter));assert_eq!(c.derivative(1.1),Err(PathError::InvalidParameter));
        assert_eq!(c.flatten(0.,1),Err(PathError::InvalidTolerance));assert_eq!(c.flatten(0.1,1),Err(PathError::ComplexityLimit));
        assert_eq!(c.flatten(1e-20,MAX_FLATTEN_EDGES),Err(PathError::PrecisionLimit));assert_eq!(c.flatten(1.,MAX_FLATTEN_EDGES+1),Err(PathError::ComplexityLimit));
        assert_eq!(CubicBezier::new([Vec2::new(f64::INFINITY,0.);4]),Err(PathError::InvalidCoordinate));
    }
    #[test] fn split_preserves_values_and_original_parameter() {
        let c=arch();let (a,b)=c.split(0.3).unwrap();for i in 0..=100 {let t=i as f64/100.;near(a.evaluate(t).unwrap(),c.evaluate(t*0.3).unwrap(),1e-10);near(b.evaluate(t).unwrap(),c.evaluate(0.3+t*0.7).unwrap(),1e-10);}
    }
    #[test] fn path_bounds_resolve_segment_and_union() {
        let vertices=vec![Vertex{id:VertexId::from_u128(1).unwrap(),position:Vec2::ZERO},Vertex{id:VertexId::from_u128(2).unwrap(),position:Vec2::new(100.,0.)},Vertex{id:VertexId::from_u128(3).unwrap(),position:Vec2::new(150.,-30.)}];
        let id=SegmentId::from_u128(1).unwrap();let segments=vec![CubicSegment{id,from:vertices[0].id,to:vertices[1].id,control1:Vec2::new(0.,100.),control2:Vec2::new(100.,100.)},CubicSegment::line(SegmentId::from_u128(2).unwrap(),vertices[1],vertices[2])];
        let p=VectorPath::new(GeometryId::from_u128(1).unwrap(),WindingRule::NonZero,vec![Contour{closed:false,vertices,segments}]).unwrap();
        assert_eq!(p.curve(id).unwrap(),arch());assert_eq!(p.bounds().unwrap(),CurveBounds{min:Vec2::new(0.,-30.),max:Vec2::new(150.,75.)});
        assert_eq!(p.curve(SegmentId::from_u128(99).unwrap()),Err(PathError::UnknownSegment));
    }
}

/// Conservative disk clipping in the coordinate system of this cubic.
/// Keep unresolved boundary cells of diameter <= 0.01 units. Only discard
/// subcurves whose entire control hull is strictly inside the disk.
/// Returned intervals are merged, ordered and refer to the original cubic.
pub fn outside_disk_ranges(curve:CubicBezier,center:Vec2,radius:f64,visits:&mut usize)->Result<Vec<(f64,f64)>,PathError>{
    if !valid_point(center)||!radius.is_finite()||!(0.5..=250.).contains(&radius){return Err(PathError::InvalidTolerance)}
    let margin=1e-7_f64.max(radius*1e-10);
    let mut stack=vec![(curve,0.,1.,0u8)];let mut kept:Vec<(f64,f64)>=Vec::new();
    while let Some((q,a,b,depth))=stack.pop(){
        *visits=visits.checked_add(1).ok_or(PathError::ComplexityLimit)?;if *visits>32768{return Err(PathError::ComplexityLimit)}
        let pts=q.points();let inside=pts.iter().all(|p|(p.x-center.x).hypot(p.y-center.y)<radius-margin);
        if inside{continue}
        let mut bb=CurveBounds::point(pts[0]);for p in pts.iter().skip(1){bb.include(*p);}
        let dx=(bb.min.x-center.x).max(center.x-bb.max.x).max(0.);let dy=(bb.min.y-center.y).max(center.y-bb.max.y).max(0.);
        let outside=dx.hypot(dy)>=radius+margin;
        if outside||(bb.max.x-bb.min.x).hypot(bb.max.y-bb.min.y)<=0.01{
            if let Some(last)=kept.last_mut(){if last.1==a{last.1=b;continue}}
            kept.push((a,b));if kept.len()>64{return Err(PathError::ComplexityLimit)}
        }else{
            if depth>=32{return Err(PathError::PrecisionLimit)}
            let (left,right)=q.split(0.5)?;let mid=(a+b)*0.5;
            stack.push((right,mid,b,depth+1));stack.push((left,a,mid,depth+1));
        }
    }
    Ok(kept)
}

/// Experimental symmetric width along a single straight open segment, measured
/// by fractional local length. Authored centerline and IDs are unchanged.
#[cfg_attr(feature="serde",derive(serde::Serialize,serde::Deserialize))]
#[cfg_attr(feature="serde",serde(deny_unknown_fields))]
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct WidthSample { pub t:f64, pub width:f64 }
impl VectorPath {
    pub fn width_outline(&self, profile:&[WidthSample])->Result<Vec<Vec2>,PathError>{
        if !(2..=64).contains(&profile.len()) || profile.first().map(|p|p.t)!=Some(0.) || profile.last().map(|p|p.t)!=Some(1.) || profile.iter().any(|p|!p.t.is_finite()||!p.width.is_finite()||!(0.1..=500.).contains(&p.width)) || profile.windows(2).any(|p|p[1].t-p[0].t<1e-6) {return Err(PathError::InvalidParameter)}
        let c=self.contours.first().ok_or(PathError::InvalidChain)?;
        if self.contours.len()!=1||c.closed||c.vertices.len()!=2||c.segments.len()!=1{return Err(PathError::InvalidChain)}
        let a=c.vertices[0].position;let b=c.vertices[1].position;let dx=b.x-a.x;let dy=b.y-a.y;let len=dx.hypot(dy);
        if len<1e-6{return Err(PathError::InvalidChain)}
        let ux=dx/len;let uy=dy/len;
        let mut last=0.;for q in [c.segments[0].control1,c.segments[0].control2]{let x=q.x-a.x;let y=q.y-a.y;let d=x*ux+y*uy;if (x*uy-y*ux).abs()>1e-7*len.max(1.)||d<last-1e-7*len||d>len+1e-7*len{return Err(PathError::InvalidChain)}last=d;}
        let at=|p:&WidthSample,sign:f64|Vec2::new(a.x+dx*p.t-sign*uy*p.width/2.,a.y+dy*p.t+sign*ux*p.width/2.);
        let out:Vec<_>=profile.iter().map(|p|at(p,1.)).chain(profile.iter().rev().map(|p|at(p,-1.))).collect();
        if out.iter().any(|p|!valid_point(*p)){return Err(PathError::InvalidCoordinate)}Ok(out)
    }
}
