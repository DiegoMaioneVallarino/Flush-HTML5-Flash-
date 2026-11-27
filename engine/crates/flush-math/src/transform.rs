use flush_types::Vec2;

/// Relative determinant threshold for inverse (ADR-0003 proposal).
pub const INVERSE_EPSILON: f64 = 1e-12;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathError { NonFinite, Singular, InvalidBounds, InvalidScale }
impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "math error: {self:?}") }
}
impl std::error::Error for MathError {}
/// Column vectors. Matrix rows: [a c tx], [b d ty], [0 0 1].
/// Composition `parent.compose(local)` applies local first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine2 { a:f64, b:f64, c:f64, d:f64, tx:f64, ty:f64 }
impl Affine2 {
    pub const IDENTITY: Self = Self { a:1.0,b:0.0,c:0.0,d:1.0,tx:0.0,ty:0.0 };
    pub fn new(a:f64,b:f64,c:f64,d:f64,tx:f64,ty:f64) -> Result<Self, MathError> {
        if [a,b,c,d,tx,ty].iter().all(|v| v.is_finite()) { Ok(Self { a,b,c,d,tx,ty }) } else { Err(MathError::NonFinite) }
    }
    pub fn coefficients(self) -> [f64;6] { [self.a,self.b,self.c,self.d,self.tx,self.ty] }
    pub fn translation(v:Vec2) -> Result<Self, MathError> { Self::new(1.0,0.0,0.0,1.0,v.x,v.y) }
    pub fn scale(v:Vec2) -> Result<Self, MathError> { Self::new(v.x,0.0,0.0,v.y,0.0,0.0) }
    pub fn rotation(radians:f64) -> Result<Self, MathError> {
        let (s,c) = radians.sin_cos(); Self::new(c,s,-s,c,0.0,0.0)
    }
    /// K=Ky*Kx. Reject tangents close to their poles.
    pub fn skew(radians:Vec2) -> Result<Self, MathError> {
        if !radians.is_finite() { return Err(MathError::NonFinite); }
        if radians.x.cos().abs() <= INVERSE_EPSILON || radians.y.cos().abs() <= INVERSE_EPSILON { return Err(MathError::Singular); }
        let x=radians.x.tan(); let y=radians.y.tan(); Self::new(1.0,y,x,1.0+x*y,0.0,0.0)
    }
    pub fn compose(self, rhs:Self) -> Result<Self,MathError> {
        Self::new(self.a*rhs.a+self.c*rhs.b, self.b*rhs.a+self.d*rhs.b,
            self.a*rhs.c+self.c*rhs.d, self.b*rhs.c+self.d*rhs.d,
            self.a*rhs.tx+self.c*rhs.ty+self.tx, self.b*rhs.tx+self.d*rhs.ty+self.ty)
    }
    pub fn transform_point(self,p:Vec2) -> Result<Vec2,MathError> {
        finite_vec(Vec2::new(self.a*p.x+self.c*p.y+self.tx,self.b*p.x+self.d*p.y+self.ty))
    }
    /// Transform a displacement, never applying translation.
    pub fn transform_vector(self,p:Vec2) -> Result<Vec2,MathError> {
        finite_vec(Vec2::new(self.a*p.x+self.c*p.y,self.b*p.x+self.d*p.y))
    }
    pub fn inverse(self) -> Result<Self,MathError> {
        // Normalize first: determinant calculation must not overflow solely
        // because the input is uniformly large or underflow if uniformly small.
        let m=self.a.abs().max(self.b.abs()).max(self.c.abs()).max(self.d.abs());
        if m == 0.0 { return Err(MathError::Singular); }
        let (a,b,c,d)=(self.a/m,self.b/m,self.c/m,self.d/m);
        let det=a*d-b*c;
        if det.abs() <= INVERSE_EPSILON { return Err(MathError::Singular); }
        let (ia,ib,ic,id)=((d/det)/m,(-b/det)/m,(-c/det)/m,(a/det)/m);
        Self::new(ia,ib,ic,id,-(ia*self.tx+ic*self.ty),-(ib*self.tx+id*self.ty))
    }
}
/// Checked vector helpers; intermediate overflow is reported instead of persisted.
pub fn vector_add(a: Vec2, b: Vec2) -> Result<Vec2, MathError> { finite_vec(Vec2::new(a.x+b.x,a.y+b.y)) }
pub fn vector_sub(a: Vec2, b: Vec2) -> Result<Vec2, MathError> { finite_vec(Vec2::new(a.x-b.x,a.y-b.y)) }
pub fn vector_scale(a: Vec2, factor:f64) -> Result<Vec2, MathError> { finite_vec(Vec2::new(a.x*factor,a.y*factor)) }
pub fn dot(a:Vec2,b:Vec2)->Result<f64,MathError> { let v=a.x*b.x+a.y*b.y; if v.is_finite() {Ok(v)} else {Err(MathError::NonFinite)} }
pub fn length(v:Vec2)->Result<f64,MathError> { let n=v.x.hypot(v.y);if v.is_finite() && n.is_finite() {Ok(n)} else {Err(MathError::NonFinite)} }
fn finite_vec(v:Vec2) -> Result<Vec2,MathError> { if v.is_finite() { Ok(v) } else { Err(MathError::NonFinite) } }
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform { pub position:Vec2, pub depth:f64, pub pivot:Vec2, pub rotation:f64, pub scale:Vec2, pub skew:Vec2 }
impl Default for Transform { fn default()->Self { Self { position:Vec2::ZERO,depth:0.0,pivot:Vec2::ZERO,rotation:0.0,scale:Vec2::ONE,skew:Vec2::ZERO } } }
impl Transform {
    pub fn matrix(self) -> Result<Affine2,MathError> {
        if !self.depth.is_finite() { return Err(MathError::NonFinite); }
        Affine2::translation(self.position)?.compose(Affine2::translation(self.pivot)?)?
            .compose(Affine2::rotation(self.rotation)?)?.compose(Affine2::skew(self.skew)?)?
            .compose(Affine2::scale(self.scale)?)?.compose(Affine2::translation(Vec2::new(-self.pivot.x,-self.pivot.y))?)
    }
    /// Move local pivot while preserving the entire affine mapping.
    pub fn with_pivot_preserved(self, pivot:Vec2) -> Result<Self,MathError> {
        let m=self.matrix()?;
        let delta=finite_vec(Vec2::new(pivot.x-self.pivot.x,pivot.y-self.pivot.y))?;
        let ld=m.transform_vector(delta)?;
        let position=finite_vec(Vec2::new(self.position.x+ld.x-delta.x,self.position.y+ld.y-delta.y))?;
        let result=Self { pivot,position,..self }; result.matrix()?; Ok(result)
    }
}
pub fn world_matrix(parent:Affine2,local:Affine2)->Result<Affine2,MathError> { parent.compose(local) }
/// Preserve the affine matrix rather than performing ambiguous decomposition.
pub fn reparent_preserving_world(world:Affine2,new_parent:Affine2)->Result<Affine2,MathError> { new_parent.inverse()?.compose(world) }
/// View transform from scene logical units to viewport CSS pixels. Screen/DPR
/// conversion is separate; a CSS viewport origin must already be subtracted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewTransform { pub pan:Vec2, pub zoom:f64, pub rotation:f64 }
impl ViewTransform {
    pub fn matrix(self)->Result<Affine2,MathError> {
        if !self.zoom.is_finite() || self.zoom <= 0.0 { return Err(MathError::InvalidScale); }
        Affine2::translation(self.pan)?.compose(Affine2::rotation(self.rotation)?)?.compose(Affine2::scale(Vec2::new(self.zoom,self.zoom))?)
    }
    pub fn scene_to_viewport(self,p:Vec2)->Result<Vec2,MathError> { self.matrix()?.transform_point(p) }
    pub fn viewport_to_scene(self,p:Vec2)->Result<Vec2,MathError> { self.matrix()?.inverse()?.transform_point(p) }
    pub fn viewport_delta_to_scene(self,p:Vec2)->Result<Vec2,MathError> { self.matrix()?.inverse()?.transform_vector(p) }
    pub fn zoom_at(self, anchor:Vec2, zoom:f64)->Result<Self,MathError> {
        let scene=self.viewport_to_scene(anchor)?;
        let mut next=Self { zoom,..self };
        let moved=next.scene_to_viewport(scene)?;
        next.pan=finite_vec(Vec2::new(next.pan.x+anchor.x-moved.x,next.pan.y+anchor.y-moved.y))?;
        next.matrix()?; Ok(next)
    }
}
pub fn physical_to_css(p:Vec2,dpr:f64)->Result<Vec2,MathError> {
    if !dpr.is_finite() || dpr <= 0.0 { return Err(MathError::InvalidScale); }
    finite_vec(Vec2::new(p.x/dpr,p.y/dpr))
}
pub fn css_to_physical(p:Vec2,dpr:f64)->Result<Vec2,MathError> {
    if !dpr.is_finite() || dpr <= 0.0 { return Err(MathError::InvalidScale); }
    finite_vec(Vec2::new(p.x*dpr,p.y*dpr))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a:f64,b:f64) { assert!((a-b).abs() <= 1e-9*(1.0+a.abs().max(b.abs())),"{a} != {b}"); }
    fn point(a:Vec2,b:Vec2) { close(a.x,b.x);close(a.y,b.y); }
    fn matrix(a:Affine2,b:Affine2) { for (x,y) in a.coefficients().into_iter().zip(b.coefficients()) { close(x,y); } }
    fn sample()->Transform { Transform { position:Vec2::new(32.0,-17.0),pivot:Vec2::new(4.0,5.0),rotation:0.4,scale:Vec2::new(-2.0,0.75),skew:Vec2::new(0.2,-0.1),depth:0.0 } }
    #[test] fn clockwise_rotation() { point(Affine2::rotation(std::f64::consts::FRAC_PI_2).unwrap().transform_point(Vec2::new(1.0,0.0)).unwrap(),Vec2::new(0.0,1.0)); }
    #[test] fn order_and_pivot() { let t=sample(); point(t.matrix().unwrap().transform_point(t.pivot).unwrap(),Vec2::new(t.position.x+t.pivot.x,t.position.y+t.pivot.y)); }
    #[test] fn inverse_roundtrip() { let m=sample().matrix().unwrap(); let p=Vec2::new(12.0,-8.0);point(m.inverse().unwrap().transform_point(m.transform_point(p).unwrap()).unwrap(),p); }
    #[test] fn singular_and_non_finite() { assert_eq!(Affine2::scale(Vec2::new(0.0,1.0)).unwrap().inverse(),Err(MathError::Singular)); assert!(Affine2::new(f64::NAN,0.0,0.0,1.0,0.0,0.0).is_err());assert!(Affine2::skew(Vec2::new(std::f64::consts::FRAC_PI_2,0.0)).is_err()); }
    #[test] fn normalized_inverse() { for s in [1e-150,1e150] { let m=Affine2::scale(Vec2::new(s,s)).unwrap();matrix(m.compose(m.inverse().unwrap()).unwrap(),Affine2::IDENTITY); } }
    #[test] fn pivot_preserves_matrix() { let t=sample();matrix(t.matrix().unwrap(),t.with_pivot_preserved(Vec2::new(-24.0,42.0)).unwrap().matrix().unwrap()); }
    #[test] fn nesting_and_reparent() { let local=sample().matrix().unwrap();let mut parent=Affine2::IDENTITY;for i in 0..10 { parent=world_matrix(parent,Transform {position:Vec2::new(i as f64,2.0),rotation:0.1,scale:Vec2::new(1.1,0.9),..Transform::default()}.matrix().unwrap()).unwrap(); } let world=world_matrix(parent,local).unwrap();let other=sample().with_pivot_preserved(Vec2::ONE).unwrap().matrix().unwrap();let new_local=reparent_preserving_world(world,other).unwrap();matrix(world_matrix(other,new_local).unwrap(),world); }
    #[test] fn view_delta_and_anchor() { let view=ViewTransform {pan:Vec2::new(30.0,40.0),zoom:2.0,rotation:0.0};point(view.viewport_delta_to_scene(Vec2::new(40.0,0.0)).unwrap(),Vec2::new(20.0,0.0));let anchor=Vec2::new(100.0,80.0);let before=view.viewport_to_scene(anchor).unwrap();point(view.zoom_at(anchor,4.0).unwrap().viewport_to_scene(anchor).unwrap(),before); }
    #[test] fn checked_vectors() { let v=Vec2::new(3.0,4.0);assert_eq!(length(v).unwrap(),5.0);assert_eq!(dot(v,v).unwrap(),25.0);assert_eq!(vector_add(v,Vec2::ONE).unwrap(),Vec2::new(4.0,5.0));assert_eq!(vector_sub(v,v).unwrap(),Vec2::ZERO);assert!(vector_scale(Vec2::new(f64::MAX,1.0),2.0).is_err()); }
    #[test] fn deterministic_roundtrips() { for i in 0..512 { let k=i as f64;let t=Transform {position:Vec2::new(k*0.5,-k),pivot:Vec2::new(k/13.0,-k/9.0),rotation:k*0.11,scale:Vec2::new(if i%2==0 {0.4+k/200.0} else {-0.4-k/200.0},0.8+k/300.0),skew:Vec2::new((k*0.02).sin()*0.5,(k*0.03).cos()*0.4),depth:0.0};let m=t.matrix().unwrap();let p=Vec2::new(k/5.0,-k/6.0);point(m.inverse().unwrap().transform_point(m.transform_point(p).unwrap()).unwrap(),p);matrix(m,t.with_pivot_preserved(Vec2::new(-k/8.0,k/10.0)).unwrap().matrix().unwrap()); } }
    #[test] fn dpr_roundtrip() { let p=Vec2::new(31.5,-17.0);point(physical_to_css(css_to_physical(p,1.5).unwrap(),1.5).unwrap(),p);assert!(physical_to_css(p,0.0).is_err()); }
}
