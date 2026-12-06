//! V04 experiment: pairwise cubic contact candidates, not a planar arrangement.
//! All coordinates must be expressed in the same coordinate system. The search
//! uses convex-hull rejection and bounded parameter subdivision in f64; it is
//! not a certified root isolator. Candidate boxes can include near misses.
use crate::{CubicBezier, PathError, SplitRemap, VectorPath};
use flush_types::{SegmentId, Vec2, VertexId};

const MAX_VISITS: usize = 262_144;
const MAX_LEAVES: usize = 2_048;
const MAX_DEPTH: u8 = 64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntersectionOptions {
    pub spatial_tolerance: f64,
    pub parameter_tolerance: f64,
    pub max_visits: usize,
}
impl Default for IntersectionOptions {
    fn default() -> Self {
        Self { spatial_tolerance: 1e-6, parameter_tolerance: 1e-5, max_visits: MAX_VISITS }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionError {
    InvalidOptions, PrecisionLimit, BudgetExceeded, DegenerateCurve,
    InvalidSplit, Path(PathError),
}
impl From<PathError> for IntersectionError {
    fn from(e: PathError) -> Self { Self::Path(e) }
}
impl std::fmt::Display for IntersectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "curve contact: {self:?}") }
}
impl std::error::Error for IntersectionError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParameterRange { pub lo: f64, pub hi: f64 }
impl ParameterRange {
    fn width(self) -> f64 { self.hi-self.lo }
    fn mid(self) -> f64 { (self.lo+self.hi)*0.5 }
    fn halves(self) -> (Self, Self) {
        let mid=self.mid(); (Self {lo:self.lo,hi:mid}, Self {lo:mid,hi:self.hi})
    }
    fn overlaps(self, other: Self) -> bool { self.lo <= other.hi && other.lo <= self.hi }
    fn union(self, other: Self) -> Self { Self {lo:self.lo.min(other.lo),hi:self.hi.max(other.hi)} }
    fn clamp(self, t: f64) -> f64 { t.clamp(self.lo,self.hi) }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactKind { TransverseCandidate, TangentOrStationaryCandidate, EndpointCandidate, Unresolved }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveContact {
    pub a_range: ParameterRange,
    pub b_range: ParameterRange,
    pub t: f64,
    pub u: f64,
    /// Midpoint of the two evaluated positions, not a welded vertex.
    pub position: Vec2,
    pub residual: f64,
    /// Whether the representative meets the caller's spatial residual tolerance.
    /// This is not proof of a root. Classification is stricter (rounding margin).
    pub within_tolerance: bool,
    pub kind: ContactKind,
}
#[derive(Debug, Clone, PartialEq)]
pub enum CurveContacts {
    Candidates(Vec<CurveContact>),
    /// Exact equality of the four controls, in the same or reverse order.
    /// Other types of overlapping parameterizations are not certified.
    Identical { reversed: bool },
}
#[derive(Clone, Copy)]
struct Cell { a: ParameterRange, b: ParameterRange }
impl Cell {
    fn overlaps(self, other: Self) -> bool { self.a.overlaps(other.a) && self.b.overlaps(other.b) }
    fn union(self, other: Self) -> Self { Self {a:self.a.union(other.a),b:self.b.union(other.b)} }
}
fn diff(a: Vec2,b: Vec2) -> Vec2 { Vec2::new(a.x-b.x,a.y-b.y) }
fn dot(a: Vec2,b: Vec2) -> f64 { a.x*b.x+a.y*b.y }
fn cross(a: Vec2,b: Vec2) -> f64 { a.x*b.y-a.y*b.x }
fn norm(a: Vec2) -> f64 { a.x.hypot(a.y) }
fn hull(c: CubicBezier) -> (Vec2,Vec2) {
    let p=c.points(); let mut lo=p[0];let mut hi=p[0];
    for q in &p[1..] { lo.x=lo.x.min(q.x);lo.y=lo.y.min(q.y);hi.x=hi.x.max(q.x);hi.y=hi.y.max(q.y); }
    (lo,hi)
}
fn hulls_overlap(a:CubicBezier,b:CubicBezier,margin:f64)->bool {
    let (al,ah)=hull(a);let (bl,bh)=hull(b);
    al.x<=bh.x+margin && bl.x<=ah.x+margin && al.y<=bh.y+margin && bl.y<=ah.y+margin
}
fn validate(a:CubicBezier,b:CubicBezier,o:IntersectionOptions)->Result<f64,IntersectionError>{
    if !o.spatial_tolerance.is_finite() || o.spatial_tolerance<=0.0
        || !(1e-8..=0.01).contains(&o.parameter_tolerance)
        || o.max_visits==0 || o.max_visits>MAX_VISITS { return Err(IntersectionError::InvalidOptions); }
    let scale=a.points().into_iter().chain(b.points()).fold(1.0_f64,|s,p|s.max(p.x.abs()).max(p.y.abs()));
    let margin=256.0*f64::EPSILON*scale;
    if o.spatial_tolerance<=margin {return Err(IntersectionError::PrecisionLimit);}
    Ok(margin)
}
fn residual(a:CubicBezier,b:CubicBezier,t:f64,u:f64)->Result<f64,IntersectionError>{
    Ok(norm(diff(a.evaluate(t)?,b.evaluate(u)?)))
}
fn normalized_cross(a:Vec2,b:Vec2)->f64 {
    let n=norm(a)*norm(b); if n==0.0 {0.0} else {cross(a,b).abs()/n}
}
// Refine the representative inside a candidate box. Damped Newton where
// nonsingular; projected one-coordinate descent otherwise. Neither method
// establishes existence or uniqueness of a mathematical root.
fn representative(a:CubicBezier,b:CubicBezier,c:Cell,o:IntersectionOptions,margin:f64)->Result<CurveContact,IntersectionError>{
    let (mut t,mut u)=(c.a.mid(),c.b.mid());let mut best=residual(a,b,t,u)?;
    for x in [c.a.lo,c.a.mid(),c.a.hi] {for y in [c.b.lo,c.b.mid(),c.b.hi] {
        let r=residual(a,b,x,y)?;if r<best {t=x;u=y;best=r;}
    }}
    for _ in 0..32 {
        if best<=margin {break;}
        let d=diff(a.evaluate(t)?,b.evaluate(u)?);let da=a.derivative(t)?;let db=b.derivative(u)?;
        let det=cross(da,db);
        let mut steps=Vec::with_capacity(3);
        if normalized_cross(da,db)>1e-12 {steps.push((-cross(d,db)/det,cross(da,d)/det));}
        if dot(da,da)>0.0 {steps.push((-dot(d,da)/dot(da,da),0.0));}
        if dot(db,db)>0.0 {steps.push((0.0,dot(d,db)/dot(db,db)));}
        let mut improved=false;
        for (dt,du) in steps {
            if !dt.is_finite() || !du.is_finite() {continue;}
            for k in 0..8 {let f=0.5_f64.powi(k);let x=c.a.clamp(t+f*dt);let y=c.b.clamp(u+f*du);
                let r=residual(a,b,x,y)?;
                if r<best {t=x;u=y;best=r;improved=true;break;}
            }
        }
        if !improved {break;}
    }
    let pa=a.evaluate(t)?;let pb=b.evaluate(u)?;
    let broad=c.a.width()>16.0*o.parameter_tolerance || c.b.width()>16.0*o.parameter_tolerance;
    let kind=if broad || best>margin {ContactKind::Unresolved}
    else if t==0.0||t==1.0||u==0.0||u==1.0 {ContactKind::EndpointCandidate}
    else if normalized_cross(a.derivative(t)?,b.derivative(u)?)<=0.001 {ContactKind::TangentOrStationaryCandidate}
    else {ContactKind::TransverseCandidate};
    Ok(CurveContact{a_range:c.a,b_range:c.b,t,u,position:Vec2::new((pa.x+pb.x)*0.5,(pa.y+pb.y)*0.5),residual:best,within_tolerance:best<=o.spatial_tolerance,kind})
}

/// Search a pair of cubics. Empty candidates means the bounded search found
/// no overlapping hulls; no guarantee of certified disjointness in f64.
/// Close roots can share a candidate box. Budget failure returns no partial
/// list. Constant curves, partial overlaps and self-intersection isolation
/// within a single cubic are not supported in this phase.
pub fn intersect_cubics(a:CubicBezier,b:CubicBezier,o:IntersectionOptions)->Result<CurveContacts,IntersectionError>{
    let margin=validate(a,b,o)?;
    let ap=a.points();let bp=b.points();
    if ap.iter().all(|p|*p==ap[0])||bp.iter().all(|p|*p==bp[0]) {return Err(IntersectionError::DegenerateCurve);}
    if ap==bp {return Ok(CurveContacts::Identical{reversed:false});}
    if ap==[bp[3],bp[2],bp[1],bp[0]] {return Ok(CurveContacts::Identical{reversed:true});}
    let unit=ParameterRange{lo:0.0,hi:1.0};let mut stack=vec![(a,b,Cell{a:unit,b:unit},0u8)];
    let mut leaves=Vec::<Cell>::new();let mut visits=0usize;
    while let Some((ca,cb,c,depth))=stack.pop(){
        visits+=1;if visits>o.max_visits {return Err(IntersectionError::BudgetExceeded);}
        if !hulls_overlap(ca,cb,margin) {continue;}
        if c.a.width()<=o.parameter_tolerance && c.b.width()<=o.parameter_tolerance {
            if leaves.len()>=MAX_LEAVES {return Err(IntersectionError::BudgetExceeded);}
            leaves.push(c);continue;
        }
        if depth>=MAX_DEPTH {return Err(IntersectionError::PrecisionLimit);}
        if c.a.width()>=c.b.width() {
            let (left,right)=ca.split(0.5)?;let (lo,hi)=c.a.halves();
            stack.push((right,cb,Cell{a:hi,b:c.b},depth+1));stack.push((left,cb,Cell{a:lo,b:c.b},depth+1));
        }else{
            let (left,right)=cb.split(0.5)?;let (lo,hi)=c.b.halves();
            stack.push((ca,right,Cell{a:c.a,b:hi},depth+1));stack.push((ca,left,Cell{a:c.a,b:lo},depth+1));
        }
    }
    // Merge overlapping parameter boxes (not merely nearby spatial points).
    // A merged box is an envelope, and may contain multiple roots.
    let mut clusters=Vec::<Cell>::new();
    for mut cell in leaves {
        let mut i=0;
        while i<clusters.len(){if cell.overlaps(clusters[i]){cell=cell.union(clusters.remove(i));i=0;}else{i+=1;}}
        clusters.push(cell);
    }
    clusters.sort_by(|x,y|x.a.lo.total_cmp(&y.a.lo).then(x.b.lo.total_cmp(&y.b.lo)));
    let contacts=clusters.into_iter().map(|c|representative(a,b,c,o,margin)).collect::<Result<Vec<_>,_>>()?;
    Ok(CurveContacts::Candidates(contacts))
}

/// Resolve two authored segments in a shared coordinate system. Callers must
/// apply any object-to-scene transforms beforehand if coordinates differ.
/// This works for different segments of the same path too; it does not
/// isolate self-intersections of a single cubic.
pub fn intersect_path_segments(a:&VectorPath,sa:SegmentId,b:&VectorPath,sb:SegmentId,o:IntersectionOptions)->Result<CurveContacts,IntersectionError>{
    a.validate()?;b.validate()?;
    intersect_cubics(a.curve(sa)?,b.curve(sb)?,o)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegmentSplit { pub segment: SegmentId, pub parameter: f64, pub new_vertex: VertexId, pub new_segment: SegmentId }
/// Explicit split of two distinct paths in a common local coordinate system.
/// Caller chooses the parameters and allocates fresh IDs; this verifies the
/// residual and non-parallel tangents again. No snapping/welding or region
/// creation. Both paths remain unchanged if either subdivision fails.
pub fn split_transverse_pair(a:&mut VectorPath,b:&mut VectorPath,sa:SegmentSplit,sb:SegmentSplit,o:IntersectionOptions)->Result<(SplitRemap,SplitRemap),IntersectionError>{
    if a.id()==b.id() || !(sa.parameter>0.0&&sa.parameter<1.0&&sb.parameter>0.0&&sb.parameter<1.0) {return Err(IntersectionError::InvalidSplit);}
    a.validate()?;b.validate()?;
    let ca=a.curve(sa.segment)?;let cb=b.curve(sb.segment)?;let margin=validate(ca,cb,o)?;
    if residual(ca,cb,sa.parameter,sb.parameter)?>margin || normalized_cross(ca.derivative(sa.parameter)?,cb.derivative(sb.parameter)?)<=0.001 {return Err(IntersectionError::InvalidSplit);}
    let (mut aa,mut bb)=(a.clone(),b.clone());
    let ra=aa.split_segment(sa.segment,sa.parameter,sa.new_vertex,sa.new_segment)?;
    let rb=bb.split_segment(sb.segment,sb.parameter,sb.new_vertex,sb.new_segment)?;
    *a=aa;*b=bb;Ok((ra,rb))
}
