//! V04 experiments: pairwise cubic contact candidates and a derived polygonal arrangement.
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

// V04 experimental polygonal arrangement. This intentionally does not consume
// unverified cubic-contact candidates or modify authored paths. IDs below are
// indices in one derived arrangement, invalidated by rebuilding it.
use crate::WindingRule;
use flush_types::GeometryId;
use std::collections::BTreeSet;

const MAX_REGION_INPUT: usize = 1024;
const MAX_REGION_EDGES: usize = 4096;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionOptions {
    /// Local-space chord approximation tolerance, not a topology guarantee.
    pub flatten_tolerance: f64,
    /// Explicit local-space node welding tolerance; not a gap closing tool.
    pub weld_tolerance: f64,
    pub max_edges: usize,
}
impl Default for RegionOptions {
    fn default() -> Self { Self { flatten_tolerance: 0.05, weld_tolerance: 1e-7, max_edges: MAX_REGION_EDGES } }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionError {
    InvalidOptions, DuplicateGeometry, BudgetExceeded, PrecisionLimit,
    DegenerateEdge, OverlappingEdges, AmbiguousTopology, Path(PathError),
}
impl From<PathError> for RegionError { fn from(e:PathError)->Self { Self::Path(e) } }
impl std::fmt::Display for RegionError {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"region arrangement: {self:?}") }
}
impl std::error::Error for RegionError {}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionEdge {
    pub from: usize, pub to: usize,
    pub geometry: GeometryId, pub segment: SegmentId,
    /// Interval on the source cubic (linear interpolation within each chord).
    pub t0: f64, pub t1: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct RegionCoverage { pub geometry: GeometryId, pub winding: i32, pub filled: bool }
#[derive(Debug, Clone, PartialEq)]
pub struct RegionFace {
    /// Vertex indices, implicitly closed; positive signed area in numeric XY.
    pub outer: Vec<usize>,
    /// Negative signed area rings; no repeated closing vertex.
    pub holes: Vec<Vec<usize>>,
    pub area: f64, pub sample: Vec2,
    /// One entry per source path. Open contours contribute no winding.
    pub coverage: Vec<RegionCoverage>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct RegionArrangement {
    vertices: Vec<Vec2>, edges: Vec<RegionEdge>, faces: Vec<RegionFace>, weld: f64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionLocation { Exterior, Boundary, Face(usize) }
impl RegionArrangement {
    pub fn vertices(&self)->&[Vec2] { &self.vertices }
    pub fn edges(&self)->&[RegionEdge] { &self.edges }
    pub fn faces(&self)->&[RegionFace] { &self.faces }
    /// Boundary includes dangling strokes, even if they delimit no face.
    pub fn locate(&self,p:Vec2)->Result<RegionLocation,RegionError> {
        if !p.is_finite() { return Err(RegionError::InvalidOptions); }
        if self.edges.iter().any(|e| distance_to_edge(p,self.vertices[e.from],self.vertices[e.to])<=self.weld) { return Ok(RegionLocation::Boundary); }
        let mut found=None;
        for (i,f) in self.faces.iter().enumerate() {
            if ring_winding(&f.outer,&self.vertices,p)!=0 && f.holes.iter().all(|h|ring_winding(h,&self.vertices,p)==0) {
                if found.is_some() { return Err(RegionError::AmbiguousTopology); }
                found=Some(i);
            }
        }
        Ok(found.map_or(RegionLocation::Exterior,RegionLocation::Face))
    }
}
#[derive(Clone, Copy)]
struct Chord { a:Vec2,b:Vec2,geometry:GeometryId,segment:SegmentId,t0:f64,t1:f64,closed:bool }
fn at(a:Vec2,b:Vec2,t:f64)->Vec2 { Vec2::new(a.x+(b.x-a.x)*t,a.y+(b.y-a.y)*t) }
fn distance_to_edge(p:Vec2,a:Vec2,b:Vec2)->f64 {
    let d=diff(b,a); let n=dot(d,d);
    if n==0.0 {return norm(diff(p,a));}
    norm(diff(p,at(a,b,(dot(diff(p,a),d)/n).clamp(0.0,1.0))))
}
fn boxes_near(a:Chord,b:Chord,e:f64)->bool {
    a.a.x.min(a.b.x)<=b.a.x.max(b.b.x)+e && b.a.x.min(b.b.x)<=a.a.x.max(a.b.x)+e
    && a.a.y.min(a.b.y)<=b.a.y.max(b.b.y)+e && b.a.y.min(b.b.y)<=a.a.y.max(a.b.y)+e
}
// Return parameters for a single chord contact. Collinear overlaps and
// nearly parallel ambiguous intersections fail instead of inventing edges.
fn chord_contact(a:Chord,b:Chord,e:f64)->Result<Option<(f64,f64)>,RegionError> {
    if !boxes_near(a,b,e) {return Ok(None);}
    let r=diff(a.b,a.a);let s=diff(b.b,b.a);let q=diff(b.a,a.a);
    let lr=norm(r);let ls=norm(s);let den=cross(r,s);
    if den.abs()<=1e-12*lr*ls {
        let da=cross(q,r).abs()/lr;let db=cross(diff(b.b,a.a),r).abs()/lr;
        if da<=e && db<=e {
            let x=dot(q,r)/dot(r,r);let y=dot(diff(b.b,a.a),r)/dot(r,r);
            let overlap=(x.max(y).min(1.0)-x.min(y).max(0.0))*lr;
            if overlap>e {return Err(RegionError::OverlappingEdges);}
            // A single endpoint already gets welded by node interning.
            return Ok(None);
        }
        if den==0.0 {return Ok(None);}
        return Err(RegionError::AmbiguousTopology);
    }
    let t=cross(q,s)/den;let u=cross(q,r)/den;
    if t < -e/lr || t > 1.0+e/lr || u < -e/ls || u > 1.0+e/ls {return Ok(None);}
    let (t,u)=(t.clamp(0.0,1.0),u.clamp(0.0,1.0));
    if norm(diff(at(a.a,a.b,t),at(b.a,b.b,u)))>e {return Err(RegionError::AmbiguousTopology);}
    Ok(Some((t,u)))
}
fn intern(v:&mut Vec<Vec2>,p:Vec2,e:f64)->Result<usize,RegionError> {
    let mut found=None;
    for (i,q) in v.iter().enumerate() {if norm(diff(p,*q))<=e {
        if found.is_some() {return Err(RegionError::AmbiguousTopology);} found=Some(i);
    }}
    if let Some(i)=found {return Ok(i);}
    if v.len()>=2*MAX_REGION_EDGES {return Err(RegionError::BudgetExceeded);}
    v.push(p);Ok(v.len()-1)
}
fn winding_edge(a:Vec2,b:Vec2,p:Vec2)->i32 {
    let side=cross(diff(b,a),diff(p,a));
    if a.y<=p.y && b.y>p.y && side>0.0 {1}
    else if a.y>p.y && b.y<=p.y && side<0.0 {-1} else {0}
}
fn ring_winding(r:&[usize],v:&[Vec2],p:Vec2)->i32 {
    (0..r.len()).map(|i|winding_edge(v[r[i]],v[r[(i+1)%r.len()]],p)).sum()
}
fn ring_area(r:&[usize],v:&[Vec2])->f64 {
    let origin=v[r[0]];
    (0..r.len()).map(|i|cross(diff(v[r[i]],origin),diff(v[r[(i+1)%r.len()]],origin))).sum::<f64>()*0.5
}
fn endpoints(edges:&[RegionEdge],h:usize)->(usize,usize) {
    let e=edges[h/2];if h%2==0 {(e.from,e.to)} else {(e.to,e.from)}
}
// Sort outgoing half-edges CCW. Predecessor of the twin keeps the walked
// face on the left. Bridge half-edges initially appear in the same walk.
fn walks(v:&[Vec2],edges:&[RegionEdge],active:&[bool])->Result<(Vec<Vec<usize>>,Vec<usize>),RegionError> {
    let mut out=vec![Vec::<usize>::new();v.len()];
    for (i,on) in active.iter().enumerate() {if *on {out[edges[i].from].push(2*i);out[edges[i].to].push(2*i+1);}}
    for list in &mut out {
        let angle=|h:usize| {let (a,b)=endpoints(edges,h);let d=diff(v[b],v[a]);d.y.atan2(d.x)};
        list.sort_by(|a,b|angle(*a).total_cmp(&angle(*b)).then(a.cmp(b)));
        if list.len()>1 {for j in 0..list.len() {
            let (a,b)=endpoints(edges,list[j]);let (_,c)=endpoints(edges,list[(j+1)%list.len()]);
            let x=diff(v[b],v[a]);let y=diff(v[c],v[a]);
            if dot(x,y)>0.0 && normalized_cross(x,y)<=1e-12 {return Err(RegionError::AmbiguousTopology);}
        }}
    }
    let mut next=vec![usize::MAX;2*edges.len()];
    for list in &out {for j in 0..list.len() {next[list[j]^1]=list[(j+list.len()-1)%list.len()];}}
    let mut owner=vec![usize::MAX;next.len()];let mut cycles=Vec::new();
    for start in 0..next.len() {
        if next[start]==usize::MAX || owner[start]!=usize::MAX {continue;}
        let mut h=start;let mut ring=Vec::new();
        loop {
            if h>=next.len() || next[h]==usize::MAX || owner[h]!=usize::MAX {return Err(RegionError::AmbiguousTopology);}
            owner[h]=cycles.len();ring.push(h);h=next[h];if h==start {break;}
        }
        cycles.push(ring);
    }
    Ok((cycles,owner))
}
fn face_sample(h:usize,v:&[Vec2],edges:&[RegionEdge],eps:f64)->Result<Vec2,RegionError> {
    let (a,b)=endpoints(edges,h);let (a,b)=(v[a],v[b]);let d=diff(b,a);let n=norm(d);let mid=at(a,b,0.5);
    let mut clearance=n/2.0;
    for (i,e) in edges.iter().enumerate() {if i!=h/2 {clearance=clearance.min(distance_to_edge(mid,v[e.from],v[e.to]));}}
    let offset=clearance*0.25;
    if offset<=4.0*eps {return Err(RegionError::PrecisionLimit);}
    Ok(Vec2::new(mid.x-d.y/n*offset,mid.y+d.x/n*offset))
}
fn simple(r:&[usize])->bool {r.iter().copied().collect::<BTreeSet<_>>().len()==r.len()}

/// Build an experimental planar arrangement of flattened authored curves in
/// one common coordinate system. Open contours form boundaries but do not
/// contribute source fill. Curved topology may differ from the exact curves;
/// no authored path, transform, history or persistent identity is changed.
/// Work is bounded by input chords and derived edges; any error returns no map.
pub fn build_regions(paths:&[&VectorPath],o:RegionOptions)->Result<RegionArrangement,RegionError> {
    if !o.flatten_tolerance.is_finite() || !o.weld_tolerance.is_finite() || o.weld_tolerance<=0.0
        || o.flatten_tolerance<8.0*o.weld_tolerance || o.max_edges==0 || o.max_edges>MAX_REGION_EDGES || paths.len()>MAX_REGION_INPUT {return Err(RegionError::InvalidOptions);}
    let eps=o.weld_tolerance;let mut ids=BTreeSet::new();let mut chords=Vec::new();
    for path in paths {
        path.validate()?;if !ids.insert(path.id()) {return Err(RegionError::DuplicateGeometry);}
        for contour in path.contours() {for s in &contour.segments {
            let c=path.curve(s.id)?;
            let scale=c.points().iter().fold(1.0_f64,|z,p|z.max(p.x.abs()).max(p.y.abs()));
            if eps<=256.0*f64::EPSILON*scale {return Err(RegionError::PrecisionLimit);}
            let budget=MAX_REGION_INPUT.min(o.max_edges).saturating_sub(chords.len());
            if budget==0 {return Err(RegionError::BudgetExceeded);}
            for pair in c.flatten(o.flatten_tolerance,budget)?.windows(2) {
                if norm(diff(pair[1].position,pair[0].position))<=8.0*eps {return Err(RegionError::DegenerateEdge);}
                chords.push(Chord{a:pair[0].position,b:pair[1].position,geometry:path.id(),segment:s.id,t0:pair[0].t,t1:pair[1].t,closed:contour.closed});
            }
        }}
    }
    let mut cuts=vec![vec![0.0_f64,1.0];chords.len()];let mut contacts=0;
    for i in 0..chords.len() {for j in i+1..chords.len() {
        if let Some((t,u))=chord_contact(chords[i],chords[j],eps)? {
            contacts+=1;if contacts>4*o.max_edges {return Err(RegionError::BudgetExceeded);}
            cuts[i].push(t);cuts[j].push(u);
        }
    }}
    let mut vertices=Vec::new();let mut edges=Vec::new();let mut pairs=BTreeSet::new();
    for (c,ts) in chords.iter().zip(cuts.iter_mut()) {
        let len=norm(diff(c.b,c.a));ts.sort_by(f64::total_cmp);
        ts.dedup_by(|a,b|(*a-*b).abs()*len<=eps);
        // Preserve both source endpoints, even when a cut was within eps.
        if let Some(last)=ts.last_mut(){*last=1.0;}
        for w in ts.windows(2) {
            if (w[1]-w[0])*len<=8.0*eps {return Err(RegionError::PrecisionLimit);}
            let from=intern(&mut vertices,at(c.a,c.b,w[0]),eps)?;
            let to=intern(&mut vertices,at(c.a,c.b,w[1]),eps)?;
            if from==to || !pairs.insert((from.min(to),from.max(to))) {return Err(RegionError::OverlappingEdges);}
            if edges.len()>=o.max_edges {return Err(RegionError::BudgetExceeded);}
            edges.push(RegionEdge{from,to,geometry:c.geometry,segment:c.segment,t0:c.t0+(c.t1-c.t0)*w[0],t1:c.t0+(c.t1-c.t0)*w[1]});
        }
    }
    // Verify the welded straight graph: no remaining interior contacts or
    // overlapping edges. This catches inconsistent rounding/welding.
    for i in 0..edges.len(){for j in i+1..edges.len(){
        let (a,b)=(edges[i],edges[j]);
        let chord=|e:RegionEdge|Chord{a:vertices[e.from],b:vertices[e.to],geometry:e.geometry,segment:e.segment,t0:e.t0,t1:e.t1,closed:false};
        if let Some((t,u))=chord_contact(chord(a),chord(b),eps)? {
            let shared=a.from==b.from||a.from==b.to||a.to==b.from||a.to==b.to;
            let near_end=|x:f64,l:f64|x.min(1.0-x)*l<=eps;
            if !shared||!near_end(t,norm(diff(vertices[a.to],vertices[a.from])))||!near_end(u,norm(diff(vertices[b.to],vertices[b.from]))) {return Err(RegionError::AmbiguousTopology);}
        }
    }}
    let (_,owner)=walks(&vertices,&edges,&vec![true;edges.len()])?;
    let active:Vec<bool>=(0..edges.len()).map(|i|owner[2*i]!=owner[2*i+1]).collect();
    let (cycles,_)=walks(&vertices,&edges,&active)?;
    let mut faces=Vec::<RegionFace>::new();let mut negatives=Vec::new();
    for cycle in cycles {
        let ring:Vec<usize>=cycle.iter().map(|h|endpoints(&edges,*h).0).collect();
        let area=ring_area(&ring,&vertices);
        let perimeter:f64=(0..ring.len()).map(|i|norm(diff(vertices[ring[i]],vertices[ring[(i+1)%ring.len()]]))).sum();
        if area.abs()<=eps*perimeter {return Err(RegionError::PrecisionLimit);}
        // Choose the first sufficiently separated edge, not necessarily the
        // first edge of a very short intersection fragment.
        let sample=cycle.iter().find_map(|h|face_sample(*h,&vertices,&edges,eps).ok()).ok_or(RegionError::PrecisionLimit)?;
        if area>0.0 {
            if !simple(&ring) || ring_winding(&ring,&vertices,sample)==0 {return Err(RegionError::AmbiguousTopology);}
            let coverage=paths.iter().map(|path|{
                let winding=chords.iter().filter(|c|c.closed&&c.geometry==path.id()).map(|c|winding_edge(c.a,c.b,sample)).sum::<i32>();
                let filled=match path.winding(){WindingRule::NonZero=>winding!=0,WindingRule::EvenOdd=>winding%2!=0};
                RegionCoverage{geometry:path.id(),winding,filled}
            }).collect();
            faces.push(RegionFace{outer:ring,holes:Vec::new(),area,sample,coverage});
        }else{negatives.push((ring,area,sample));}
    }
    // Negative boundary walks belong to the smallest containing positive
    // cycle (hole of that bounded face), or the unbounded exterior.
    for (ring,area,sample) in negatives {
        let parent=(0..faces.len()).filter(|i|ring_winding(&faces[*i].outer,&vertices,sample)!=0)
            .min_by(|a,b|ring_area(&faces[*a].outer,&vertices).total_cmp(&ring_area(&faces[*b].outer,&vertices)));
        if let Some(i)=parent {
            if !simple(&ring) || ring.iter().any(|n|faces[i].outer.contains(n)) {return Err(RegionError::AmbiguousTopology);}
            faces[i].holes.push(ring);faces[i].area+=area;
        }
    }
    if faces.iter().any(|f|f.area<=0.0 || f.holes.iter().any(|h|ring_winding(h,&vertices,f.sample)!=0)) {return Err(RegionError::AmbiguousTopology);}
    Ok(RegionArrangement{vertices,edges,faces,weld:eps})
}

// v0.0.33: boolean operations on the derived, polygonal arrangement.
use std::collections::BTreeMap;
use crate::{Contour, CubicSegment, Vertex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanOp { Union, Intersection, Difference, Xor }
impl BooleanOp {
    /// Difference is ordered: A minus B.
    pub fn includes(self, a: bool, b: bool) -> bool {
        match self { Self::Union => a || b, Self::Intersection => a && b,
            Self::Difference => a && !b, Self::Xor => a != b }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanError { Region(RegionError), OpenOperand, InvalidIdentity, Topology, Path(PathError) }
impl From<RegionError> for BooleanError { fn from(e: RegionError) -> Self { Self::Region(e) } }
impl From<PathError> for BooleanError { fn from(e: PathError) -> Self { Self::Path(e) } }
impl std::fmt::Display for BooleanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f,"polygon boolean: {self:?}") }
}
impl std::error::Error for BooleanError {}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BooleanEdge {
    pub from: Vec2, pub to: Vec2,
    pub geometry: GeometryId, pub segment: SegmentId,
    /// Approximate source parameters; decreasing when the edge is reversed.
    pub t0: f64, pub t1: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct BooleanRing {
    /// Oriented with selected fill on the left, closed without a duplicate end.
    pub edges: Vec<BooleanEdge>,
    pub signed_area: f64,
}
impl BooleanRing { pub fn is_hole(&self) -> bool { self.signed_area < 0.0 } }
#[derive(Debug, Clone, PartialEq)]
pub struct BooleanResult {
    sources: [GeometryId; 2], rings: Vec<BooleanRing>, area: f64,
}
impl BooleanResult {
    pub fn rings(&self) -> &[BooleanRing] { &self.rings }
    pub fn area(&self) -> f64 { self.area }
    pub fn is_empty(&self) -> bool { self.rings.is_empty() }
    /// Number of fresh IDs for a detached path (one geometry, plus vertex and
    /// segment per boundary edge). Empty results need no IDs.
    pub fn required_ids(&self) -> usize {
        if self.is_empty() { 0 } else { 1 + 2*self.rings.iter().map(|r|r.edges.len()).sum::<usize>() }
    }
    /// Explicit, lossy polygon-to-path conversion. Caller reserves a fresh
    /// contiguous global ID block; the result never modifies source paths.
    /// Straight segments are degree-elevated to cubics, not recovered curves.
    pub fn to_polygon_path(&self, first_id: u128) -> Result<Option<VectorPath>, BooleanError> {
        if self.is_empty() { return Ok(None); }
        let last = first_id.checked_add((self.required_ids()-1) as u128).ok_or(BooleanError::InvalidIdentity)?;
        if first_id == 0 || self.sources.iter().any(|id| (first_id..=last).contains(&id.as_u128())) {
            return Err(BooleanError::InvalidIdentity);
        }
        let id = GeometryId::from_u128(first_id).map_err(|_|BooleanError::InvalidIdentity)?;
        let mut next = first_id;
        let mut cs = Vec::new();
        for r in &self.rings {
            let mut vertices = Vec::new();
            for e in &r.edges {
                next += 1;
                vertices.push(Vertex { id: VertexId::from_u128(next).map_err(|_|BooleanError::InvalidIdentity)?, position:e.from });
            }
            let mut segments = Vec::new();
            for i in 0..vertices.len() {
                next += 1;
                segments.push(CubicSegment::line(SegmentId::from_u128(next).map_err(|_|BooleanError::InvalidIdentity)?,vertices[i],vertices[(i+1)%vertices.len()]));
            }
            cs.push(Contour { closed:true, vertices, segments });
        }
        Ok(Some(VectorPath::new(id,WindingRule::NonZero,cs)?))
    }
}

/// Derive the filled boundary of two closed operands in a common coordinate
/// system. Inherits all arrangement tolerances, budgets and overlap refusal.
/// No style, transform, document identity, or persistent data is changed.
/// Empty results are successful; open operands are explicitly rejected.
pub fn boolean_paths(a: &VectorPath, b: &VectorPath, op: BooleanOp, options: RegionOptions) -> Result<BooleanResult, BooleanError> {
    if a.contours().iter().chain(b.contours()).any(|c|!c.closed) { return Err(BooleanError::OpenOperand); }
    let map = build_regions(&[a,b], options)?;
    let mut index = BTreeMap::new();
    for (i,e) in map.edges.iter().enumerate() {
        index.insert((e.from,e.to),2*i); index.insert((e.to,e.from),2*i+1);
    }
    let mut selected = vec![false;2*map.edges.len()];
    let mut area = 0.0;
    for f in &map.faces {
        if !op.includes(f.coverage[0].filled,f.coverage[1].filled) { continue; }
        area += f.area;
        for ring in std::iter::once(&f.outer).chain(f.holes.iter()) {
            for i in 0..ring.len() {
                let h = *index.get(&(ring[i],ring[(i+1)%ring.len()])).ok_or(BooleanError::Topology)?;
                if selected[h] { return Err(BooleanError::Topology); }
                selected[h] = true;
            }
        }
    }
    // Shared edges between two selected faces cancel. Retain exactly the
    // orientation having selected fill on its left.
    let mut active = vec![false;map.edges.len()];
    for i in 0..active.len() {
        if selected[2*i] && selected[2*i+1] { selected[2*i]=false; selected[2*i+1]=false; }
        active[i]=selected[2*i] || selected[2*i+1];
    }
    let (cycles,_) = walks(&map.vertices,&map.edges,&active)?;
    let mut rings = Vec::new();
    let mut consumed = 0usize;
    let mut perimeter = 0.0;
    for cycle in cycles {
        if !cycle.iter().any(|h|selected[*h]) { continue; }
        if !cycle.iter().all(|h|selected[*h]) { return Err(BooleanError::Topology); }
        let vertices:Vec<_> = cycle.iter().map(|h|endpoints(&map.edges,*h).0).collect();
        if vertices.len()<3 || !simple(&vertices) { return Err(BooleanError::Topology); }
        let signed_area = ring_area(&vertices,&map.vertices);
        let mut edges = Vec::new();
        let mut length = 0.0;
        for h in cycle {
            let e=map.edges[h/2]; let (from,to)=endpoints(&map.edges,h);
            let (t0,t1)=if h%2==0 {(e.t0,e.t1)} else {(e.t1,e.t0)};
            let (from,to)=(map.vertices[from],map.vertices[to]);
            length += norm(diff(to,from));
            edges.push(BooleanEdge{from,to,geometry:e.geometry,segment:e.segment,t0,t1});
        }
        if signed_area.abs()<=map.weld*length { return Err(BooleanError::Topology); }
        perimeter+=length; consumed+=edges.len();
        rings.push(BooleanRing{edges,signed_area});
    }
    let signed_sum=rings.iter().map(|r|r.signed_area).sum::<f64>();
    // Numerical consistency check, not a certified topology proof.
    let tolerance=8.0*map.weld*perimeter + 1e-10*area.abs();
    if consumed!=selected.iter().filter(|x|**x).count() || (signed_sum-area).abs()>tolerance
        || (rings.is_empty() != (area==0.0)) { return Err(BooleanError::Topology); }
    Ok(BooleanResult{sources:[a.id(),b.id()],rings,area})
}
